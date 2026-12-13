//! Plain wasm exports for the web page. Memory protocol:
//! - JS calls `kova_alloc(n)`, writes input bytes, calls an export with (ptr, len).
//! - Exports return a pointer to `[u32 LE length][bytes]` (UTF-8 JSON or raw bytes).
//! - JS frees both with `kova_free(ptr, len)` (output length includes the 4-byte prefix).
//!
//! The scorer, the Squads parser and the install check are the exact `kova_rules` code
//! the on-chain guard compiles, so the page and the guard cannot disagree.

use kova_rules::install::{install_check, GuardSeen, Lookup};
use kova_rules::scorer::{score, Severity, Snapshot, SpendingLimitInfo, RULES};

/// Rule ids from a bit mask over RULES (bit i = RULES[i]).
fn ids_of(mask: u32) -> Vec<&'static str> {
    RULES.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, r)| r.id).collect()
}
use kova_rules::squads::Multisig;
use solana_address::Address;

#[no_mangle]
pub extern "C" fn kova_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr`/`cap` must come from `kova_alloc` or an export's output.
#[no_mangle]
pub unsafe extern "C" fn kova_free(ptr: *mut u8, cap: usize) {
    if !ptr.is_null() {
        drop(Vec::from_raw_parts(ptr, 0, cap.max(1)));
    }
}

fn out(bytes: Vec<u8>) -> *mut u8 {
    let mut v = Vec::with_capacity(4 + bytes.len());
    v.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    v.extend_from_slice(&bytes);
    let p = kova_alloc(v.len());
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len()) };
    p
}

unsafe fn input<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 { &[] } else { std::slice::from_raw_parts(ptr, len) }
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn sev(s: Severity) -> &'static str {
    match s {
        Severity::Critical => "critical",
        Severity::High => "high",
        Severity::Medium => "medium",
        Severity::Info => "info",
    }
}

/// find_program_address. Input: [32 program][u8 n]{[u8 len][seed]}*n. Output: [32 address][u8 bump].
///
/// # Safety
/// `ptr..ptr+len` must be readable.
#[no_mangle]
pub unsafe extern "C" fn kova_pda(ptr: *const u8, len: usize) -> *mut u8 {
    let b = input(ptr, len);
    if b.len() < 33 {
        return out(Vec::new());
    }
    let program = Address::new_from_array(b[..32].try_into().unwrap());
    let n = b[32] as usize;
    let mut seeds: Vec<&[u8]> = Vec::with_capacity(n);
    let mut o = 33;
    for _ in 0..n {
        let Some(&l) = b.get(o) else { return out(Vec::new()) };
        let l = l as usize;
        let Some(s) = b.get(o + 1..o + 1 + l) else { return out(Vec::new()) };
        seeds.push(s);
        o += 1 + l;
    }
    let (a, bump) = Address::find_program_address(&seeds, &program);
    let mut r = a.to_bytes().to_vec();
    r.push(bump);
    out(r)
}

/// 1 if the 32-byte key is on the ed25519 curve (an ordinary single key), 0 if it is a PDA.
///
/// # Safety
/// `ptr` must point at 32 readable bytes.
#[no_mangle]
pub unsafe extern "C" fn kova_on_curve(ptr: *const u8) -> u32 {
    let k: [u8; 32] = input(ptr, 32).try_into().unwrap();
    Address::new_from_array(k).is_on_curve() as u32
}

/// Score. Input (all LE):
///   [u32 n][n bytes multisig account data]
///   [u8 has_guard][32 guard signer key]
///   [u32 m]{[u8 destinations_empty]}*m      spending limits
///   [u32 stake_single_key][u8 upgrade_single_key][u8 admin_single_key][u8 hot_wallet_no_proof]
///   optional: [u32 token_delegated][u32 token_close_other]
///   optional, after the token counts (12-04, install check):
///     [u8 1][u8 guard_seen][u8 spending_limit_lookup][32 guard signer]
///     guard_seen: 0 not_member, 1 config_missing, 2 installed, 3 unknown (config read failed)
///     spending_limit_lookup: 0 checked, 1 failed
///   optional, after the install block or its 0 byte (12-13, score v2):
///     [u32 unverified mask][u32 not_applicable mask]   bit i = RULES[i]
///   optional, after the masks (12-13): [u32 n][n bytes guard config account data]
///     n = 0 or absent: modules unknown. An installed guard then closes no rule.
/// Output: JSON { ok, error?, multisig{...}, score, installable, findings[] }
///   With the install block, also { guard_status, critical_found, install_check,
///   install_reasons[{code,text}] } and `installable` means the same as in the CLI
///   (install_check is ready or installed). Without it, the keys above keep their meaning.
///   Always (12-13, score v2): { grade, grade_word, capped, partial, score_floor, checks[],
///   guard_line (null without an installed guard) }
///
/// # Safety
/// `ptr..ptr+len` must be readable.
#[no_mangle]
pub unsafe extern "C" fn kova_score(ptr: *const u8, len: usize) -> *mut u8 {
    out(score_json(input(ptr, len)).into_bytes())
}

struct Cur<'a>(&'a [u8], usize);
impl<'a> Cur<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.0.get(self.1..self.1 + n)?;
        self.1 += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> { self.take(1).map(|s| s[0]) }
    fn u32(&mut self) -> Option<u32> { self.take(4).map(|s| u32::from_le_bytes(s.try_into().unwrap())) }
}

fn err(msg: &str) -> String {
    format!("{{\"ok\":false,\"error\":{}}}", esc(msg))
}

pub fn score_json(b: &[u8]) -> String {
    let mut c = Cur(b, 0);
    let parsed = (|| {
        let n = c.u32()? as usize;
        let ms_data = c.take(n)?;
        let has_guard = c.u8()? != 0;
        let guard: [u8; 32] = c.take(32)?.try_into().ok()?;
        let m = c.u32()? as usize;
        let mut sls = Vec::with_capacity(m);
        for _ in 0..m {
            sls.push(SpendingLimitInfo { destinations_empty: c.u8()? != 0 });
        }
        let stake = c.u32()?;
        let upg = c.u8()? != 0;
        let admin = c.u8()? != 0;
        let hot = c.u8()? != 0;
        let tok = (c.u32().unwrap_or(0), c.u32().unwrap_or(0));
        // optional install block: absent (old kova.js) or a leading 0 = no install check
        let install = match c.u8() {
            None | Some(0) => None,
            Some(1) => {
                let seen = match c.u8()? {
                    0 => GuardSeen::NotMember,
                    1 => GuardSeen::ConfigMissing,
                    2 => GuardSeen::Installed,
                    3 => GuardSeen::Unknown,
                    _ => return None,
                };
                let sl = match c.u8()? {
                    0 => Lookup::Checked,
                    1 => Lookup::Failed,
                    _ => return None,
                };
                let signer: [u8; 32] = c.take(32)?.try_into().ok()?;
                Some((seen, sl, signer))
            }
            Some(_) => return None,
        };
        let masks = (c.u32().unwrap_or(0), c.u32().unwrap_or(0));
        let gcfg = match c.u32() {
            None | Some(0) => None,
            Some(n) => Some(c.take(n as usize)?),
        };
        Some((ms_data, has_guard, guard, sls, stake, upg, admin, hot, tok, install, masks, gcfg))
    })();
    let Some((ms_data, has_guard, guard, sls, stake, upg, admin, hot, tok, install, masks, gcfg)) = parsed else {
        return err("입력 형식 오류");
    };
    // the score counts a guard only when it is installed: the two inputs must agree
    if let Some((seen, _, signer)) = install {
        if (seen == GuardSeen::Installed) != has_guard || (has_guard && guard != signer) {
            return err("입력 형식 오류: has_guard와 guard_seen이 맞지 않아요");
        }
    }
    let ms = match Multisig::parse(ms_data) {
        Ok(m) => m,
        Err(e) => return err(&format!("Squads v4 멀티시그로 해석할 수 없어요: {e:?}")),
    };
    let snap = Snapshot {
        multisig: Some(ms.clone()),
        guard: if has_guard { Some(guard) } else { None },
        spending_limits: sls,
        nonces: Vec::new(),
        stake_single_key: stake,
        admin_single_key: admin,
        upgrade_single_key: upg,
        hot_wallet_no_proof: hot,
        token_delegated: tok.0,
        token_close_other: tok.1,
        unverified: ids_of(masks.0),
        not_applicable: ids_of(masks.1),
        // 12-13: same reading as the CLI (collect.rs): a layout 3 config only
        guard_protection: gcfg
            .and_then(|d| kova_rules::guard_state::GuardView::parse(d).ok())
            .map(|v| kova_rules::scorer::GuardProtection::from_view(&v)),
    };
    let r = score(&snap);
    let members: Vec<String> = ms
        .members
        .iter()
        .map(|m| {
            let a = Address::new_from_array(m.key);
            format!(
                "{{\"key\":{},\"mask\":{},\"single_key\":{}}}",
                esc(&a.to_string()),
                m.mask,
                a.is_on_curve()
            )
        })
        .collect();
    let findings: Vec<String> = r
        .findings
        .iter()
        .map(|f| {
            format!(
                "{{\"rule\":{},\"severity\":{},\"technique\":{},\"detail\":{},\"incidents\":{},\"closed_by\":{}}}",
                esc(f.rule.id),
                esc(sev(f.rule.severity)),
                esc(f.rule.technique),
                esc(&f.detail),
                esc(f.rule.incidents),
                esc(f.rule.closed_by)
            )
        })
        .collect();
    // install block (12-04): same function as the CLI (`kova_rules::install`)
    let (installable, extra) = match install {
        None => (r.installable, String::new()),
        Some((seen, sl, signer)) => {
            let ic = install_check(&ms, &signer, &r, seen, sl);
            let reasons: Vec<String> = ic
                .reasons
                .iter()
                .map(|x| format!("{{\"code\":{},\"text\":{}}}", esc(x.code()), esc(&x.text())))
                .collect();
            (
                ic.state.ok(),
                format!(
                    ",\"guard_status\":{},\"critical_found\":{},\"install_check\":{},\"install_reasons\":[{}]",
                    esc(seen.as_str()),
                    !r.installable,
                    esc(ic.state.as_str()),
                    reasons.join(",")
                ),
            )
        }
    };
    // score v2 (12-13): grade, floor and one evidence row per rule
    let checks: Vec<String> = r
        .checks
        .iter()
        .map(|c| {
            format!(
                "{{\"rule\":{},\"severity\":{},\"state\":{},\"value\":{},\"deduction\":{},\"weight\":{},\"technique\":{},\"why\":{},\"input\":{}}}",
                esc(c.rule.id),
                esc(sev(c.rule.severity)),
                esc(c.state.as_str()),
                esc(&c.value),
                c.deduction,
                c.rule.weight,
                esc(c.rule.technique),
                esc(c.rule.why),
                esc(c.rule.input)
            )
        })
        .collect();
    let extra = format!(
        "{extra},\"grade\":{},\"grade_word\":{},\"capped\":{},\"partial\":{},\"score_floor\":{},\"checks\":[{}],\"guard_line\":{}",
        esc(r.grade.letter()),
        esc(r.grade.word()),
        r.capped,
        r.partial,
        r.floor,
        checks.join(","),
        r.guard_line.as_deref().map(esc).unwrap_or_else(|| "null".into())
    );
    format!(
        "{{\"ok\":true,\"multisig\":{{\"threshold\":{},\"voters\":{},\"time_lock\":{},\"autonomous\":{},\"config_authority\":{},\"transaction_index\":{},\"members\":[{}]}},\"score\":{},\"installable\":{},\"findings\":[{}]{}}}",
        ms.threshold,
        ms.voters(),
        ms.time_lock,
        ms.is_autonomous(),
        esc(&Address::new_from_array(ms.config_authority).to_string()),
        ms.transaction_index,
        members.join(","),
        r.score,
        installable,
        findings.join(","),
        extra
    )
}

/// The rule table as JSON (for the page's rule list).
#[no_mangle]
pub extern "C" fn kova_rules() -> *mut u8 {
    let rows: Vec<String> = RULES
        .iter()
        .map(|r| {
            format!(
                "{{\"id\":{},\"technique\":{},\"why\":{},\"input\":{},\"incidents\":{},\"severity\":{},\"weight\":{},\"closed_by\":{}}}",
                esc(r.id),
                esc(r.technique),
                esc(r.why),
                esc(r.input),
                esc(r.incidents),
                esc(sev(r.severity)),
                r.weight,
                esc(r.closed_by)
            )
        })
        .collect();
    out(format!("[{}]", rows.join(",")).into_bytes())
}

#[cfg(test)]
mod tests {
    //! `score_json` input paths (12-04): without the install block the output must stay
    //! byte for byte what the current kova.js reads; with it, the install check of the CLI.
    use super::score_json;
    use kova_rules::borsh::Writer;
    use kova_rules::squads::{DISC_MULTISIG, PERM_EXECUTE, PERM_INITIATE, PERM_VOTE};

    const CUSTOMER: [u8; 32] = [3; 32];
    const SIGNER: [u8; 32] = [7; 32];

    fn multisig(tx_index: u64, members: &[([u8; 32], u8)]) -> Vec<u8> {
        let mut w = Writer::default();
        w.bytes(&DISC_MULTISIG).bytes(&[1; 32]).bytes(&[0; 32]).u16(2).u32(0).u64(tx_index).u64(0).u8(0).u8(255);
        w.u32(members.len() as u32);
        for (k, m) in members {
            w.bytes(k).u8(*m);
        }
        w.0
    }
    /// structure B: customer (propose, vote) + guard signer (vote, execute), 2-of-2
    fn structure_b(tx_index: u64) -> Vec<u8> {
        multisig(tx_index, &[(CUSTOMER, PERM_INITIATE | PERM_VOTE), (SIGNER, PERM_VOTE | PERM_EXECUTE)])
    }
    /// what kova.js sends today, plus an optional install block
    fn input(ms: &[u8], installed: bool, limits: usize, install: Option<(u8, u8)>) -> Vec<u8> {
        let mut w = Writer::default();
        w.u32(ms.len() as u32).bytes(ms).u8(installed as u8).bytes(if installed { &SIGNER } else { &[0u8; 32] });
        w.u32(limits as u32);
        for _ in 0..limits {
            w.u8(1);
        }
        w.u32(0).u8(0).u8(0).u8(0).u32(0).u32(0);
        if let Some((seen, sl)) = install {
            w.u8(1).u8(seen).u8(sl).bytes(&SIGNER);
        }
        w.0
    }
    fn field<'a>(out: &'a str, key: &str) -> &'a str {
        let i = out.find(&format!("\"{key}\":")).unwrap_or_else(|| panic!("no {key} in {out}")) + key.len() + 3;
        let rest = &out[i..];
        let end = rest.find([',', '}']).unwrap();
        &rest[..end]
    }

    #[test]
    fn without_the_install_block_the_output_is_unchanged() {
        let plain = multisig(5, &[(CUSTOMER, 7), ([4; 32], 7)]);
        let old = score_json(&input(&plain, false, 0, None));
        assert!(!old.contains("install_check") && !old.contains("critical_found"), "{old}");
        assert_eq!(field(&old, "installable"), "true"); // old meaning: no critical rule
        // a leading 0 byte means "no install block" too
        let mut zero = input(&plain, false, 0, None);
        zero.push(0);
        assert_eq!(score_json(&zero), old);
        // a spending limit still makes the old flag false
        assert_eq!(field(&score_json(&input(&plain, false, 1, None)), "installable"), "false");
    }

    #[test]
    fn spending_limit_lookup_failure_is_unknown_not_ready() {
        // row 4: same multisig, list read empty vs read failed
        let ms = structure_b(0);
        let ok = score_json(&input(&ms, false, 0, Some((1, 0))));
        let bad = score_json(&input(&ms, false, 0, Some((1, 1))));
        assert_eq!((field(&ok, "install_check"), field(&ok, "installable")), ("\"ready\"", "true"), "{ok}");
        assert_eq!((field(&bad, "install_check"), field(&bad, "installable")), ("\"unknown\"", "false"), "{bad}");
        assert!(bad.contains("\"code\":\"spending_limit_unknown\""), "{bad}");
        assert_eq!(field(&ok, "score"), field(&bad, "score"));
        assert_eq!(field(&bad, "critical_found"), "false");
        assert_eq!(field(&bad, "guard_status"), "\"config_missing\"");
    }

    #[test]
    fn guard_read_failure_and_used_multisig_and_installed_guard() {
        // row 9: config read failed; proposals alone do not block when that is unknown
        let o = score_json(&input(&structure_b(3), false, 0, Some((3, 0))));
        assert_eq!(field(&o, "install_check"), "\"unknown\"", "{o}");
        assert!(o.contains("\"code\":\"guard_unknown\"") && !o.contains("not_fresh"), "{o}");
        // row 11: 41 proposals, no guard config yet -> initialize would say 6015
        let o = score_json(&input(&structure_b(41), false, 0, Some((1, 0))));
        assert_eq!((field(&o, "install_check"), field(&o, "installable")), ("\"blocked\"", "false"), "{o}");
        assert!(o.contains("\"code\":\"not_fresh\"") && o.contains("6015(NotFresh)"), "{o}");
        // an ordinary multisig without the guard member
        let o = score_json(&input(&multisig(0, &[(CUSTOMER, 7), ([4; 32], 7)]), false, 0, Some((0, 0))));
        assert!(o.contains("\"code\":\"not_structure_b\""), "{o}");
        // installed guard: proposals are its normal life
        let o = score_json(&input(&structure_b(7), true, 0, Some((2, 0))));
        assert_eq!((field(&o, "install_check"), field(&o, "installable")), ("\"installed\"", "true"), "{o}");
        // installed guard with a limit found: blocked by the critical rule
        let o = score_json(&input(&structure_b(0), true, 1, Some((2, 0))));
        assert_eq!((field(&o, "install_check"), field(&o, "critical_found")), ("\"blocked\"", "true"), "{o}");
    }

    #[test]
    fn inconsistent_or_bad_install_blocks_are_refused() {
        let ms = structure_b(0);
        for (installed, seen, sl) in [(false, 2u8, 0u8), (true, 1, 0), (false, 4, 0), (false, 1, 2)] {
            let o = score_json(&input(&ms, installed, 0, Some((seen, sl))));
            assert!(o.starts_with("{\"ok\":false"), "{installed} {seen} {sl}: {o}");
        }
        let mut cut = input(&ms, false, 0, Some((1, 0)));
        cut.truncate(cut.len() - 1);
        assert!(score_json(&cut).starts_with("{\"ok\":false"));
    }

    #[test]
    fn score_v2_masks_grade_and_checks() {
        // 12-13: unverified token rules (bits of S-TOKEN-DELEGATE, S-TOKEN-CLOSE) and n/a hot wallet
        let bit = |id: &str| 1u32 << kova_rules::scorer::RULES.iter().position(|r| r.id == id).unwrap();
        let ms = structure_b(0);
        let mut b = input(&ms, false, 0, Some((1, 0)));
        b.extend_from_slice(&(bit("S-TOKEN-DELEGATE") | bit("S-TOKEN-CLOSE")).to_le_bytes());
        b.extend_from_slice(&bit("S-HOT-NOPROOF").to_le_bytes());
        let o = score_json(&b);
        // not installed yet: S-NOGUARD 20 and S-TL0 20 (time_lock 0 without the guard)
        assert_eq!((field(&o, "score"), field(&o, "grade"), field(&o, "partial")), ("60", "\"C\"", "true"), "{o}");
        assert_eq!(field(&o, "score_floor"), "30", "{o}");
        assert!(o.contains("\"rule\":\"S-TOKEN-CLOSE\",\"severity\":\"medium\",\"state\":\"unverified\""), "{o}");
        assert!(o.contains("\"rule\":\"S-HOT-NOPROOF\",\"severity\":\"high\",\"state\":\"not_applicable\""), "{o}");
        assert!(o.contains("\"rule\":\"S-LOW-TH\",\"severity\":\"medium\",\"state\":\"passed\",\"value\":\"정족수 2/2\""), "{o}");
        // without masks: nothing unverified
        let o = score_json(&input(&ms, false, 0, Some((1, 0))));
        assert_eq!((field(&o, "partial"), field(&o, "score_floor")), ("false", "60"), "{o}");
    }

    #[test]
    fn guard_modules_decide_what_the_guard_closes() {
        // 12-13: installed guard; the config block after the masks carries the module modes
        let ms = structure_b(3);
        let cfg = |m_config: u8| {
            let mut d = vec![0u8; kova_rules::guard_state::GUARD_CONFIG_LEN];
            d[..8].copy_from_slice(&kova_rules::guard_state::DISC_GUARD_CONFIG);
            d[106..112].copy_from_slice(&[2, 1, 2, m_config, 2, 2]); // m_auth, auth_response, m_owner, m_config, m_proof, m_cap
            d
        };
        let with = |cfg: Option<Vec<u8>>| {
            let mut b = input(&ms, true, 0, Some((2, 0)));
            b.extend_from_slice(&0u32.to_le_bytes());
            b.extend_from_slice(&0u32.to_le_bytes());
            if let Some(c) = cfg {
                b.extend_from_slice(&(c.len() as u32).to_le_bytes());
                b.extend_from_slice(&c);
            }
            score_json(&b)
        };
        let o = with(Some(cfg(2)));
        assert_eq!((field(&o, "score"), field(&o, "grade")), ("100", "\"A\""), "{o}");
        assert!(o.contains("\"rule\":\"S-TL0\",\"severity\":\"high\",\"state\":\"mitigated\""), "{o}");
        assert!(o.contains("\"guard_line\":\"가드 모듈 M-CONFIG 켜짐, M-AUTH 켜짐, M-PROOF 켜짐, M-CAP 켜짐. 탈출 요청 없음\""), "{o}");
        // M-CONFIG off: S-TL0 is deducted
        let o = with(Some(cfg(0)));
        assert_eq!(field(&o, "score"), "80", "{o}");
        assert!(o.contains("\"rule\":\"S-TL0\",\"severity\":\"high\",\"state\":\"deducted\""), "{o}");
        // no config block (old kova.js): nothing is closed
        let o = with(None);
        assert_eq!(field(&o, "score"), "80", "{o}");
        assert!(o.contains("\"guard_line\":\"가드 모듈과 탈출 상태를 읽지 못해"), "{o}");
        // not installed: guard_line is null
        let o = score_json(&input(&ms, false, 0, Some((0, 0))));
        assert!(o.contains("\"guard_line\":null"), "{o}");
    }

    /// Writes real outputs to $KOVA_EXAMPLES_DIR for the handoff note; does nothing otherwise.
    #[test]
    fn dump_examples_for_docs() {
        let Ok(dir) = std::env::var("KOVA_EXAMPLES_DIR") else { return };
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cases: [(&str, Vec<u8>); 6] = [
            ("wasm-old-input.json", input(&multisig(5, &[(CUSTOMER, 7), ([4; 32], 7)]), false, 0, None)),
            ("wasm-row4-ready.json", input(&structure_b(0), false, 0, Some((1, 0)))),
            ("wasm-row4-sl-failed.json", input(&structure_b(0), false, 0, Some((1, 1)))),
            ("wasm-row9-guard-unknown.json", input(&structure_b(3), false, 0, Some((3, 0)))),
            ("wasm-row10-installed.json", input(&structure_b(7), true, 0, Some((2, 0)))),
            ("wasm-row11-tx41.json", input(&structure_b(41), false, 0, Some((1, 0)))),
        ];
        for (name, b) in cases {
            std::fs::write(dir.join(name), score_json(&b)).unwrap();
        }
    }
}

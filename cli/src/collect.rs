//! Address → linked on-chain accounts → kova_rules::scorer::Snapshot.
//! Every lookup records whether it was checked, so an incomplete read never looks clean.

use crate::rpc::{memcmp, Rpc};
use kova_rules::guard_state::{DISC_GUARD_BOOK, DISC_GUARD_CONFIG, GUARD_BOOK_LEN, GUARD_CONFIG_LEN, GUARD_CONFIG_LEN_BUILD_D};
use kova_rules::install::{GuardSeen, Lookup};
use kova_rules::scorer::{Snapshot, SpendingLimitInfo};
use kova_rules::squads::{Multisig, PERM_EXECUTE, PERM_INITIATE, PERM_VOTE};
use sha2::{Digest, Sha256};
use solana_address::Address;
use std::str::FromStr;

pub const SQUADS_V4: &str = "SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf";
pub const STAKE: &str = "Stake11111111111111111111111111111111111111";
pub const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
pub const TOKEN_2022: &str = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";
pub const LOADER_V3: &str = "BPFLoaderUpgradeab1e11111111111111111111111";
pub const SYSTEM: &str = "11111111111111111111111111111111";
pub const KOVA_GUARD_DEFAULT: &str = "74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX";

const LAMPORTS_PER_SOL: f64 = 1_000_000_000.0;

pub fn addr(s: &str) -> Address {
    Address::from_str(s).expect("const address")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// looked it up
    Checked,
    /// lookup failed (RPC refused / timed out)
    Failed,
    /// not looked up (not possible with rules alone)
    Unchecked,
    /// does not apply to this input
    NotApplicable,
}

pub struct Coverage {
    pub item: &'static str,
    pub status: Status,
    pub note: String,
}

pub struct MemberRow {
    pub key: Address,
    pub perms: String,
    /// true = ordinary key (on the ed25519 curve); false = PDA (another program, e.g. a multisig vault)
    pub single_key: bool,
    pub is_guard: bool,
}

/// How a vault balance was read (12-04): a failed read is not 0 SOL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolStatus {
    /// the account exists; `sol` is its balance
    Checked,
    /// the account does not exist (yet); `sol` is 0
    NoAccount,
    /// the read failed; `sol` is 0 only to keep the old JSON type, it is not a balance
    Failed,
}

impl SolStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            SolStatus::Checked => "checked",
            SolStatus::NoAccount => "no_account",
            SolStatus::Failed => "failed",
        }
    }
}

pub struct VaultRow {
    pub index: u8,
    pub key: Address,
    pub sol: f64,
    pub sol_status: SolStatus,
}

pub struct ProgramRow {
    pub program: Option<Address>,
    pub programdata: Address,
    pub authority: Address,
    pub authority_is_single_key: bool,
}

/// Who controls an installed guard, read from its config account (H1, 12-03): the install
/// could have been made by someone else, so the user sees these two keys and compares.
pub struct GuardKeys {
    pub policy_authority: Address,
    pub attester: Address,
}

pub struct Collected {
    pub multisig_key: Address,
    pub multisig: Multisig,
    pub members: Vec<MemberRow>,
    pub vaults: Vec<VaultRow>,
    pub guard_installed: bool,
    /// installed / not a member / member without config / config read failed (12-04)
    pub guard_seen: GuardSeen,
    pub guard_signer: Address,
    pub guard_keys: Option<GuardKeys>,
    /// layout of the guard config when one was found: "레이아웃 3", "빌드 D" (1842 bytes) or "다른 빌드".
    /// 12-13: an older layout is reported like the web does, never as installed.
    pub guard_layout: Option<&'static str>,
    /// whether the spending limit list was actually read (12-04)
    pub spending_limit_lookup: Lookup,
    pub stake_by_single_key: Vec<(Address, usize)>,
    pub stake_by_vault: usize,
    pub programs: Vec<ProgramRow>,
    pub coverage: Vec<Coverage>,
    pub snapshot: Snapshot,
}

fn perms(mask: u8) -> String {
    let mut v = Vec::new();
    if mask & PERM_INITIATE != 0 { v.push("제안"); }
    if mask & PERM_VOTE != 0 { v.push("투표"); }
    if mask & PERM_EXECUTE != 0 { v.push("실행"); }
    if v.is_empty() { "-".into() } else { v.join("·") }
}

fn account_disc(name: &str) -> [u8; 8] {
    let h = Sha256::digest(format!("account:{name}").as_bytes());
    let mut d = [0u8; 8];
    d.copy_from_slice(&h[..8]);
    d
}

/// Squads v4 SpendingLimit: disc, multisig, create_key, vault_index u8, mint, amount u64,
/// period u8, remaining u64, last_reset i64, bump u8, members Vec<Pubkey>, destinations Vec<Pubkey>
fn spending_limit_destinations_empty(data: &[u8]) -> Option<bool> {
    let mut o = 8 + 32 + 32 + 1 + 32 + 8 + 1 + 8 + 8 + 1;
    let n_members = u32::from_le_bytes(data.get(o..o + 4)?.try_into().ok()?) as usize;
    o += 4 + 32 * n_members;
    let n_dest = u32::from_le_bytes(data.get(o..o + 4)?.try_into().ok()?) as usize;
    Some(n_dest == 0)
}

pub struct Options {
    pub vault_indexes: Vec<u8>,
    pub guard_program: Address,
}

pub fn collect(rpc: &Rpc, key: &Address, opt: &Options) -> Result<Collected, String> {
    let squads = addr(SQUADS_V4);
    let acc = rpc
        .account(key)?
        .ok_or_else(|| format!("{key}: 계정이 없어요 (주소나 네트워크를 확인하세요)"))?;
    if acc.owner != squads {
        let hint = if acc.owner == addr(SYSTEM) {
            " 일반 지갑이나 Squads vault 주소로 보여요. vault가 아니라 멀티시그 주소(설정 계정)를 넣어 주세요."
        } else {
            ""
        };
        return Err(format!("{key}: Squads v4 멀티시그 계정이 아니에요 (owner {}).{hint}", acc.owner));
    }
    let ms = Multisig::parse(&acc.data).map_err(|e| format!("멀티시그 해석 실패: {e:?}"))?;
    let mut coverage = Vec::new();
    let mut snap = Snapshot { multisig: Some(ms.clone()), ..Default::default() };

    // guard: member == PDA ["signer", multisig] under the guard program, with its config PDA present
    let (guard_signer, _) = Address::find_program_address(&[b"signer", key.as_ref()], &opt.guard_program);
    let (guard_cfg, _) = Address::find_program_address(&[b"guard", key.as_ref()], &opt.guard_program);
    let guard_member = ms.members.iter().any(|m| m.key == guard_signer.to_bytes());
    let mut guard_installed = false;
    let mut guard_seen = GuardSeen::NotMember;
    let mut guard_keys = None;
    let mut guard_layout = None;
    if guard_member {
        // 12-13: same checks as the web (web/kova.js): owner, size (layout 3 = 2129 bytes),
        // discriminator and multisig, then the payment book. An older layout (build D, 1842
        // bytes) is "unknown, protection not verifiable", not installed.
        let (guard_book, _) = Address::find_program_address(&[b"book", key.as_ref()], &opt.guard_program);
        let layout_check = |a: &crate::rpc::Account| -> Result<(), String> {
            if a.data.get(0..8) != Some(&DISC_GUARD_CONFIG[..]) || a.data.get(8..40) != Some(key.as_ref()) {
                return Err("이 금고의 가드 설정인지 확인할 수 없어요 (판별자나 멀티시그가 다름)".into());
            }
            match rpc.account(&guard_book) {
                Ok(Some(b)) if b.owner == opt.guard_program && b.data.len() == GUARD_BOOK_LEN && b.data.get(0..8) == Some(&DISC_GUARD_BOOK[..]) => Ok(()),
                Ok(_) => Err(format!("지급 기록 장부를 확인하지 못했어요 ({guard_book})")),
                Err(e) => Err(format!("지급 기록 장부 조회 실패: {e}")),
            }
        };
        match rpc.account(&guard_cfg) {
            Ok(Some(a)) if a.owner != opt.guard_program => {
                guard_seen = GuardSeen::Unknown;
                coverage.push(Coverage { item: "가드", status: Status::Failed, note: format!("가드 설정 계정의 소유자가 달라요 (owner {})", a.owner) })
            }
            Ok(Some(a)) if a.data.len() != GUARD_CONFIG_LEN => {
                let layout = if a.data.len() == GUARD_CONFIG_LEN_BUILD_D { "빌드 D" } else { "다른 빌드" };
                guard_layout = Some(layout);
                guard_seen = GuardSeen::Unknown;
                coverage.push(Coverage {
                    item: "가드",
                    status: Status::Unchecked,
                    note: format!("{layout}의 가드예요(설정 {}바이트, 지금 형식은 {GUARD_CONFIG_LEN}바이트). 보호 범위 확인 불가 ({guard_cfg})", a.data.len()),
                })
            }
            Ok(Some(a)) if layout_check(&a).is_err() => {
                guard_layout = Some("레이아웃 3");
                guard_seen = GuardSeen::Unknown;
                coverage.push(Coverage { item: "가드", status: Status::Failed, note: layout_check(&a).unwrap_err() })
            }
            Ok(Some(a)) => {
                guard_layout = Some("레이아웃 3");
                guard_installed = true;
                guard_seen = GuardSeen::Installed;
                // GuardConfig: 8-byte discriminator, multisig, policy_authority, attester
                if let (Some(pa), Some(at)) = (a.data.get(40..72), a.data.get(72..104)) {
                    guard_keys = Some(GuardKeys {
                        policy_authority: Address::new_from_array(pa.try_into().unwrap()),
                        attester: Address::new_from_array(at.try_into().unwrap()),
                    });
                }
                snap.guard = Some(guard_signer.to_bytes());
                // 12-13 (score session): module modes and exit state decide which rules the guard closes
                snap.guard_protection = kova_rules::guard_state::GuardView::parse(&a.data).ok().map(|v| kova_rules::scorer::GuardProtection::from_view(&v));
                coverage.push(Coverage { item: "가드", status: Status::Checked, note: format!("가드 멤버와 설정 계정 확인 ({guard_cfg})") });
            }
            Ok(_) => {
                guard_seen = GuardSeen::ConfigMissing;
                coverage.push(Coverage { item: "가드", status: Status::Checked, note: "가드 PDA가 멤버지만 가드 설정 계정이 없음".into() })
            }
            Err(e) => {
                guard_seen = GuardSeen::Unknown;
                coverage.push(Coverage { item: "가드", status: Status::Failed, note: e })
            }
        }
    } else {
        coverage.push(Coverage { item: "가드", status: Status::Checked, note: "멤버 중 KOVA 가드 없음".into() });
    }

    let members: Vec<MemberRow> = ms
        .members
        .iter()
        .map(|m| {
            let a = Address::new_from_array(m.key);
            MemberRow { key: a, perms: perms(m.mask), single_key: a.is_on_curve(), is_guard: a == guard_signer }
        })
        .collect();

    // vault PDAs
    let mut vaults = Vec::new();
    for &i in &opt.vault_indexes {
        let (v, _) = Address::find_program_address(&[b"multisig", key.as_ref(), b"vault", &[i]], &squads);
        let (sol, sol_status) = match rpc.account(&v) {
            Ok(Some(a)) => (a.lamports as f64 / LAMPORTS_PER_SOL, SolStatus::Checked),
            Ok(None) => (0.0, SolStatus::NoAccount),
            Err(e) => {
                coverage.push(Coverage { item: "vault 잔액", status: Status::Failed, note: format!("vault #{i}: {e}") });
                (0.0, SolStatus::Failed)
            }
        };
        vaults.push(VaultRow { index: i, key: v, sol, sol_status });
    }
    // what this run covers: only the vault indexes asked for (12-04)
    let listed: Vec<String> = opt.vault_indexes.iter().map(|i| format!("#{i}")).collect();
    coverage.push(Coverage {
        item: "vault 범위",
        status: Status::Checked,
        note: format!(
            "지정한 vault {}만 조회함. 다른 vault의 잔액, stake, 토큰, 업그레이드 권한은 이 결과에 없음 (--vaults 0,1 처럼 지정)",
            listed.join(", ")
        ),
    });

    // spending limits
    let sl_disc = account_disc("SpendingLimit");
    let mut spending_limit_lookup = Lookup::Failed;
    match rpc.program_accounts(&squads, vec![memcmp(0, &sl_disc), memcmp(8, key.as_ref())], None) {
        Ok(list) => {
            for (_, a) in &list {
                let empty = spending_limit_destinations_empty(&a.data).unwrap_or(true);
                snap.spending_limits.push(SpendingLimitInfo { destinations_empty: empty });
            }
            spending_limit_lookup = Lookup::Checked;
            coverage.push(Coverage { item: "spending limit", status: Status::Checked, note: format!("{}개", list.len()) });
        }
        Err(e) => coverage.push(Coverage { item: "spending limit", status: Status::Failed, note: e }),
    }

    // keys whose direct authority we look for: single-key members + config_authority (if set)
    let mut single_keys: Vec<Address> = members.iter().filter(|m| m.single_key).map(|m| m.key).collect();
    if !ms.is_autonomous() {
        let ca = Address::new_from_array(ms.config_authority);
        if ca.is_on_curve() && !single_keys.contains(&ca) {
            single_keys.push(ca);
        }
    }

    // stake: withdrawer at offset 44 (u32 tag, u64 rent reserve, staker 32, withdrawer 32)
    let stake = addr(STAKE);
    let mut stake_by_single_key = Vec::new();
    let mut stake_by_vault = 0usize;
    let mut stake_err = None;
    for k in &single_keys {
        match rpc.program_accounts(&stake, vec![memcmp(44, k.as_ref())], Some((0, 0))) {
            Ok(l) if !l.is_empty() => stake_by_single_key.push((*k, l.len())),
            Ok(_) => {}
            Err(e) => { stake_err = Some(e); break; }
        }
    }
    if stake_err.is_none() {
        for v in &vaults {
            match rpc.program_accounts(&stake, vec![memcmp(44, v.key.as_ref())], Some((0, 0))) {
                Ok(l) => stake_by_vault += l.len(),
                Err(e) => { stake_err = Some(e); break; }
            }
        }
    }
    match stake_err {
        None => {
            snap.stake_single_key = stake_by_single_key.iter().map(|(_, n)| *n as u32).sum();
            coverage.push(Coverage {
                item: "stake 권한",
                status: Status::Checked,
                note: format!("단일 키 withdrawer {}개, vault withdrawer {}개", snap.stake_single_key, stake_by_vault),
            });
        }
        Some(e) => coverage.push(Coverage { item: "stake 권한", status: Status::Failed, note: e }),
    }

    // SPL token accounts owned by a vault: delegate COption @72, close authority COption @129
    // (slice 72..165). Token and Token-2022 share this base layout.
    let mut tok_err = None;
    let (mut delegated, mut close_other, mut tok_total) = (0u32, 0u32, 0usize);
    'tok: for v in &vaults {
        for prog in [TOKEN, TOKEN_2022] {
            match rpc.program_accounts(&addr(prog), vec![memcmp(32, v.key.as_ref())], Some((72, 93))) {
                Ok(l) => {
                    for (_, a) in &l {
                        let d = &a.data;
                        if d.len() < 93 { continue; }
                        tok_total += 1;
                        if d[0..4] == [1, 0, 0, 0] { delegated += 1; }
                        if d[57..61] == [1, 0, 0, 0] && d[61..93] != v.key.as_ref()[..] { close_other += 1; }
                    }
                }
                Err(e) => { tok_err = Some(e); break 'tok; }
            }
        }
    }
    match tok_err {
        None => {
            snap.token_delegated = delegated;
            snap.token_close_other = close_other;
            coverage.push(Coverage { item: "토큰 위임", status: Status::Checked, note: format!("vault 토큰 계정 {tok_total}개 중 위임 {delegated}개, 다른 close 권한 {close_other}개") });
        }
        Some(e) => coverage.push(Coverage { item: "토큰 위임", status: Status::Failed, note: e }),
    }

    // upgrade authority: ProgramData = u32 tag 3, u64 slot, Option<Pubkey> (flag @12, key @13)
    let loader = addr(LOADER_V3);
    let mut programs = Vec::new();
    let mut upg_err = None;
    let targets: Vec<(Address, bool)> = single_keys
        .iter()
        .map(|k| (*k, true))
        .chain(vaults.iter().map(|v| (v.key, false)))
        .collect();
    for (k, is_single) in &targets {
        let mut needle = vec![1u8];
        needle.extend_from_slice(k.as_ref());
        match rpc.program_accounts(&loader, vec![memcmp(0, &[3, 0, 0, 0]), memcmp(12, &needle)], Some((0, 0))) {
            Ok(l) => {
                for (pd, _) in l {
                    // program account: u32 tag 2 + programdata address
                    let mut pneedle = vec![2u8, 0, 0, 0];
                    pneedle.extend_from_slice(pd.as_ref());
                    let program = rpc
                        .program_accounts(&loader, vec![memcmp(0, &pneedle)], Some((0, 0)))
                        .ok()
                        .and_then(|v| v.first().map(|(p, _)| *p));
                    programs.push(ProgramRow { program, programdata: pd, authority: *k, authority_is_single_key: *is_single });
                }
            }
            Err(e) => { upg_err = Some(e); break; }
        }
    }
    match upg_err {
        None => {
            snap.upgrade_single_key = programs.iter().any(|p| p.authority_is_single_key);
            coverage.push(Coverage {
                item: "업그레이드 권한",
                status: Status::Checked,
                note: format!("관련 프로그램 {}개", programs.len()),
            });
        }
        Some(e) => coverage.push(Coverage { item: "업그레이드 권한", status: Status::Failed, note: e }),
    }

    coverage.push(Coverage {
        item: "durable nonce",
        status: Status::Unchecked,
        note: "System 프로그램 전체 조회가 필요해 공개 RPC로는 못 찾음. 멤버 거래 기록 분석은 다음 단계".into(),
    });
    coverage.push(Coverage {
        item: "프로토콜 admin",
        status: Status::Unchecked,
        note: "프로토콜마다 admin 위치가 달라 규칙만으로는 못 찾음 → --trace(AI 코드 추적) 대상".into(),
    });
    coverage.push(Coverage {
        item: "핫월렛 출금 증명",
        status: Status::NotApplicable,
        note: "멀티시그 입력에는 해당 없음 (단일 키 지갑 진단은 다음 단계)".into(),
    });

    Ok(Collected {
        multisig_key: *key,
        multisig: ms,
        members,
        vaults,
        guard_installed,
        guard_seen,
        guard_signer,
        guard_keys,
        guard_layout,
        spending_limit_lookup,
        stake_by_single_key,
        stake_by_vault,
        programs,
        coverage,
        snapshot: snap,
    })
}

//! Signing commands (12-12): `kova install`, `kova propose`, `kova crank`.
//! They send transactions with a key file the user gives. Mainnet is refused (checked by
//! genesis hash). Without `--yes` they only print what they would send.

use crate::collect::{addr, SQUADS_V4};
use crate::rpc::Rpc;
use crate::tx::{self, Outer, PolicyArgs};
use kova_rules::guard_ix;
use kova_rules::guard_state::{reason_name, verdict_name, GuardView, ReviewView};
use kova_rules::squads::{ConfigAction, ConfigTransaction, Member, Multisig, Proposal, ProposalStatus, VaultTransaction, PERM_EXECUTE, PERM_INITIATE, PERM_VOTE};
use solana_address::Address;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_signer::Signer;
use std::str::FromStr;

pub const DEFAULT_SIGNING_RPC: &str = "https://api.devnet.solana.com";
const REASON_ROTATION: u8 = 29;

struct Args {
    positional: Vec<String>,
    opts: Vec<(String, Option<String>)>,
}

/// Options that take no value.
const FLAGS: &[&str] = &["--yes", "--dry-run", "--send-blocked", "--no-approve", "--unlisted-token-proof", "--apply", "--cancel"];

impl Args {
    fn parse(args: &[String], known: &[&str]) -> Result<Self, String> {
        let mut positional = vec![];
        let mut opts = vec![];
        let mut it = args.iter();
        while let Some(a) = it.next() {
            if a.starts_with("--") {
                if !known.contains(&a.as_str()) {
                    return Err(format!("알 수 없는 옵션: {a}"));
                }
                if FLAGS.contains(&a.as_str()) {
                    opts.push((a.clone(), None));
                } else {
                    let v = it.next().ok_or(format!("{a} 값 필요"))?;
                    opts.push((a.clone(), Some(v.clone())));
                }
            } else {
                positional.push(a.clone());
            }
        }
        Ok(Args { positional, opts })
    }
    fn get(&self, k: &str) -> Option<&str> {
        self.opts.iter().rev().find(|(n, _)| n == k).and_then(|(_, v)| v.as_deref())
    }
    fn all(&self, k: &str) -> Vec<&str> {
        self.opts.iter().filter(|(n, _)| n == k).filter_map(|(_, v)| v.as_deref()).collect()
    }
    fn has(&self, k: &str) -> bool {
        self.opts.iter().any(|(n, _)| n == k)
    }
    fn need(&self, k: &str, what: &str) -> Result<&str, String> {
        self.get(k).ok_or_else(|| format!("{k} 가 필요해요 ({what})"))
    }
    fn address(&self, k: &str) -> Result<Option<Address>, String> {
        self.get(k).map(|v| Address::from_str(v).map_err(|e| format!("{k} 주소 오류 {v}: {e}"))).transpose()
    }
    fn int(&self, k: &str, default: i64) -> Result<i64, String> {
        match self.get(k) {
            None => Ok(default),
            Some(v) => v.parse().map_err(|_| format!("{k} 값 오류: {v}")),
        }
    }
    fn rpc(&self) -> Rpc {
        let url = self.get("--rpc").map(String::from).or_else(|| std::env::var("KOVA_SIGNING_RPC_URL").ok().filter(|s| !s.is_empty()));
        Rpc::new(url.as_deref().unwrap_or(DEFAULT_SIGNING_RPC))
    }
}

fn guard_program(a: &Args) -> Result<Address, String> {
    a.address("--guard-program")?.ok_or("--guard-program 가 필요해요 (설치할 KOVA 가드 프로그램 ID)".into())
}

/// The guard program must be an upgradeable program. A dev-mode build (short waits,
/// `KOVA-DEV-BUILD` in its binary) is refused unless `KOVA_DEV=1` (12-12, like the harness).
/// Returns true for a dev build.
fn check_guard_program(rpc: &Rpc, guard: &Address) -> Result<bool, String> {
    let acc = rpc.account(guard)?.ok_or_else(|| format!("가드 프로그램 계정이 이 클러스터에 없어요 ({guard})"))?;
    if acc.owner != addr(crate::collect::LOADER_V3) || acc.data.len() < 36 || acc.data[..4] != [2, 0, 0, 0] {
        return Err(format!("가드 프로그램 ID가 업그레이드 가능 프로그램이 아니에요 ({guard})"));
    }
    let pd = Address::new_from_array(acc.data[4..36].try_into().unwrap());
    let bin = rpc.account(&pd)?.ok_or_else(|| format!("가드 프로그램의 ProgramData 계정을 못 읽었어요 ({pd})"))?;
    let dev = bin.data.windows(DEV_MARKER.len()).any(|w| w == DEV_MARKER);
    // D5 (12-12): the instruction and account layout this CLI writes (layout 3). A guard
    // binary without the marker is another build (build D or earlier, or not KOVA at all)
    // and would misread what we send, so it is refused before anything is signed.
    if !bin.data.windows(LAYOUT_MARKER.len()).any(|w| w == LAYOUT_MARKER) {
        return Err(format!(
            "이 프로그램({guard})에서 KOVA 가드 레이아웃 3(12-12) 표시를 찾지 못했어요. 12-12 이전 빌드이거나 KOVA 가드가 아니에요. 이 CLI가 쓰는 명령 형식과 맞지 않아 멈췄어요"
        ));
    }
    let allowed = std::env::var("KOVA_DEV").map(|v| v == "1").unwrap_or(false);
    if dev && !allowed {
        return Err(format!(
            "이 가드 프로그램({guard})은 개발 모드 빌드예요(KOVA-DEV-BUILD, 대기 단축: 지연 바닥 10초, 탈출 대기 바닥 120초). 운영 바닥 빌드의 ID를 쓰세요. 시험용으로 일부러 쓰는 것이면 KOVA_DEV=1 을 붙여 다시 실행하세요"
        ));
    }
    Ok(dev)
}

const DEV_MARKER: &[u8] = b"KOVA-DEV-BUILD";
/// `GUARD_MARKER` of programs/kova_guard (logged by `initialize`, so it is in the binary)
pub const LAYOUT_MARKER: &[u8] = b"KOVA-GUARD layout 3 (12-12)";

/// `--token-cap MINT:CAP:PROOF_ABOVE` (F8, 12-12), in the mint's own units. At most four.
fn token_caps(a: &Args) -> Result<Vec<kova_rules::decide::TokenCap>, String> {
    let mut out: Vec<kova_rules::decide::TokenCap> = vec![];
    for v in a.all("--token-cap") {
        let p: Vec<&str> = v.split(':').collect();
        let [m, c, t] = p.as_slice() else {
            return Err(format!("--token-cap 은 민트:상한:증명기준 이에요(민트 원 단위 정수): {v}"));
        };
        let mint = Address::from_str(m).map_err(|e| format!("--token-cap 민트 주소 오류 {m}: {e}"))?.to_bytes();
        let cap: u64 = c.parse().map_err(|_| format!("--token-cap 상한 값 오류: {c}"))?;
        let proof_threshold: u64 = t.parse().map_err(|_| format!("--token-cap 증명 기준 값 오류: {t}"))?;
        if out.iter().any(|x| x.mint == mint) {
            return Err(format!("--token-cap 민트가 겹쳐요: {m}"));
        }
        out.push(kova_rules::decide::TokenCap { mint, cap, proof_threshold });
    }
    if out.len() > kova_rules::decide::TOKEN_CAP_LEN {
        return Err(format!("--token-cap 은 {}개까지예요", kova_rules::decide::TOKEN_CAP_LEN));
    }
    Ok(out)
}

fn read_multisig(rpc: &Rpc, ms_key: &Address) -> Result<Multisig, String> {
    let acc = rpc.account(ms_key)?.ok_or("멀티시그 계정이 없어요")?;
    if acc.owner != addr(SQUADS_V4) {
        return Err("Squads v4 멀티시그 계정이 아니에요".into());
    }
    Multisig::parse(&acc.data).map_err(|e| format!("멀티시그 해석 실패: {e:?}"))
}

fn now(rpc: &Rpc) -> i64 {
    rpc.cluster_time().unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0))
}

fn perms(s: &str) -> Result<u8, String> {
    let mut m = 0u8;
    for c in s.chars() {
        m |= match c {
            'i' => PERM_INITIATE,
            'v' => PERM_VOTE,
            'e' => PERM_EXECUTE,
            _ => return Err(format!("--perms 는 i(Initiate), v(Vote), e(Execute) 조합이에요: {s}")),
        };
    }
    if m == 0 {
        return Err("--perms 가 비었어요".into());
    }
    Ok(m)
}

fn not_sent() {
    println!("\n보내지 않았어요. 내용을 확인한 뒤 --yes 를 붙여 다시 실행하면 보내요.");
}

// ---------------------------------------------------------------- address book (12-13)

pub const DEST_OPTS: &[&str] = &["--address", "--keypair", "--guard-program", "--apply", "--cancel", "--rpc", "--yes"];

/// `kova dest <multisig> --guard-program <ID> --keypair <key>`:
///   `--address A`  register A as a withdrawal destination (policy authority key; waits the loosening wait)
///   `--apply`      apply the waiting destination once its wait is over (any key pays the fee)
///   `--cancel`     cancel the waiting destination (policy authority key)
pub fn dest(argv: &[String]) -> Result<(), String> {
    let a = Args::parse(argv, DEST_OPTS)?;
    let ms_key = Address::from_str(a.positional.first().ok_or("멀티시그 주소가 필요해요")?).map_err(|e| format!("멀티시그 주소 오류: {e}"))?;
    let guard = guard_program(&a)?;
    let key = tx::read_keypair(a.need("--keypair", "등록과 취소는 정책 권한자 키, 적용은 수수료를 낼 아무 키")?)?;
    let rpc = a.rpc();
    let cluster = tx::cluster_for_signing(&rpc)?;
    let o = Outer::at(ms_key, &guard);
    let cfg = rpc.account(&o.config)?.ok_or_else(|| format!("가드 설정 계정이 없어요 ({}). 이 가드 프로그램으로 설치되지 않았어요", o.config))?;
    if cfg.owner != guard {
        return Err("가드 설정 계정의 소유자가 가드 프로그램이 아니에요".into());
    }
    let g = GuardView::parse(&cfg.data).map_err(|e| format!("가드 설정을 읽지 못했어요: {e:?}"))?;
    let waiting = g.pending_protocol.as_ref().and_then(|p| p.protocol.as_ref().map(|e| (p, e))).filter(|(_, e)| e.disc == guard_ix::PENDING_DEST_DISC && e.class == guard_ix::PENDING_DEST_CLASS);
    let signer = |k: &Address| AccountMeta::new_readonly(*k, true);
    let (what, ix) = match (a.get("--address"), a.has("--apply"), a.has("--cancel")) {
        (Some(d), false, false) => {
            let d = Address::from_str(d).map_err(|e| format!("--address 주소 오류: {e}"))?;
            if key.pubkey().to_bytes() != g.policy_authority {
                return Err(format!("--keypair 가 이 가드의 정책 권한자가 아니에요(정책 권한자 {})", Address::new_from_array(g.policy_authority)));
            }
            if g.policy.new_dest_cap_lamports > 0 {
                println!("참고: 이 금고의 새 주소 상한은 {}예요. 0이어야 등록한 주소로만 출금돼요(주소록). 0으로 낮추는 것은 강화라 바로 적용돼요", tx::sol(g.policy.new_dest_cap_lamports));
            }
            // decide::loosen_wait: max(policy delay, exit delay, exit floor)
            let wait = g.policy.delay_secs.max(g.policy.exit_delay_secs).max(kova_rules::decide::FLOORS.exit_delay_secs);
            let data = guard_ix::propose_change_data(guard_ix::CHANGE_ADD_DEST, &d.to_bytes(), &guard_ix::ProtocolWire::default());
            (format!("출금 주소 등록 요청: {d}. 운영 바닥 기준 {wait}초 뒤부터 누구나 적용할 수 있어요(개발 모드 빌드는 더 짧아요). 그 사이 정책 권한자가 취소할 수 있어요"),
             Instruction { program_id: guard, accounts: vec![signer(&key.pubkey()), AccountMeta::new(o.config, false)], data })
        }
        (None, true, false) => {
            let (p, e) = waiting.ok_or("대기 중인 출금 주소 등록이 없어요")?;
            let t = now(&rpc);
            if t < p.eta {
                return Err(format!("아직 적용할 수 없어요: 적용 가능 시각 {} ({}초 남음)", p.eta, p.eta - t));
            }
            (format!("출금 주소 등록 적용: {}", Address::new_from_array(e.program)),
             Instruction { program_id: guard, accounts: vec![AccountMeta::new(o.config, false), AccountMeta::new(o.book, false)], data: guard_ix::apply_change_data(guard_ix::CHANGE_ADD_DEST) })
        }
        (None, false, true) => {
            let (_, e) = waiting.ok_or("대기 중인 출금 주소 등록이 없어요")?;
            (format!("출금 주소 등록 취소: {}", Address::new_from_array(e.program)),
             Instruction { program_id: guard, accounts: vec![signer(&key.pubkey()), AccountMeta::new(o.config, false)], data: guard_ix::cancel_change_data(guard_ix::CHANGE_ADD_DEST) })
        }
        _ => return Err("하나만 고르세요: --address <주소> (등록 요청), --apply (적용), --cancel (취소)".into()),
    };
    println!("클러스터 {} ({}), 멀티시그 {ms_key}", cluster.name(), rpc.display_host());
    println!("{what}");
    if !a.has("--yes") {
        not_sent();
        return Ok(());
    }
    let s = tx::send(&rpc, &[ix], &key, &[])?;
    tx::print_sent("주소록", &s, &cluster, &[]);
    if !s.ok {
        return Err(format!("거래가 실패했어요: {}", s.err));
    }
    Ok(())
}

// ---------------------------------------------------------------- install

pub const INSTALL_OPTS: &[&str] = &[
    "--keypair", "--fee-payer", "--customer-vault", "--guard-program", "--attester", "--policy-authority", "--fund",
    "--proof-threshold", "--cap", "--new-dest-cap", "--cap-window", "--delay", "--exit-delay", "--auth-response", "--rpc", "--yes",
    "--token-cap", "--unlisted-token-proof",
];

pub struct Installed {
    pub multisig: Address,
    pub guard: Address,
    pub rpc_url_arg: Option<String>,
}

/// Returns the new multisig when the guard was installed (so main can show `kova score`).
pub fn install(argv: &[String]) -> Result<Option<Installed>, String> {
    let a = Args::parse(argv, INSTALL_OPTS)?;
    if let Some(p) = a.positional.first() {
        return Err(format!("install 은 위치 인자를 받지 않아요: {p}"));
    }
    let guard = guard_program(&a)?;
    let inner_vault = a.address("--customer-vault")?;
    let customer_key = match (a.get("--keypair"), inner_vault) {
        (Some(_), Some(_)) => return Err("--keypair 와 --customer-vault 는 함께 쓰지 않아요".into()),
        (None, None) => return Err("--keypair (고객 키 파일) 또는 --customer-vault (안쪽 멀티시그 vault 주소) 가 필요해요".into()),
        (Some(p), None) => Some(tx::read_keypair(p)?),
        (None, Some(_)) => None,
    };
    let fee_payer = match (a.get("--fee-payer"), &customer_key) {
        (Some(p), _) => tx::read_keypair(p)?,
        (None, Some(k)) => k.insecure_clone(),
        (None, None) => return Err("--customer-vault 를 쓸 때는 --fee-payer (멀티시그 생성 수수료를 낼 키 파일) 가 필요해요".into()),
    };
    let customer = customer_key.as_ref().map(|k| k.pubkey()).or(inner_vault).unwrap();
    let attester = a.address("--attester")?.ok_or("--attester 가 필요해요 (출금 증명자 주소, 고객 쪽 독립 담당자 권장)")?;
    // no default (12-12 review): the policy authority can switch modules off after the policy delay
    let authority = a.address("--policy-authority")?.ok_or("--policy-authority 가 필요해요 (정책을 바꿀 수 있는 주소. 고객 키와 다른 키, 예: 안쪽 멀티시그 vault 권장)")?;
    let fund = a.get("--fund").map(tx::parse_sol).transpose()?.unwrap_or(0);
    let auth_response = match a.get("--auth-response").unwrap_or("reject") {
        "reject" => 0,
        "delay" => 1,
        "rotation" => 2,
        v => return Err(format!("--auth-response 는 reject, delay, rotation 중 하나예요: {v}")),
    };
    let policy = PolicyArgs {
        auth_response,
        delay_secs: a.int("--delay", kova_rules::decide::FLOORS.delay_secs)?,
        exit_delay_secs: a.int("--exit-delay", 7 * 86400)?,
        proof_threshold: tx::parse_sol(a.need("--proof-threshold", "이 금액을 넘는 출금은 증명자 서명 필요, SOL")?)?,
        cap_window_secs: a.int("--cap-window", 3600)?,
        cap_lamports: tx::parse_sol(a.need("--cap", "시간창마다 나갈 수 있는 총액, SOL")?)?,
        new_dest_cap_lamports: tx::parse_sol(a.need("--new-dest-cap", "시간창마다 처음 보는 주소로 나갈 수 있는 총액, SOL")?)?,
        token_caps: token_caps(&a)?,
        unlisted_token_proof: a.has("--unlisted-token-proof"),
    };
    if !kova_rules::decide::policy_within(&policy.to_rules(), &kova_rules::decide::FLOORS) {
        return Err(format!(
            "정책이 운영 바닥 밖이에요: 지연 {}초 이상, 탈출 대기 {}초 이상, 시간창 0초 초과, 지연 ≤ 탈출 대기, 토큰 상한은 민트마다 하나여야 해요",
            kova_rules::decide::FLOORS.delay_secs,
            kova_rules::decide::FLOORS.exit_delay_secs
        ));
    }

    let rpc = a.rpc();
    let cluster = tx::cluster_for_signing(&rpc)?;
    let dev_build = check_guard_program(&rpc, &guard)?;
    let create_key = Keypair::new();
    let o = Outer::from_create_key(&create_key.pubkey(), &guard);
    let treasury = tx::treasury(&rpc)?;

    println!("클러스터     {} ({})", cluster.name(), rpc.display_host());
    println!("가드 프로그램 {guard}{}", if dev_build { " (개발 모드 빌드: 대기 단축, KOVA_DEV=1 로 허용함)" } else { "" });
    println!("바깥 멀티시그 {} (새로 만듦, 2-of-2, autonomous, time_lock 0. 주소는 실행할 때마다 새로 정해져요)", o.ms);
    println!("  time_lock 0 인 이유: 가드의 탈출(exit)은 승인과 실행을 한 명령에서 해요. time_lock 이 0보다 크면 탈출이 실패해요. 대기는 가드 정책(지연, Hold)이 맡아요. 나중에도 time_lock 을 올리지 마세요.");
    println!("  금고(vault 0) {}", o.vault);
    println!("  멤버 고객      {customer} (Initiate, Vote){}", if inner_vault.is_some() { " = 안쪽 멀티시그 vault" } else { "" });
    println!("  멤버 가드 PDA  {} (Vote, Execute)", o.guard_signer);
    println!("가드 설정     {}", o.config);
    println!("정책 권한자   {authority}{}", if authority == customer { " (고객과 같음)" } else { "" });
    if authority == customer {
        println!("  주의: 정책 권한자가 고객 키와 같아요. 이 키가 털리면 정책 완화 대기 {}초(지연과 탈출 대기 중 큰 값) 뒤 가드 모듈을 전부 끈 정책을 적용할 수 있어요.", kova_rules::decide::loosen_wait(&policy.to_rules(), &kova_rules::decide::FLOORS));
        println!("  다른 키(예: 안쪽 멀티시그 vault)를 --policy-authority 로 주세요. 완화 대기를 늘리려면 --exit-delay 를 늘려요(바닥 {}초).", kova_rules::decide::FLOORS.exit_delay_secs);
    }
    println!("증명자       {attester}{}", if attester == customer { " (고객과 같음: 독립 담당자를 권장해요)" } else { "" });
    println!(
        "정책         지연 {}초, 탈출 대기 {}초, 증명 기준 {}, 상한 {} / {}초, 새 주소 상한 {}, M-AUTH {}",
        policy.delay_secs,
        policy.exit_delay_secs,
        tx::sol(policy.proof_threshold),
        tx::sol(policy.cap_lamports),
        policy.cap_window_secs,
        tx::sol(policy.new_dest_cap_lamports),
        ["거부", "지연 후 실행", "등록한 권한 교체만"][auth_response as usize]
    );
    println!("수수료 지불자 {}", fee_payer.pubkey());
    if fund > 0 {
        println!("금고에 넣을 돈 {} (지불자 → 금고)", tx::sol(fund));
    }
    println!("거래         1) Squads multisig_create_v2{}  2) 가드 initialize{}", if fund > 0 { " + 금고 입금" } else { "" }, if inner_vault.is_some() { "(안쪽 멀티시그 안건으로, 아래 출력)" } else { "" });
    if !a.has("--yes") {
        not_sent();
        return Ok(None);
    }

    let mut ixs = vec![tx::multisig_create_ix(&fee_payer.pubkey(), &create_key.pubkey(), &o.ms, &treasury, 2, 0, &[(customer, PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)])];
    if fund > 0 {
        ixs.push(tx::transfer_ix(&fee_payer.pubkey(), &o.vault, fund));
    }
    println!("\n보내는 중…");
    let s = tx::send(&rpc, &ixs, &fee_payer, &[&create_key])?;
    tx::print_sent("1) 멀티시그 생성", &s, &cluster, &[o.vault]);
    if !s.ok {
        return Err("멀티시그 생성이 실패해 멈췄어요".into());
    }
    match customer_key {
        Some(ck) => {
            let ix = tx::guard_init_ix(&o, &fee_payer.pubkey(), &customer, &authority, &attester, &policy);
            let s = tx::send(&rpc, &[ix], &fee_payer, &[&ck])?;
            tx::print_sent("2) 가드 initialize", &s, &cluster, &[]);
            if !s.ok {
                return Err("가드 initialize 가 실패했어요. 멀티시그는 만들어졌지만 가드가 없어요. 이 멀티시그는 쓰지 말고 다시 설치하세요".into());
            }
            println!("\n설치했어요. 고객 키 하나로는 이제 금고에서 아무것도 실행되지 않고, 가드 검토를 거쳐야 해요.");
            Ok(Some(Installed { multisig: o.ms, guard, rpc_url_arg: a.get("--rpc").map(String::from) }))
        }
        None => {
            let ix = tx::guard_init_ix(&o, &customer, &customer, &authority, &attester, &policy);
            println!("\n2) 가드 initialize 는 보내지 않았어요. 고객 멤버가 안쪽 멀티시그 vault라서, 안쪽 멀티시그의 안건으로 실행해야 해요.");
            println!("   아래 명령 하나를 안쪽 멀티시그 vault 거래로 올리고 안쪽 정족수로 승인, 실행하세요.");
            println!("   지불자 계정도 안쪽 vault예요. 가드 설정 계정 rent(약 0.014 SOL)가 안쪽 vault에 있어야 해요.");
            println!("   바깥 멀티시그에 안건을 하나라도 만들기 전에 실행해야 해요(안건 번호가 0일 때만 설치돼요).");
            println!("{}", serde_json::to_string_pretty(&tx::ix_json(&ix)).unwrap());
            Ok(None)
        }
    }
}

// ---------------------------------------------------------------- propose

pub const PROPOSE_OPTS: &[&str] = &[
    "--keypair", "--fee-payer", "--to", "--sol", "--vault-index", "--add-member", "--perms", "--remove-member", "--threshold", "--guard-program", "--rpc", "--yes", "--no-approve",
    "--inner", "--inner-vault-index",
];

pub fn propose(argv: &[String]) -> Result<(), String> {
    let a = Args::parse(argv, PROPOSE_OPTS)?;
    let ms_key = Address::from_str(a.positional.first().ok_or("멀티시그 주소가 필요해요")?).map_err(|e| format!("멀티시그 주소 오류: {e}"))?;
    let customer = tx::read_keypair(a.need("--keypair", "안건을 만들고 승인할 고객 멤버 키 파일")?)?;
    let fee_payer = match a.get("--fee-payer") {
        Some(p) => tx::read_keypair(p)?,
        None => customer.insecure_clone(),
    };
    // the guard id only names PDAs in the hint below; no default (the CLI default is a dev-mode build)
    let guard_arg = a.address("--guard-program")?;
    let o = Outer::at(ms_key, &guard_arg.unwrap_or(ms_key));
    let kind = match (a.get("--to"), a.get("--add-member"), a.get("--remove-member"), a.get("--threshold")) {
        (Some(to), None, None, None) => {
            let to = Address::from_str(to).map_err(|e| format!("--to 주소 오류: {e}"))?;
            let l = tx::parse_sol(a.need("--sol", "보낼 금액, SOL")?)?;
            let vi = a.int("--vault-index", 0)?;
            let vi = u8::try_from(vi).map_err(|_| format!("--vault-index 값 오류: {vi}"))?;
            let from = o.vault_at(vi);
            Kind::Vault(vi, vec![tx::transfer_ix(&from, &to, l)], format!("vault {vi} ({from}) → {to}, {}", tx::sol(l)))
        }
        (None, Some(m), None, None) => {
            let k = Address::from_str(m).map_err(|e| format!("--add-member 주소 오류: {e}"))?;
            let mask = perms(a.need("--perms", "새 멤버 권한, 예: ive")?)?;
            Kind::Config(vec![ConfigAction::AddMember(Member { key: k.to_bytes(), mask })], format!("설정 변경: 멤버 추가 {k} (권한 {mask})"))
        }
        (None, None, Some(m), None) => {
            let k = Address::from_str(m).map_err(|e| format!("--remove-member 주소 오류: {e}"))?;
            Kind::Config(vec![ConfigAction::RemoveMember(k.to_bytes())], format!("설정 변경: 멤버 제거 {k}"))
        }
        (None, None, None, Some(t)) => {
            let t: u16 = t.parse().map_err(|_| format!("--threshold 값 오류: {t}"))?;
            Kind::Config(vec![ConfigAction::ChangeThreshold(t)], format!("설정 변경: 정족수 {t}"))
        }
        _ => return Err("안건 종류를 하나만 고르세요: --to 와 --sol (SOL 이체), --add-member 와 --perms, --remove-member, --threshold".into()),
    };

    let rpc = a.rpc();
    let cluster = tx::cluster_for_signing(&rpc)?;
    let ms = read_multisig(&rpc, &ms_key)?;
    // D3 (12-12): the outer customer member is an inner multisig's vault (the board).
    // The outer create + proposal + approve go into one inner vault proposal.
    if let Some(inner_ms) = a.address("--inner")? {
        return propose_inner(&a, &rpc, &cluster, &o, &ms, inner_ms, &customer, &fee_payer, &kind, guard_arg);
    }
    let me = ms.member(&customer.pubkey().to_bytes()).ok_or("키 파일의 주소가 이 멀티시그 멤버가 아니에요. 고객 멤버가 안쪽 멀티시그 vault이면 --inner <안쪽 멀티시그> 를 붙이세요")?;
    if me.mask & PERM_INITIATE == 0 {
        return Err("키 파일의 멤버에게 Initiate 권한이 없어요".into());
    }
    let approve = !a.has("--no-approve");
    if approve && me.mask & PERM_VOTE == 0 {
        return Err("키 파일의 멤버에게 Vote 권한이 없어요. --no-approve 로 만들기만 할 수 있어요".into());
    }
    let i = ms.transaction_index + 1;
    let (ixs, what) = outer_ixs(&o, i, &kind, &customer.pubkey(), &fee_payer.pubkey(), approve)?;
    println!("클러스터 {} ({})", cluster.name(), rpc.display_host());
    println!("멀티시그 {ms_key}, 새 안건 #{i}");
    println!("내용     {what}");
    println!("고객     {} {}", customer.pubkey(), if approve { "(만들고 승인)" } else { "(만들기만)" });
    if !a.has("--yes") {
        not_sent();
        return Ok(());
    }
    let s = tx::send(&rpc, &ixs, &fee_payer, &[&customer])?;
    tx::print_sent(&format!("#{i} 안건 생성{}", if approve { "과 고객 승인" } else { "" }), &s, &cluster, &[]);
    if !s.ok {
        return Err("안건 생성이 실패했어요".into());
    }
    println!("\n다음: 가드 검토와 실행은 누구나 부를 수 있어요. kova crank {ms_key} --guard-program {} --keypair <수수료 낼 키 파일>", guard_arg.map(|g| g.to_string()).unwrap_or_else(|| "<가드 ID>".into()));
    Ok(())
}

/// Serialized size of a legacy transaction with these instructions (one empty signature
/// per required signer).
fn tx_size(ixs: &[Instruction], payer: &Address) -> usize {
    let t = solana_transaction::Transaction::new_unsigned(solana_message::Message::new(ixs, Some(payer)));
    bincode::serialize(&t).map(|b| b.len()).unwrap_or(usize::MAX)
}

/// What `kova propose` asks for (outer multisig): a vault transaction or a config change.
enum Kind {
    Vault(u8, Vec<Instruction>, String),
    Config(Vec<ConfigAction>, String),
}

/// The outer instructions for proposal `i`, created (and approved unless `approve` is false)
/// by `member`, rent paid by `rent_payer`.
fn outer_ixs(o: &Outer, i: u64, kind: &Kind, member: &Address, rent_payer: &Address, approve: bool) -> Result<(Vec<Instruction>, String), String> {
    let (mut ixs, what) = match kind {
        Kind::Vault(vi, inner, what) => {
            let msg = tx::compile_vault_message(&o.vault_at(*vi), inner);
            (vec![tx::vault_tx_create_ix(o, i, *vi, member, rent_payer, &msg)], what.clone())
        }
        Kind::Config(actions, what) => (vec![tx::config_tx_create_ix(o, i, member, rent_payer, actions)?], what.clone()),
    };
    ixs.push(tx::proposal_create_ix(o, i, member, rent_payer));
    if approve {
        ixs.push(tx::approve_ix(o, member, i));
    }
    Ok((ixs, what))
}

/// D3: `kova propose <OUTER> --inner <INNER> --keypair <inner member>`. The outer customer
/// member is the inner vault, so the outer instructions are signed by that vault inside an
/// inner vault transaction. The key file only creates and approves the inner proposal; the
/// other board members approve it in Squads and it is executed there. The inner vault pays
/// the outer rent (about 0.004 SOL for a transfer) and needs that balance.
#[allow(clippy::too_many_arguments)]
fn propose_inner(a: &Args, rpc: &Rpc, cluster: &tx::Cluster, o: &Outer, ms: &Multisig, inner_ms: Address, member: &Keypair, fee_payer: &Keypair, kind: &Kind, guard_arg: Option<Address>) -> Result<(), String> {
    let inner = read_multisig(rpc, &inner_ms)?;
    let ivi = a.int("--inner-vault-index", 0)?;
    let ivi = u8::try_from(ivi).map_err(|_| format!("--inner-vault-index 값 오류: {ivi}"))?;
    let io = Outer::at(inner_ms, &inner_ms);
    let inner_vault = io.vault_at(ivi);
    let board = ms.member(&inner_vault.to_bytes()).ok_or_else(|| format!("안쪽 vault {inner_vault} 가 바깥 멀티시그 멤버가 아니에요"))?;
    if board.mask & PERM_INITIATE == 0 {
        return Err("바깥 멀티시그에서 안쪽 vault 멤버에게 Initiate 권한이 없어요".into());
    }
    let approve = !a.has("--no-approve");
    if approve && board.mask & PERM_VOTE == 0 {
        return Err("바깥 멀티시그에서 안쪽 vault 멤버에게 Vote 권한이 없어요. --no-approve 로 만들기만 할 수 있어요".into());
    }
    let me = inner.member(&member.pubkey().to_bytes()).ok_or("키 파일의 주소가 안쪽 멀티시그 멤버가 아니에요")?;
    if me.mask & PERM_INITIATE == 0 {
        return Err("키 파일의 멤버에게 안쪽 멀티시그 Initiate 권한이 없어요".into());
    }
    let i = ms.transaction_index + 1;
    let (outer, what) = outer_ixs(o, i, kind, &inner_vault, &inner_vault, approve)?;
    let j = inner.transaction_index + 1;
    let msg = tx::compile_vault_message(&inner_vault, &outer);
    let mut ixs = vec![tx::vault_tx_create_ix(&io, j, ivi, &member.pubkey(), &fee_payer.pubkey(), &msg), tx::proposal_create_ix(&io, j, &member.pubkey(), &fee_payer.pubkey())];
    let vote = me.mask & PERM_VOTE != 0;
    if vote {
        ixs.push(tx::approve_ix(&io, &member.pubkey(), j));
    }
    // the outer instructions travel inside this transaction: check the 1,232-byte limit first
    let size = tx_size(&ixs, &fee_payer.pubkey());
    if size > 1232 {
        return Err(format!(
            "감싼 안건 거래가 크기 한도(1232바이트)를 넘어요: {size}바이트. --fee-payer 를 빼서 서명을 하나로 줄이거나, 안건 내용(이체 수, 멤버 변경 수)을 나누세요"
        ));
    }
    println!("클러스터 {} ({})", cluster.name(), rpc.display_host());
    println!("바깥 멀티시그 {}, 새 안건 #{i} (안쪽 vault {inner_vault} 가 만들고 {})", o.ms, if approve { "승인" } else { "만들기만" });
    println!("내용         {what}");
    println!("안쪽 멀티시그 {inner_ms}, 감싸는 안건 #{j} (정족수 {}), 키 파일 멤버 {} {}", inner.threshold, member.pubkey(), if vote { "만들고 승인" } else { "만들기만(Vote 권한 없음)" });
    println!("안쪽 #{j} 이 실행되기 전에 바깥 안건이 하나라도 새로 생기면 번호 #{i} 가 어긋나 실행이 실패해요. 그때는 다시 만드세요");
    if !a.has("--yes") {
        not_sent();
        return Ok(());
    }
    let s = tx::send(rpc, &ixs, fee_payer, &[member])?;
    tx::print_sent(&format!("안쪽 #{j} 안건 생성{}", if vote { "과 승인" } else { "" }), &s, cluster, &[]);
    if !s.ok {
        return Err("안쪽 안건 생성이 실패했어요".into());
    }
    println!("\n다음: 안쪽 멀티시그 다른 멤버가 #{j} 을 승인하고 Squads에서 실행하면 바깥 #{i} 가 생겨요.");
    println!("그 뒤 가드 검토와 실행은 누구나: kova crank {} --guard-program {} --keypair <수수료 낼 키 파일>", o.ms, guard_arg.map(|g| g.to_string()).unwrap_or_else(|| "<가드 ID>".into()));
    Ok(())
}

// ---------------------------------------------------------------- crank

pub const CRANK_OPTS: &[&str] = &["--keypair", "--guard-program", "--rpc", "--dry-run", "--send-blocked"];

#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    Review,
    Execute(Vec<AccountMeta>),
    /// with the reason shown to the user
    Skip(String),
}

/// What crank does with one proposal. Pure, so it is unit tested without a chain.
pub fn plan(status: Option<ProposalStatus>, record: Option<&ReviewView>, now: i64, pass: Result<Vec<AccountMeta>, String>) -> Plan {
    match (status, record) {
        (None, _) => Plan::Skip("Squads 안건 없음".into()),
        (Some(ProposalStatus::Draft(_)), _) => Plan::Skip("Draft: 아직 투표를 받지 않음".into()),
        (Some(ProposalStatus::Active(_)), None) => Plan::Review,
        (Some(ProposalStatus::Active(_)), Some(_)) => Plan::Skip("가드는 검토했고 다른 멤버의 표를 기다림".into()),
        (Some(ProposalStatus::Approved(_)), None) => Plan::Skip("Approved인데 가드 검토 기록이 없음: 가드 없이 승인된 안건이에요, 확인하세요".into()),
        (Some(ProposalStatus::Approved(_)), Some(r)) => {
            if r.cancel_requested {
                Plan::Skip("고객이 취소를 요청함: 실행하지 않음 (cancel_proposal 로 마무리)".into())
            } else if now < r.hold_until {
                Plan::Skip(format!("Hold, 사유 {} {}: {}초 남음", r.reason, reason_name(r.reason), r.hold_until - now))
            } else {
                match pass {
                    Ok(p) => Plan::Execute(p),
                    Err(e) => Plan::Skip(e),
                }
            }
        }
        (Some(s), _) => Plan::Skip(format!("{s:?}: 할 일 없음")),
    }
}

struct Item {
    index: u64,
    status: Option<ProposalStatus>,
    record: Option<ReviewView>,
    pass: Result<Vec<AccountMeta>, String>,
}

fn scan(rpc: &Rpc, o: &Outer, n: u64) -> Result<Vec<Item>, String> {
    let squads = addr(SQUADS_V4);
    let mut keys = vec![];
    for i in 1..=n {
        keys.push(o.proposal(i));
        keys.push(o.record(i));
        keys.push(o.tx(i));
        keys.push(o.rotation_receipt(i));
    }
    let accs = rpc.accounts(&keys)?;
    let mut out = vec![];
    for (j, i) in (1..=n).enumerate() {
        let (p, r, t, rr) = (&accs[4 * j], &accs[4 * j + 1], &accs[4 * j + 2], &accs[4 * j + 3]);
        let status = p.as_ref().filter(|a| a.owner == squads).and_then(|a| Proposal::parse(&a.data).ok()).map(|p| p.status);
        let record = r.as_ref().filter(|a| a.owner == o.guard).and_then(|a| ReviewView::parse(&a.data).ok());
        let pass = match t.as_ref().filter(|a| a.owner == squads) {
            None => Err("Squads 거래 계정 없음".into()),
            Some(a) => {
                if let Ok(vt) = VaultTransaction::parse(&a.data) {
                    match tx::vault_execute_accounts(&vt) {
                        None => Err("주소 조회표(ALT)를 쓰는 안건: crank 범위 밖이라 건너뜀".into()),
                        Some(mut p) => {
                            // reason 29: the receipt goes last when it exists (the guard ignores it otherwise)
                            if record.as_ref().is_some_and(|x| x.reason == REASON_ROTATION) && rr.as_ref().is_some_and(|a| a.owner == o.guard) {
                                p.push(AccountMeta::new_readonly(o.rotation_receipt(i), false));
                            }
                            Ok(p)
                        }
                    }
                } else if ConfigTransaction::parse(&a.data).is_ok() {
                    Ok(vec![])
                } else {
                    Err("거래 계정을 해석하지 못함".into())
                }
            }
        };
        out.push(Item { index: i, status, record, pass });
    }
    Ok(out)
}

fn status_short(s: &Option<ProposalStatus>) -> String {
    s.as_ref().map(|s| format!("{s:?}").split('(').next().unwrap_or("").to_string()).unwrap_or_else(|| "없음".into())
}

pub fn crank(argv: &[String]) -> Result<(), String> {
    let a = Args::parse(argv, CRANK_OPTS)?;
    let ms_key = Address::from_str(a.positional.first().ok_or("멀티시그 주소가 필요해요")?).map_err(|e| format!("멀티시그 주소 오류: {e}"))?;
    let guard = guard_program(&a)?;
    let dry = a.has("--dry-run");
    let payer = if dry { None } else { Some(tx::read_keypair(a.need("--keypair", "검토와 실행 수수료를 낼 키 파일, 누구의 키여도 돼요")?)?) };
    let rpc = a.rpc();
    let cluster = tx::cluster_for_signing(&rpc)?;
    let o = Outer::at(ms_key, &guard);
    let cfg = rpc.account(&o.config)?.ok_or_else(|| format!("가드 설정 계정이 없어요 ({}). 이 가드 프로그램으로 설치되지 않았어요", o.config))?;
    if cfg.owner != guard {
        return Err("가드 설정 계정의 소유자가 가드 프로그램이 아니에요".into());
    }
    GuardView::parse(&cfg.data).map_err(|e| format!("가드 설정을 읽지 못했어요: {e:?}"))?;
    let ms = read_multisig(&rpc, &ms_key)?;
    println!("클러스터 {} ({}), 멀티시그 {ms_key}, 안건 {}개", cluster.name(), rpc.display_host(), ms.transaction_index);
    let t = now(&rpc);
    let items = scan(&rpc, &o, ms.transaction_index)?;

    // 1) reviews
    let mut reviewed = 0;
    for it in &items {
        let p = plan(it.status, it.record.as_ref(), t, Err(String::new()));
        if p != Plan::Review {
            continue;
        }
        match &payer {
            None => println!("  #{} {}: review 할 차례", it.index, status_short(&it.status)),
            Some(k) => {
                let s = tx::send(&rpc, &[tx::review_ix(&o, &k.pubkey(), it.index)], k, &[])?;
                tx::print_sent(&format!("#{} review", it.index), &s, &cluster, &[]);
                if s.ok {
                    reviewed += 1;
                    if let Some(r) = rpc.account(&o.record(it.index))?.and_then(|a| ReviewView::parse(&a.data).ok()) {
                        println!("    판정 {} 사유 {} {}{}", verdict_name(r.verdict), r.reason, reason_name(r.reason), if r.verdict == 1 { format!(", hold_until {}", r.hold_until) } else { String::new() });
                    }
                }
            }
        }
    }
    // 2) executes, after reading again so a proposal approved in step 1 can run now
    let items = if reviewed > 0 { scan(&rpc, &o, ms.transaction_index)? } else { items };
    let t = if reviewed > 0 { now(&rpc) } else { t };
    for it in items {
        let p = plan(it.status, it.record.as_ref(), t, it.pass);
        match p {
            Plan::Review => {}
            Plan::Skip(why) => {
                if !matches!(it.status, Some(ProposalStatus::Executed(_) | ProposalStatus::Rejected(_) | ProposalStatus::Cancelled(_))) {
                    println!("  #{} {}: {why}", it.index, status_short(&it.status));
                }
            }
            Plan::Execute(pass) => {
                let Some(k) = &payer else {
                    println!("  #{} Approved: execute 할 차례", it.index);
                    continue;
                };
                let ix = tx::execute_ix(&o, it.index, &pass, &k.pubkey());
                // a blocked execute lands Ok and only writes a record: simulate first and
                // send it only when asked, so a repeated crank does not pay for it each time
                if !a.has("--send-blocked") {
                    if let Some(r) = simulate_blocked(&rpc, &ix, k)? {
                        println!("  #{} Approved: 실행하면 가드가 막아요(사유 {r} {}). 보내지 않았어요. 막힌 기록을 체인에 남기려면 --send-blocked, 거두려면 두 단계 취소", it.index, reason_name(r));
                        continue;
                    }
                }
                let s = tx::send(&rpc, &[ix], k, &[])?;
                tx::print_sent(&format!("#{} execute", it.index), &s, &cluster, &[]);
            }
        }
    }
    Ok(())
}

/// Some(reason) when the guard would block this execute (simulation, nothing sent).
fn simulate_blocked(rpc: &Rpc, ix: &Instruction, payer: &Keypair) -> Result<Option<u8>, String> {
    use base64::{engine::general_purpose::STANDARD as B64, Engine};
    let bh = tx::blockhash(rpc)?;
    let t = solana_transaction::Transaction::new(&[payer], solana_message::Message::new(std::slice::from_ref(ix), Some(&payer.pubkey())), bh);
    let raw = B64.encode(bincode::serialize(&t).map_err(|e| e.to_string())?);
    let v = rpc.call("simulateTransaction", serde_json::json!([raw, {"encoding": "base64", "commitment": "confirmed", "sigVerify": false}]))?;
    let logs: Vec<String> = v["value"]["logs"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    Ok(logs.iter().find_map(|l| l.split("kova: execute blocked, reason ").nth(1).and_then(|r| r.trim().parse().ok())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(verdict: u8, reason: u8, hold_until: i64, cancel: bool) -> ReviewView {
        ReviewView { config: [0; 32], tx_index: 1, kind: 0, reviewed_at: 0, verdict, reason, hold_until, cancel_requested: cancel, payer: [0; 32], last_block_reason: 0, last_block_at: 0 }
    }

    #[test]
    fn crank_plan() {
        let ok = || Ok(vec![]);
        assert_eq!(plan(Some(ProposalStatus::Active(1)), None, 10, ok()), Plan::Review);
        assert!(matches!(plan(Some(ProposalStatus::Active(1)), Some(&rec(0, 0, 0, false)), 10, ok()), Plan::Skip(_)));
        assert_eq!(plan(Some(ProposalStatus::Approved(1)), Some(&rec(0, 0, 0, false)), 10, ok()), Plan::Execute(vec![]));
        assert!(matches!(plan(Some(ProposalStatus::Approved(1)), Some(&rec(1, 1, 100, false)), 10, ok()), Plan::Skip(s) if s.contains("90초")));
        assert_eq!(plan(Some(ProposalStatus::Approved(1)), Some(&rec(1, 1, 100, false)), 100, ok()), Plan::Execute(vec![]));
        assert!(matches!(plan(Some(ProposalStatus::Approved(1)), Some(&rec(0, 0, 0, true)), 10, ok()), Plan::Skip(s) if s.contains("취소")));
        assert!(matches!(plan(Some(ProposalStatus::Approved(1)), None, 10, ok()), Plan::Skip(_)));
        assert!(matches!(plan(Some(ProposalStatus::Approved(1)), Some(&rec(0, 0, 0, false)), 10, Err("ALT".into())), Plan::Skip(s) if s == "ALT"));
        assert!(matches!(plan(Some(ProposalStatus::Executed(1)), None, 10, ok()), Plan::Skip(_)));
    }
}

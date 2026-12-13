//! kova CLI
//!   kova score <MULTISIG> [--rpc URL] [--vaults 0,1] [--guard-program ID] [--json] [--trace]
//!   kova rules
//!   kova web [--port N] [--rpc URL]
//!   kova watch <MULTISIG> [--rpc URL] [--guard-program ID] [--json] [--follow [--interval S] [--webhook URL]]
//!   kova install | propose | crank   (12-12, sign and send; mainnet refused)
#![recursion_limit = "256"]

mod collect;
mod ops;
mod rpc;
mod trace;
mod tx;
mod watch;
mod web;

use collect::{Collected, Options, SolStatus, Status};
use kova_rules::install::{install_check, GuardSeen, InstallCheck, InstallState};
use kova_rules::scorer::{rules_for_input, score, CheckState, Report, Severity, CRITICAL_CAP, RULES};
use serde_json::json;
use solana_address::Address;
use std::process::ExitCode;
use std::str::FromStr;

pub const DEFAULT_RPC: &str = "https://api.mainnet-beta.solana.com";

const USAGE: &str = "\
kova: 온체인 설정이 어떤 사건 유형에 열려 있는지 진단하고, 막는 모듈을 알려줘요.

사용법
  kova score <멀티시그 주소> [옵션]
  kova rules
  kova web [--port 8765] [--rpc URL]   진단 웹 화면 (127.0.0.1에서만 열림)
  kova watch <멀티시그 주소> [--rpc URL] [--guard-program ID] [--json]
             [--follow [--interval 30] [--webhook https://..] [--rounds N]]
                                       가드에 걸려 기다리는 것(대기 중 정책과 바뀌는 항목 전부, 키와 프로토콜 교체 대기,
                                       탈출 요청, Hold와 실행 전 안건, 실행이 막힌 사유)을 읽기만 해서 보여 줘요
                                       --follow: interval 초마다 다시 읽고, 바뀌면 출력하고 웹훅에 JSON을 POST 해요
                                       (웹훅은 https 주소, 또는 이 PC(127.0.0.1, localhost)의 http 주소만)

거래를 보내는 명령 (12-12, 기본 RPC는 devnet, 메인넷은 거부, --yes 가 없으면 보낼 내용만 보여 줘요)
  kova install --keypair <고객 키 파일> --guard-program <ID> --attester <주소> --policy-authority <주소>
               --proof-threshold <SOL> --cap <SOL> --new-dest-cap <SOL> [--yes]
               [--fee-payer <키 파일>] [--fund <SOL>] [--delay 60]
               [--exit-delay 604800] [--cap-window 3600] [--auth-response reject|delay|rotation]
               [--token-cap <민트>:<상한>:<증명 기준> (민트 원 단위, 4개까지)] [--unlisted-token-proof]
               [--customer-vault <안쪽 멀티시그 vault>]  (이때는 --keypair 대신, initialize 를 출력만 해요)
                                       새 바깥 2-of-2 멀티시그(고객 + 가드)를 만들고 가드를 설치해요
  kova propose <멀티시그> --keypair <고객 키 파일> (--to <주소> --sol <SOL> | --add-member <주소> --perms ive
               | --remove-member <주소> | --threshold <N>) [--vault-index 0] [--fee-payer <키 파일>] [--no-approve] [--yes]
               [--inner <안쪽 멀티시그> [--inner-vault-index 0]]
                                       안건을 만들고 고객 표를 던져요(단일 키 고객)
                                       --inner: 고객 멤버가 안쪽 멀티시그(임원회) vault이면, 바깥 안건 생성과 승인을
                                       안쪽 안건 하나로 감싸 만들어요(키 파일은 안쪽 멤버, 나머지 표와 실행은 Squads에서)
  kova crank <멀티시그> --guard-program <ID> --keypair <수수료 낼 키 파일> [--dry-run] [--send-blocked]
                                       Active 안건은 review, Approved이고 대기가 끝난 안건은 execute 를 불러요(누구나)
                                       가드가 막을 execute 는 모의 실행으로 보고 보내지 않아요(--send-blocked 로 보냄)
  kova dest <멀티시그> --guard-program <ID> --keypair <키 파일> (--address <주소> | --apply | --cancel) [--yes]
                                       출금 주소록(12-13): 정책 권한자가 주소 등록을 요청하면 완화 대기(운영 24시간 이상) 뒤
                                       누구나 적용(--apply)해요. 대기 중에는 정책 권한자가 취소(--cancel)할 수 있어요.
                                       새 주소 상한이 0인 금고는 등록한 주소(또는 전에 지급한 주소)로만 출금돼요
  공통: [--rpc URL] (기본: 환경변수 KOVA_SIGNING_RPC_URL, 없으면 https://api.devnet.solana.com)

score 옵션
  --rpc <URL>            RPC 주소, devnet / mainnet 이름도 됨 (기본: 환경변수 KOVA_RPC_URL, 없으면 mainnet 공개 RPC)
  --vaults <0,1,..>      확인할 vault 인덱스 (기본 0)
  --guard-program <ID>   KOVA 가드 프로그램 ID. 없으면 알려진 가드 둘을 차례로 찾아요
                         (AQvb… 운영 설정, 다음 74kJ… 개발 모드)
  --json                 JSON으로 출력
  --trace                (준비 중) 연결 프로그램 코드의 AI 추적 자리. 아직 AI 연결이 없어
                         KOVA_AI_KEY가 있어도 건너뛰고 그 사실만 출력해요

종료 코드: 0 = 이 멀티시그에 바로 설치 가능하거나 이미 설치됨,
          2 = 설치 전에 고칠 것 있음 또는 판단 불가(지출 한도나 가드 조회 실패), 1 = 오류
watch 종료 코드: 0 = 기다리는 것 없음, 3 = 기다리는 것 있음 또는 해석 못 한 검토 기록 있음(확인 필요),
                1 = 오류";

fn sev(s: Severity) -> &'static str {
    match s {
        Severity::Critical => "치명",
        Severity::High => "높음",
        Severity::Medium => "중간",
        Severity::Info => "정보",
    }
}

fn status(s: Status) -> &'static str {
    match s {
        Status::Checked => "확인",
        Status::Failed => "실패",
        Status::Unchecked => "못 봄",
        Status::NotApplicable => "해당 없음",
    }
}

fn short(a: &Address) -> String {
    let s = a.to_string();
    format!("{}…{}", &s[..4], &s[s.len() - 4..])
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("score") => match cmd_score(&args[1..]) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("오류: {e}");
                ExitCode::from(1)
            }
        },
        Some("web") => match web::serve(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("오류: {e}");
                ExitCode::from(1)
            }
        },
        Some("watch") => match cmd_watch(&args[1..]) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("오류: {e}");
                ExitCode::from(1)
            }
        },
        Some("install") => match ops::install(&args[1..]) {
            Ok(Some(done)) => {
                println!();
                let mut a = vec![done.multisig.to_string(), "--guard-program".to_string(), done.guard.to_string(), "--rpc".to_string()];
                a.push(done.rpc_url_arg.unwrap_or_else(|| std::env::var("KOVA_SIGNING_RPC_URL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| ops::DEFAULT_SIGNING_RPC.to_string())));
                match cmd_score(&a) {
                    Ok(_) => ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("설치 뒤 확인(kova score) 실패: {e}");
                        ExitCode::SUCCESS
                    }
                }
            }
            Ok(None) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("오류: {e}");
                ExitCode::from(1)
            }
        },
        Some("propose") => match ops::propose(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("오류: {e}");
                ExitCode::from(1)
            }
        },
        Some("crank") => match ops::crank(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("오류: {e}");
                ExitCode::from(1)
            }
        },
        Some("dest") => match ops::dest(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("오류: {e}");
                ExitCode::from(1)
            }
        },
        Some("rules") => {
            cmd_rules();
            ExitCode::SUCCESS
        }
        _ => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
    }
}

fn cmd_rules() {
    println!("{:<14} {:<4} {:>4}  {:<28} {}", "규칙", "심각", "감점", "기법", "막는 방법");
    for r in RULES {
        println!("{:<14} {:<4} {:>4}  {:<28} {}", r.id, sev(r.severity), r.weight, r.technique, r.closed_by);
        println!("{:<14} {:<4} {:>4}  └ 위험: {}", "", "", "", r.why);
        println!("{:<14} {:<4} {:>4}  └ 사건: {}", "", "", "", r.incidents);
    }
    println!();
    println!("점수: 100점에서 규칙마다 한 번 감점. 치명이 하나라도 있으면 최대 {CRITICAL_CAP}점.");
    println!("확인 못 한 규칙은 점수에 넣지 않고 최저 점수로 따로 보여 줘요.");
}

fn cmd_watch(args: &[String]) -> Result<ExitCode, String> {
    let mut target = None;
    let mut rpc_url = std::env::var("KOVA_RPC_URL").ok().filter(|s| !s.is_empty());
    let mut given_guard: Option<Address> = None;
    let mut as_json = false;
    let mut follow = false;
    let mut interval: u64 = 30;
    let mut webhook: Option<String> = None;
    let mut rounds: Option<u64> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--rpc" => rpc_url = Some(it.next().ok_or("--rpc 값 필요")?.clone()),
            "--follow" => follow = true,
            "--interval" => interval = it.next().ok_or("--interval 값 필요")?.parse().map_err(|_| "--interval 은 초 단위 정수예요")?,
            "--webhook" => webhook = Some(watch::check_webhook(it.next().ok_or("--webhook 값 필요")?)?),
            "--rounds" => rounds = Some(it.next().ok_or("--rounds 값 필요")?.parse().map_err(|_| "--rounds 는 정수예요")?),
            "--guard-program" => {
                let v = it.next().ok_or("--guard-program 값 필요")?;
                given_guard = Some(Address::from_str(v).map_err(|e| format!("가드 프로그램 ID 오류: {e}"))?);
            }
            "--json" => as_json = true,
            s if s.starts_with("--") => return Err(format!("알 수 없는 옵션: {s}")),
            s => target = Some(Address::from_str(s).map_err(|e| format!("주소 오류 {s}: {e}"))?),
        }
    }
    let target = target.ok_or("멀티시그 주소가 필요해요. `kova` 만 입력하면 사용법이 나와요")?;
    let rpc = rpc::Rpc::new(rpc_url.as_deref().unwrap_or(DEFAULT_RPC));
    if !as_json {
        eprintln!("{} 에서 {} 읽는 중…", rpc.display_host(), target);
    }
    if !follow && (webhook.is_some() || rounds.is_some()) {
        return Err("--webhook 과 --rounds 는 --follow 와 함께 써요".into());
    }
    // 12-13: like score, without --guard-program look for the known guards (production first).
    let pick = match given_guard {
        Some(g) => GuardPick { program: g, auto: false, found: true },
        None => pick_guard(&rpc, &target),
    };
    if pick.auto && !pick.found {
        return Err(guard_program_line(&pick));
    }
    let guard_program = pick.program;
    if !as_json {
        eprintln!("가드 프로그램 {}", guard_program_line(&pick));
    }
    let with_pick = |mut j: serde_json::Value| {
        j["guard_program"] = json!(pick.program.to_string());
        j["guard_program_kind"] = json!(pick.kind());
        j["guard_program_source"] = json!(if pick.auto { "auto" } else { "given" });
        j
    };
    if !follow {
        let w = watch::collect(&rpc, &target, &guard_program)?;
        if as_json {
            println!("{}", serde_json::to_string_pretty(&with_pick(watch::to_json(&w, &rpc.display_host()))).unwrap());
        } else {
            watch::print_text(&w);
        }
        return Ok(if watch::needs_attention(&w) { ExitCode::from(3) } else { ExitCode::SUCCESS });
    }
    // --follow (D2, 12-12): read again every `interval` seconds; print and post only on a change
    let interval = interval.max(5);
    let mut last: Option<String> = None;
    let mut attention = false;
    let mut n = 0u64;
    loop {
        n += 1;
        match watch::collect(&rpc, &target, &guard_program) {
            Ok(w) => {
                let full = with_pick(watch::to_json(&w, &rpc.display_host()));
                let snap = watch::snapshot(&full);
                attention = watch::needs_attention(&w);
                if last.as_deref() != Some(snap.as_str()) {
                    if as_json {
                        println!("{}", serde_json::to_string(&full).unwrap());
                    } else {
                        if last.is_some() {
                            println!("
---- 바뀜 (기준 시각 {}) ----", w.now);
                        }
                        watch::print_text(&w);
                    }
                    if let Some(url) = &webhook {
                        let first = last.is_none();
                        match watch::post_webhook(url, &target, first, &full) {
                            Ok(code) => eprintln!("웹훅 보냄 ({code})"),
                            Err(e) => eprintln!("웹훅 실패: {e}"),
                        }
                    }
                    last = Some(snap);
                }
            }
            Err(e) => eprintln!("읽기 실패 (다음 회차에 다시 읽어요): {e}"),
        }
        if rounds.is_some_and(|r| n >= r) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(interval));
    }
    Ok(if attention { ExitCode::from(3) } else { ExitCode::SUCCESS })
}

fn cmd_score(args: &[String]) -> Result<ExitCode, String> {
    let mut target = None;
    let mut rpc_url = std::env::var("KOVA_RPC_URL").ok().filter(|s| !s.is_empty());
    let mut vaults = vec![0u8];
    let mut given_guard: Option<Address> = None;
    let mut as_json = false;
    let mut do_trace = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--rpc" => rpc_url = Some(it.next().ok_or("--rpc 값 필요")?.clone()),
            "--vaults" => {
                let v = it.next().ok_or("--vaults 값 필요")?;
                vaults = v
                    .split(',')
                    .map(|x| x.trim().parse::<u8>().map_err(|_| format!("vault 인덱스 오류: {x}")))
                    .collect::<Result<_, _>>()?;
            }
            "--guard-program" => {
                let v = it.next().ok_or("--guard-program 값 필요")?;
                given_guard = Some(Address::from_str(v).map_err(|e| format!("가드 프로그램 ID 오류: {e}"))?);
            }
            "--json" => as_json = true,
            "--trace" => do_trace = true,
            s if s.starts_with("--") => return Err(format!("알 수 없는 옵션: {s}")),
            s => target = Some(Address::from_str(s).map_err(|e| format!("주소 오류 {s}: {e}"))?),
        }
    }
    let target = target.ok_or("멀티시그 주소가 필요해요. `kova` 만 입력하면 사용법이 나와요")?;
    let rpc = rpc::Rpc::new(rpc_url.as_deref().unwrap_or(DEFAULT_RPC));
    if !as_json {
        eprintln!("{} 에서 {} 읽는 중…", rpc.display_host(), target);
    }
    // 12-13: without --guard-program, look for the known guards (production first) among the members.
    let pick = match given_guard {
        Some(g) => GuardPick { program: g, auto: false, found: true },
        None => pick_guard(&rpc, &target),
    };
    let c = collect::collect(&rpc, &target, &Options { vault_indexes: vaults, guard_program: pick.program })?;
    // score v2 (12-13): rules read from a failed or unread coverage item are not counted
    // as safe; they lower the floor. Hot wallet proof does not apply to a multisig input.
    let mut snap = c.snapshot.clone();
    for x in &c.coverage {
        match x.status {
            Status::Failed | Status::Unchecked => snap.unverified.extend(rules_for_input(x.item)),
            Status::NotApplicable => snap.not_applicable.extend(rules_for_input(x.item)),
            Status::Checked => {}
        }
    }
    let report = score(&snap);
    let install = install_check(&c.multisig, &c.guard_signer.to_bytes(), &report, c.guard_seen, c.spending_limit_lookup);

    let trace_targets: Vec<trace::TraceTarget> = c
        .programs
        .iter()
        .filter_map(|p| {
            p.program.map(|prog| trace::TraceTarget {
                program: prog,
                reason: format!("upgrade authority = {}", p.authority),
            })
        })
        .collect();
    let trace_out = if do_trace { Some(trace::run(&trace_targets)) } else { None };

    if as_json {
        print_json(&c, &report, &install, trace_out.as_ref(), &rpc.display_host(), &pick);
    } else {
        print_text(&c, &report, &install, trace_out.as_ref(), &pick);
    }
    // 12-04: 0 only when the guard can be installed here now or is installed. A failed
    // required lookup (spending limit, guard config) ends with 2, never with 0.
    Ok(if install.state.ok() { ExitCode::SUCCESS } else { ExitCode::from(2) })
}

fn is_member(c: &Collected, k: &Address) -> bool {
    c.members.iter().any(|m| m.key == *k)
}

fn install_line(i: &InstallCheck) -> &'static str {
    match i.state {
        InstallState::Ready => "가능: 이 멀티시그에 바로 설치할 수 있어요",
        InstallState::Installed => "설치돼 있음",
        InstallState::Blocked => "불가: 아래 이유부터 해결해야 해요",
        InstallState::Unknown => "판단 불가: 필수 조회가 실패했어요",
    }
}

/// Known KOVA guard programs, tried in this order when `kova score` or `kova watch` gets no --guard-program.
/// AQvb: production floors (layout 3). 74kJ: development mode with short waits.
const KNOWN_GUARDS: [(&str, &str); 2] = [
    ("AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ", "운영 설정"),
    (collect::KOVA_GUARD_DEFAULT, "개발 모드, 대기 단축"),
];

struct GuardPick {
    program: Address,
    /// true when the program was found by trying the known guards
    auto: bool,
    /// false when no known guard signer is a member (auto only)
    found: bool,
}

impl GuardPick {
    fn kind(&self) -> &'static str {
        match KNOWN_GUARDS.iter().position(|(k, _)| collect::addr(k) == self.program) {
            Some(0) => "production",
            Some(_) => "development",
            None => "custom",
        }
    }
    fn label(&self) -> &'static str {
        KNOWN_GUARDS.iter().find(|(k, _)| collect::addr(k) == self.program).map(|(_, l)| *l).unwrap_or("직접 지정한 프로그램")
    }
}

/// One extra read of the multisig account: the first known guard whose signer PDA is a member wins.
/// If none is a member (or the read fails), the production guard is used; the result is the same
/// "no guard" either way, and collect() reports any read error itself.
fn pick_guard(rpc: &rpc::Rpc, target: &Address) -> GuardPick {
    let first = collect::addr(KNOWN_GUARDS[0].0);
    let ms = match rpc.account(target) {
        Ok(Some(a)) => kova_rules::squads::Multisig::parse(&a.data).ok(),
        _ => None,
    };
    if let Some(ms) = ms {
        for (k, _) in KNOWN_GUARDS {
            let program = collect::addr(k);
            let (signer, _) = Address::find_program_address(&[b"signer", target.as_ref()], &program);
            if ms.members.iter().any(|m| m.key == signer.to_bytes()) {
                return GuardPick { program, auto: true, found: true };
            }
        }
    }
    GuardPick { program: first, auto: true, found: false }
}

fn guard_program_line(p: &GuardPick) -> String {
    if p.auto && !p.found {
        format!(
            "알려진 가드 둘({} 운영 설정, {} 개발 모드)을 확인했고 이 멀티시그 멤버에 없어요",
            short(&collect::addr(KNOWN_GUARDS[0].0)),
            short(&collect::addr(KNOWN_GUARDS[1].0))
        )
    } else {
        format!("{} ({}{})", short(&p.program), p.label(), if p.auto { ", 자동 확인" } else { ", 직접 지정" })
    }
}

fn guard_line(c: &Collected) -> String {
    // 12-13: an older guard layout is shown the way the web shows it
    if c.guard_seen == GuardSeen::Unknown {
        if let Some(l) = c.guard_layout.filter(|l| *l != "레이아웃 3") {
            return format!("이전 버전 가드예요({l}). 보호 범위를 확인할 수 없어요");
        }
    }
    guard_seen_line(c.guard_seen).to_string()
}

fn guard_seen_line(g: GuardSeen) -> &'static str {
    match g {
        GuardSeen::Installed => "설치됨",
        GuardSeen::NotMember => "없음",
        GuardSeen::ConfigMissing => "가드 설정 없음 (가드 서명자는 멤버)",
        GuardSeen::Unknown => "확인 못 함 (가드 설정 조회 실패)",
    }
}

fn print_text(c: &Collected, r: &Report, i: &InstallCheck, t: Option<&trace::TraceOutcome>, p: &GuardPick) {
    let ms = &c.multisig;
    let unchecked = c.coverage.iter().filter(|x| matches!(x.status, Status::Failed | Status::Unchecked)).count();
    println!();
    println!("멀티시그  {}", c.multisig_key);
    println!(
        "구성      {}-of-{} (투표 멤버 {}명), time_lock {}초, {}",
        ms.threshold,
        ms.members.len(),
        ms.voters(),
        ms.time_lock,
        if ms.is_autonomous() { "autonomous".to_string() } else { format!("config_authority {}", short(&Address::new_from_array(ms.config_authority))) }
    );
    println!("안건 번호  {}", ms.transaction_index);
    println!("가드      {}", guard_line(c));
    println!("  가드 프로그램  {}", guard_program_line(p));
    if let Some(g) = &c.guard_keys {
        let tag = |k: &Address| if is_member(c, k) { "  (이 멀티시그 멤버)" } else { "  (멤버 아님)" };
        println!("  정책 권한자  {}{}", g.policy_authority, tag(&g.policy_authority));
        println!("  증명자       {}{}", g.attester, tag(&g.attester));
        if is_member(c, &g.attester) {
            println!("  독립 증명자 아님: 같은 쪽이 승인과 증명을 함께 쥐어요.");
        } else {
            println!("  독립 증명자: 증명자가 이 멀티시그 멤버가 아니에요.");
        }
        println!("  설치한 쪽이 정한 키예요. 내가 정한 키와 다르면 다른 사람이 먼저 설치한 것이니 이 멀티시그를 쓰지 마세요.");
    }
    println!();
    println!("멤버");
    for m in &c.members {
        println!(
            "  {}  {:<10} {}{}",
            m.key,
            m.perms,
            if m.single_key { "단일 키" } else { "PDA(다른 프로그램)" },
            if m.is_guard { "  ← KOVA 가드" } else { "" }
        );
    }
    println!("vault");
    for v in &c.vaults {
        match v.sol_status {
            SolStatus::Checked => println!("  #{}  {}  {:.4} SOL", v.index, v.key, v.sol),
            SolStatus::NoAccount => println!("  #{}  {}  0 SOL (계정 없음)", v.index, v.key),
            SolStatus::Failed => println!("  #{}  {}  잔액 확인 못 함", v.index, v.key),
        }
    }
    if !c.stake_by_single_key.is_empty() || c.stake_by_vault > 0 {
        println!("stake 계정 (withdrawer 기준)");
        for (k, n) in &c.stake_by_single_key {
            println!("  단일 키 {}  {}개", short(k), n);
        }
        if c.stake_by_vault > 0 {
            println!("  vault  {}개", c.stake_by_vault);
        }
    }
    if !c.programs.is_empty() {
        println!("업그레이드 권한을 가진 프로그램");
        for p in &c.programs {
            println!(
                "  {}  권한자 {} ({})",
                p.program.map(|x| x.to_string()).unwrap_or_else(|| format!("programdata {}", p.programdata)),
                short(&p.authority),
                if p.authority_is_single_key { "단일 키" } else { "vault" }
            );
        }
    }

    println!();
    println!(
        // 12-13: number only. A~F letters stay in JSON (grade, grade_word) for compatibility
        "점수 {}/100{}",
        r.score,
        if unchecked > 0 { format!(" (확인 못 한 항목 {unchecked}개 → 실제 점수는 이보다 낮을 수 있음)") } else { String::new() },
    );
    println!("  계산: 기본 100점에서 규칙마다 한 번 감점 (치명 40, 높음 20, 중간 10). 치명이 하나라도 있으면 최대 {CRITICAL_CAP}점");
    if r.capped {
        println!("  치명 항목이 있어 점수를 {CRITICAL_CAP}점으로 낮췄어요.");
    }
    if r.partial {
        println!("  확인 못 한 규칙이 모두 걸리면 {}점이에요.", r.floor);
    }
    if let Some(g) = &r.guard_line {
        println!("  {g}.");
    }
    if c.guard_seen == GuardSeen::Unknown {
        println!("  가드를 확인하지 못해 S-NOGUARD 감점을 그대로 두었어요. 가드가 설치돼 있으면 실제 점수는 더 높아요.");
    }
    println!("가드 설치 {}", install_line(i));
    for x in &i.reasons {
        println!("  - {}", x.text());
    }
    if c.guard_seen == GuardSeen::Installed && ms.time_lock > 0 {
        println!("  주의: 가드가 설치됐는데 time_lock 이 {}초예요. 가드 탈출(exit)은 승인과 실행을 한 명령에서 해서 실패해요.", ms.time_lock);
    }
    if r.findings.is_empty() {
        println!("  확인한 범위에서 발견된 항목 없음");
    }
    for f in &r.findings {
        println!();
        println!("[{}] {}  {}", sev(f.rule.severity), f.rule.id, f.rule.technique);
        println!("  근거   {}", f.detail);
        println!("  위험   {}", f.rule.why);
        println!("  사건   {}", f.rule.incidents);
        println!("  막는 법 {}", f.rule.closed_by);
    }

    println!();
    println!("규칙별 근거");
    for x in &r.checks {
        let tag = match x.state {
            CheckState::Deducted => format!("-{}점", x.deduction),
            CheckState::Passed => "통과".into(),
            CheckState::Mitigated => "가드가 막음".into(),
            CheckState::Unverified => "확인 못 함".into(),
            CheckState::NotApplicable => "해당 없음".into(),
        };
        let value = match x.state {
            CheckState::Unverified => format!("{} 조회 안 됨, 이 규칙은 점수에 넣지 않았어요", x.rule.input),
            CheckState::NotApplicable => format!("{} 해당 없음", x.rule.input),
            _ => x.value.clone(),
        };
        println!("  [{tag}] {:<16} {value}", x.rule.id);
    }

    println!();
    println!("확인 범위");
    for x in &c.coverage {
        println!("  [{}] {:<14} {}", status(x.status), x.item, x.note);
    }

    if let Some(t) = t {
        println!();
        println!("AI 코드 추적 (참고용, 점수에 반영 안 됨)");
        match t {
            trace::TraceOutcome::Skipped(why) => println!("  건너뜀: {why}"),
            trace::TraceOutcome::Done(fs) => {
                for f in fs {
                    println!("  {}  {}  (근거 {})", short(&f.program), f.claim, f.evidence);
                }
            }
        }
    }
    println!();
    println!("범위: 권한과 설정 위험만 봐요. 프로그램 코드 버그, 오프체인 키 관리는 진단하지 않아요.");
}

fn print_json(c: &Collected, r: &Report, i: &InstallCheck, t: Option<&trace::TraceOutcome>, host: &str, p: &GuardPick) {
    let ms = &c.multisig;
    let member_flag = |pick: fn(&collect::GuardKeys) -> Address| c.guard_keys.as_ref().map(|g| is_member(c, &pick(g)));
    let v = json!({
        "rpc_host": host,
        "multisig": c.multisig_key.to_string(),
        "threshold": ms.threshold,
        "members": c.members.iter().map(|m| json!({
            "key": m.key.to_string(), "permissions": m.perms, "single_key": m.single_key, "is_guard": m.is_guard
        })).collect::<Vec<_>>(),
        "time_lock": ms.time_lock,
        "autonomous": ms.is_autonomous(),
        "guard_installed": c.guard_installed,
        "guard_policy_authority": c.guard_keys.as_ref().map(|g| g.policy_authority.to_string()),
        "guard_attester": c.guard_keys.as_ref().map(|g| g.attester.to_string()),
        "vaults": c.vaults.iter().map(|x| json!({
            "index": x.index, "key": x.key.to_string(), "sol": x.sol, "sol_status": x.sol_status.as_str()
        })).collect::<Vec<_>>(),
        "programs": c.programs.iter().map(|p| json!({
            "program": p.program.map(|x| x.to_string()), "programdata": p.programdata.to_string(),
            "authority": p.authority.to_string(), "authority_is_single_key": p.authority_is_single_key
        })).collect::<Vec<_>>(),
        "score": r.score,
        "installable": i.state.ok(),
        "findings": r.findings.iter().map(|f| json!({
            "rule": f.rule.id, "severity": sev(f.rule.severity), "technique": f.rule.technique,
            "detail": f.detail, "incidents": f.rule.incidents, "closed_by": f.rule.closed_by
        })).collect::<Vec<_>>(),
        "coverage": c.coverage.iter().map(|x| json!({"item": x.item, "status": status(x.status), "note": x.note})).collect::<Vec<_>>(),
        "trace": t.map(|t| match t {
            trace::TraceOutcome::Skipped(w) => json!({"skipped": w}),
            trace::TraceOutcome::Done(fs) => json!(fs.iter().map(|f| json!({
                "program": f.program.to_string(), "claim": f.claim, "evidence": f.evidence
            })).collect::<Vec<_>>()),
        }),
        // added 12-04; every key above keeps its name and type
        "transaction_index": ms.transaction_index,
        "guard_status": c.guard_seen.as_str(),
        // added 12-13: "레이아웃 3", "빌드 D", "다른 빌드", or null when no guard config was read
        "guard_layout": c.guard_layout,
        // added 12-13: which guard program was read, and how it was chosen
        "guard_program": p.program.to_string(),
        "guard_program_kind": p.kind(),
        "guard_program_source": if p.auto { "auto" } else { "given" },
        "guard_program_found": p.found,
        "guard_policy_authority_is_member": member_flag(|g| g.policy_authority),
        "guard_attester_is_member": member_flag(|g| g.attester),
        "guard_attester_independent": member_flag(|g| g.attester).map(|m| !m),
        "vaults_checked": c.vaults.iter().map(|x| x.index).collect::<Vec<_>>(),
        "critical_found": !r.installable,
        "install_check": i.state.as_str(),
        "install_reasons": i.reasons.iter().map(|x| json!({"code": x.code(), "text": x.text()})).collect::<Vec<_>>(),
        // added 12-13 (score v2)
        "grade": r.grade.letter(),
        "grade_word": r.grade.word(),
        "score_capped": r.capped,
        "partial": r.partial,
        "score_floor": r.floor,
        "guard_protection_line": r.guard_line,
        "checks": r.checks.iter().map(|x| json!({
            "rule": x.rule.id, "severity": sev(x.rule.severity), "state": x.state.as_str(),
            "value": x.value, "deduction": x.deduction, "input": x.rule.input, "why": x.rule.why
        })).collect::<Vec<_>>(),
    });
    println!("{}", serde_json::to_string_pretty(&v).unwrap());
}

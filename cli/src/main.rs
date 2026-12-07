//! kova CLI
//!   kova score <MULTISIG> [--rpc URL] [--vaults 0,1] [--guard-program ID] [--json] [--trace]
//!   kova rules
//!   kova web [--port N] [--rpc URL]
//!   kova watch <MULTISIG> [--rpc URL] [--guard-program ID] [--json]

mod collect;
mod rpc;
mod trace;
mod watch;
mod web;

use collect::{Collected, Options, SolStatus, Status};
use kova_rules::install::{install_check, GuardSeen, InstallCheck, InstallState};
use kova_rules::scorer::{score, Report, Severity, RULES};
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
                                       가드에 걸려 기다리는 것(대기 중 정책, 탈출 요청, Hold와 실행 전 안건)을 읽기만 해서 보여 줘요

score 옵션
  --rpc <URL>            RPC 주소 (기본: 환경변수 KOVA_RPC_URL, 없으면 mainnet 공개 RPC)
  --vaults <0,1,..>      확인할 vault 인덱스 (기본 0)
  --guard-program <ID>   KOVA 가드 프로그램 ID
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
        println!("{:<14} {:<4} {:>4}  └ 사건: {}", "", "", "", r.incidents);
    }
}

fn cmd_watch(args: &[String]) -> Result<ExitCode, String> {
    let mut target = None;
    let mut rpc_url = std::env::var("KOVA_RPC_URL").ok().filter(|s| !s.is_empty());
    let mut guard_program = collect::addr(collect::KOVA_GUARD_DEFAULT);
    let mut as_json = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--rpc" => rpc_url = Some(it.next().ok_or("--rpc 값 필요")?.clone()),
            "--guard-program" => {
                let v = it.next().ok_or("--guard-program 값 필요")?;
                guard_program = Address::from_str(v).map_err(|e| format!("가드 프로그램 ID 오류: {e}"))?;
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
    let w = watch::collect(&rpc, &target, &guard_program)?;
    if as_json {
        println!("{}", serde_json::to_string_pretty(&watch::to_json(&w, &rpc.display_host())).unwrap());
    } else {
        watch::print_text(&w);
    }
    Ok(if watch::needs_attention(&w) { ExitCode::from(3) } else { ExitCode::SUCCESS })
}

fn cmd_score(args: &[String]) -> Result<ExitCode, String> {
    let mut target = None;
    let mut rpc_url = std::env::var("KOVA_RPC_URL").ok().filter(|s| !s.is_empty());
    let mut vaults = vec![0u8];
    let mut guard_program = collect::addr(collect::KOVA_GUARD_DEFAULT);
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
                guard_program = Address::from_str(v).map_err(|e| format!("가드 프로그램 ID 오류: {e}"))?;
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
    let c = collect::collect(&rpc, &target, &Options { vault_indexes: vaults, guard_program })?;
    let report = score(&c.snapshot);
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
        print_json(&c, &report, &install, trace_out.as_ref(), &rpc.display_host());
    } else {
        print_text(&c, &report, &install, trace_out.as_ref());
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

fn guard_line(g: GuardSeen) -> &'static str {
    match g {
        GuardSeen::Installed => "설치됨",
        GuardSeen::NotMember => "없음",
        GuardSeen::ConfigMissing => "가드 설정 없음 (가드 서명자는 멤버)",
        GuardSeen::Unknown => "확인 못 함 (가드 설정 조회 실패)",
    }
}

fn print_text(c: &Collected, r: &Report, i: &InstallCheck, t: Option<&trace::TraceOutcome>) {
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
    println!("가드      {}", guard_line(c.guard_seen));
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
        "점수 {}/100{}",
        r.score,
        if unchecked > 0 { format!(" (확인 못 한 항목 {unchecked}개 → 실제 점수는 이보다 낮을 수 있음)") } else { String::new() },
    );
    if c.guard_seen == GuardSeen::Unknown {
        println!("  가드를 확인하지 못해 S-NOGUARD 감점을 그대로 두었어요. 가드가 설치돼 있으면 실제 점수는 더 높아요.");
    }
    println!("가드 설치 {}", install_line(i));
    for x in &i.reasons {
        println!("  - {}", x.text());
    }
    if r.findings.is_empty() {
        println!("  확인한 범위에서 발견된 항목 없음");
    }
    for f in &r.findings {
        println!();
        println!("[{}] {}  {}", sev(f.rule.severity), f.rule.id, f.rule.technique);
        println!("  근거   {}", f.detail);
        println!("  사건   {}", f.rule.incidents);
        println!("  막는 법 {}", f.rule.closed_by);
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

fn print_json(c: &Collected, r: &Report, i: &InstallCheck, t: Option<&trace::TraceOutcome>, host: &str) {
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
        "guard_policy_authority_is_member": member_flag(|g| g.policy_authority),
        "guard_attester_is_member": member_flag(|g| g.attester),
        "guard_attester_independent": member_flag(|g| g.attester).map(|m| !m),
        "vaults_checked": c.vaults.iter().map(|x| x.index).collect::<Vec<_>>(),
        "critical_found": !r.installable,
        "install_check": i.state.as_str(),
        "install_reasons": i.reasons.iter().map(|x| json!({"code": x.code(), "text": x.text()})).collect::<Vec<_>>(),
    });
    println!("{}", serde_json::to_string_pretty(&v).unwrap());
}

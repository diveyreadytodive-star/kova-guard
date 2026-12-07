//! CLI checks (verification V3a, 2026-12-03): every command with normal input, bad input,
//! RPC failures and boundary values. A local mock JSON-RPC server stands in for the chain,
//! so nothing here touches a real network.

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use kova_rules::borsh::Writer;
use kova_rules::squads::{DISC_MULTISIG, PERM_EXECUTE, PERM_INITIATE, PERM_VOTE};
use serde_json::{json, Value};
use std::process::{Command, Output};
use std::sync::Arc;
use std::time::Duration;

const SQUADS: &str = "SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf";
const SYSTEM: &str = "11111111111111111111111111111111";
const TOKEN: &str = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
// any valid addresses for the mock chain
const MS: &str = "7mwFp219cFKMosmqGBPN6gU727nsVum1LTzDWZQwTWLC";
const M1: &str = "9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM";
const M2: &str = "4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T";

// ---------------------------------------------------------------- mock RPC

enum Reply {
    Json(Value),
    Status(u16),
    Hang,
}

type Handler = dyn Fn(&str, &Value) -> Reply + Send + Sync;

/// Start a mock JSON-RPC server on 127.0.0.1 (random port); returns its URL.
fn mock(handler: Arc<Handler>) -> String {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let method = v["method"].as_str().unwrap_or("").to_string();
            match handler(&method, &v["params"]) {
                Reply::Json(result) => {
                    let out = json!({"jsonrpc": "2.0", "id": 1, "result": result}).to_string();
                    let _ = req.respond(tiny_http::Response::from_string(out));
                }
                Reply::Status(code) => {
                    let _ = req.respond(tiny_http::Response::from_string("{}").with_status_code(code));
                }
                Reply::Hang => {
                    std::thread::sleep(Duration::from_secs(20));
                }
            }
        }
    });
    format!("http://127.0.0.1:{port}")
}

fn account(owner: &str, data: &[u8], lamports: u64) -> Value {
    json!({"value": {"owner": owner, "lamports": lamports, "data": [B64.encode(data), "base64"], "executable": false, "rentEpoch": 0}})
}

fn key(s: &str) -> [u8; 32] {
    let v: Vec<u8> = bs58_decode(s);
    v.try_into().unwrap()
}

// minimal base58 decoder for test constants
fn bs58_decode(s: &str) -> Vec<u8> {
    const ALPHA: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let mut out: Vec<u8> = vec![];
    for c in s.bytes() {
        let mut carry = ALPHA.iter().position(|&a| a == c).unwrap() as u32;
        for b in out.iter_mut().rev() {
            carry += (*b as u32) * 58;
            *b = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            out.insert(0, (carry & 0xff) as u8);
            carry >>= 8;
        }
    }
    let zeros = s.bytes().take_while(|&c| c == b'1').count();
    let mut v = vec![0u8; zeros];
    v.extend(out);
    v
}

struct Ms {
    config_authority: [u8; 32],
    threshold: u16,
    time_lock: u32,
    members: Vec<([u8; 32], u8)>,
}

fn multisig_bytes(m: &Ms) -> Vec<u8> {
    multisig_bytes_at(m, 5)
}

/// same, with a chosen transaction_index (proposals made so far)
fn multisig_bytes_at(m: &Ms, transaction_index: u64) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&DISC_MULTISIG).bytes(&key(M1)).bytes(&m.config_authority).u16(m.threshold).u32(m.time_lock).u64(transaction_index).u64(0).u8(0).u8(255);
    w.u32(m.members.len() as u32);
    for (k, mask) in &m.members {
        w.bytes(k).u8(*mask);
    }
    w.0
}

fn all() -> u8 {
    PERM_INITIATE | PERM_VOTE | PERM_EXECUTE
}

/// A chain with one multisig account and nothing else (no spending limits, stake, tokens, programs).
fn chain_with(ms: Vec<u8>, extra: impl Fn(&str, &Value) -> Option<Reply> + Send + Sync + 'static) -> String {
    mock(Arc::new(move |method, params| {
        if let Some(r) = extra(method, params) {
            return r;
        }
        match method {
            "getAccountInfo" if params[0] == MS => Reply::Json(account(SQUADS, &ms, 5_000_000)),
            "getAccountInfo" => Reply::Json(json!({"value": null})),
            "getProgramAccounts" => Reply::Json(json!([])),
            _ => Reply::Status(400),
        }
    }))
}

// ---------------------------------------------------------------- running the binary

fn kova(args: &[&str], rpc: Option<&str>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_kova"));
    c.args(args).env_remove("KOVA_RPC_URL").env("KOVA_RPC_TIMEOUT_SECS", "2");
    if let Some(u) = rpc {
        c.env("KOVA_RPC_URL", u);
    }
    c.output().unwrap()
}

fn code(o: &Output) -> i32 {
    o.status.code().unwrap_or(-1)
}
fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}
fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}
fn json_out(o: &Output) -> Value {
    serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("not JSON ({e}): {}", stdout(o)))
}
fn rules_of(v: &Value) -> Vec<String> {
    v["findings"].as_array().unwrap().iter().map(|f| f["rule"].as_str().unwrap().to_string()).collect()
}
fn reason_codes(v: &Value) -> Vec<String> {
    v["install_reasons"].as_array().unwrap().iter().map(|r| r["code"].as_str().unwrap().to_string()).collect()
}
fn coverage_status(v: &Value, item: &str) -> String {
    v["coverage"].as_array().unwrap().iter().find(|c| c["item"] == item).map(|c| c["status"].as_str().unwrap().to_string()).unwrap_or_default()
}

// ---------------------------------------------------------------- usage and rules

#[test]
fn no_args_prints_usage() {
    let o = kova(&[], None);
    assert_eq!(code(&o), 0);
    assert!(stdout(&o).contains("kova score"));
}

#[test]
fn unknown_command_prints_usage() {
    let o = kova(&["frobnicate"], None);
    assert_eq!(code(&o), 0);
    assert!(stdout(&o).contains("사용법"));
}

#[test]
fn rules_lists_all_13() {
    let o = kova(&["rules"], None);
    assert_eq!(code(&o), 0);
    let out = stdout(&o);
    for id in kova_rules::scorer::RULES.iter().map(|r| r.id) {
        assert!(out.contains(id), "missing {id}");
    }
    assert_eq!(kova_rules::scorer::RULES.len(), 13);
}

// ---------------------------------------------------------------- score: argument errors (no network)

#[test]
fn score_without_address() {
    let o = kova(&["score"], None);
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("멀티시그 주소가 필요"));
}

#[test]
fn score_bad_addresses() {
    for bad in ["not-an-address", "0OIl", "", "1111", &format!("{MS}x"), "7mwFp219cFKMosmqGBPN6gU727nsVum1LTzDWZQwTW"] {
        let o = kova(&["score", bad], Some("http://127.0.0.1:9"));
        assert_eq!(code(&o), 1, "input {bad:?}: {}", stderr(&o));
        assert!(stderr(&o).contains("주소 오류") || stderr(&o).contains("필요"), "input {bad:?}: {}", stderr(&o));
    }
}

#[test]
fn score_option_errors() {
    for (args, msg) in [
        (vec!["score", MS, "--rpc"], "--rpc 값 필요"),
        (vec!["score", MS, "--vaults"], "--vaults 값 필요"),
        (vec!["score", MS, "--vaults", "256"], "vault 인덱스 오류"),
        (vec!["score", MS, "--vaults", "-1"], "vault 인덱스 오류"),
        (vec!["score", MS, "--vaults", "0,,1"], "vault 인덱스 오류"),
        (vec!["score", MS, "--vaults", "a"], "vault 인덱스 오류"),
        (vec!["score", MS, "--guard-program"], "--guard-program 값 필요"),
        (vec!["score", MS, "--guard-program", "xyz"], "가드 프로그램 ID 오류"),
        (vec!["score", MS, "--nope"], "알 수 없는 옵션"),
    ] {
        let o = kova(&args, Some("http://127.0.0.1:9"));
        assert_eq!(code(&o), 1, "{args:?}");
        assert!(stderr(&o).contains(msg), "{args:?}: {}", stderr(&o));
    }
}

// ---------------------------------------------------------------- score: what the chain says

#[test]
fn account_missing() {
    let url = mock(Arc::new(|_, _| Reply::Json(json!({"value": null}))));
    let o = kova(&["score", MS], Some(&url));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("계정이 없어요"), "{}", stderr(&o));
}

#[test]
fn wallet_or_vault_address_gets_a_hint() {
    let url = mock(Arc::new(|_, _| Reply::Json(account(SYSTEM, &[], 1_000_000))));
    let o = kova(&["score", MS], Some(&url));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("Squads v4 멀티시그 계정이 아니에요"));
    assert!(stderr(&o).contains("멀티시그 주소(설정 계정)"));
}

#[test]
fn other_program_account_rejected() {
    let url = mock(Arc::new(|_, _| Reply::Json(account(TOKEN, &[0u8; 165], 2_039_280))));
    let o = kova(&["score", MS], Some(&url));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("Squads v4 멀티시그 계정이 아니에요"));
}

#[test]
fn squads_account_that_is_not_a_multisig() {
    // empty data, wrong discriminator (e.g. a Proposal), and a multisig cut short
    let full = multisig_bytes(&Ms { config_authority: [0; 32], threshold: 1, time_lock: 0, members: vec![(key(M1), all())] });
    let cases: Vec<Vec<u8>> = vec![vec![], vec![0x1a, 0x5e, 0xbd, 0xbb, 0x74, 0x88, 0x35, 0x21, 0, 0], full[..full.len() - 1].to_vec()];
    for data in cases {
        let d = data.clone();
        let url = mock(Arc::new(move |_, _| Reply::Json(account(SQUADS, &d, 1))));
        let o = kova(&["score", MS], Some(&url));
        assert_eq!(code(&o), 1, "len {}", data.len());
        assert!(stderr(&o).contains("멀티시그 해석 실패"), "{}", stderr(&o));
    }
}

// ---------------------------------------------------------------- score: RPC failures

#[test]
fn rpc_error_object() {
    // JSON-RPC error object instead of a result
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    std::thread::spawn(move || {
        for req in server.incoming_requests() {
            let body = json!({"jsonrpc": "2.0", "id": 1, "error": {"code": -32602, "message": "Invalid param: WrongSize"}}).to_string();
            let _ = req.respond(tiny_http::Response::from_string(body));
        }
    });
    let o = kova(&["score", MS], Some(&format!("http://127.0.0.1:{port}")));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("RPC 오류: Invalid param"), "{}", stderr(&o));
}

#[test]
fn rpc_http_500_and_garbage() {
    let url = mock(Arc::new(|_, _| Reply::Status(500)));
    let o = kova(&["score", MS], Some(&url));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("HTTP 500"), "{}", stderr(&o));

    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    std::thread::spawn(move || {
        for req in server.incoming_requests() {
            let _ = req.respond(tiny_http::Response::from_string("<html>not json</html>"));
        }
    });
    let o = kova(&["score", MS], Some(&format!("http://127.0.0.1:{port}")));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("응답 해석 실패"), "{}", stderr(&o));
}

#[test]
fn rpc_rate_limited_gives_up_with_advice() {
    let url = mock(Arc::new(|_, _| Reply::Status(429)));
    let o = kova(&["score", MS], Some(&url));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("429"), "{}", stderr(&o));
    assert!(stderr(&o).contains("전용 RPC"));
}

#[test]
fn rpc_unreachable() {
    // port 9 (discard) is closed on a normal machine
    let o = kova(&["score", MS], Some("http://127.0.0.1:9"));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("연결 실패"), "{}", stderr(&o));
}

#[test]
fn rpc_timeout() {
    let url = mock(Arc::new(|_, _| Reply::Hang));
    let t = std::time::Instant::now();
    let o = kova(&["score", MS], Some(&url));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("연결 실패"), "{}", stderr(&o));
    assert!(t.elapsed() < Duration::from_secs(15), "took {:?}", t.elapsed());
}

#[test]
fn partial_failure_is_never_shown_as_clean() {
    // the multisig reads fine, but every getProgramAccounts fails: those items must say "실패"
    let ms = multisig_bytes(&Ms { config_authority: [0; 32], threshold: 2, time_lock: 3600, members: vec![(key(M1), all()), (key(M2), all())] });
    let url = chain_with(ms, |m, _| if m == "getProgramAccounts" { Some(Reply::Status(503)) } else { None });
    let o = kova(&["score", MS, "--json"], Some(&url));
    // 12-04: was 0 ("installable") before; a failed spending limit lookup never ends with 0.
    // This multisig is also not structure B and has proposals, so it is blocked outright.
    assert_eq!(code(&o), 2, "{}", stderr(&o));
    let v = json_out(&o);
    for item in ["spending limit", "stake 권한", "토큰 위임", "업그레이드 권한"] {
        assert_eq!(coverage_status(&v, item), "실패", "{item}");
    }
    assert_eq!(v["installable"], false);
    assert_eq!(v["critical_found"], false);
    assert_eq!(v["install_check"], "blocked");
    assert_eq!(reason_codes(&v), ["not_structure_b", "not_fresh", "spending_limit_unknown"]);
    let text = kova(&["score", MS], Some(&url));
    assert!(stdout(&text).contains("실제 점수는 이보다 낮을 수 있음"));
}

// ---------------------------------------------------------------- score: values and boundaries

#[test]
fn values_match_the_account() {
    let ms = multisig_bytes(&Ms {
        config_authority: [0; 32],
        threshold: 2,
        time_lock: 0,
        members: vec![(key(M1), all()), (key(M2), PERM_VOTE), ([7u8; 32], PERM_INITIATE | PERM_VOTE)],
    });
    let url = chain_with(ms, |_, _| None);
    let o = kova(&["score", MS, "--json", "--vaults", "0,1,255"], Some(&url));
    // 12-04: was 0. No critical, but the guard is not a member and 5 proposals exist,
    // so the guard cannot be installed on this account.
    assert_eq!(code(&o), 2, "{}", stderr(&o));
    let v = json_out(&o);
    assert_eq!(v["threshold"], 2);
    assert_eq!(v["time_lock"], 0);
    assert_eq!(v["autonomous"], true);
    assert_eq!(v["guard_installed"], false);
    let members = v["members"].as_array().unwrap();
    assert_eq!(members.len(), 3);
    assert_eq!(members[0]["key"], M1);
    assert_eq!(members[0]["permissions"], "제안·투표·실행");
    assert_eq!(members[1]["permissions"], "투표");
    assert_eq!(members[2]["permissions"], "제안·투표");
    assert_eq!(v["vaults"].as_array().unwrap().len(), 3);
    assert_eq!(v["vaults"][2]["index"], 255);
    // time_lock 0 and no guard; 2 of 3 voters is not "half or less"
    let r = rules_of(&v);
    assert!(r.contains(&"S-TL0".to_string()) && r.contains(&"S-NOGUARD".to_string()), "{r:?}");
    assert!(!r.contains(&"S-LOW-TH".to_string()), "{r:?}");
    assert_eq!(v["score"], 60);
    assert_eq!(v["rpc_host"].as_str().unwrap(), url.trim_start_matches("http://"));
    assert_eq!(v["transaction_index"], 5);
    assert_eq!(v["critical_found"], false);
    assert_eq!(v["install_check"], "blocked");
    assert_eq!(v["vaults_checked"], json!([0, 1, 255]));
    assert_eq!(v["guard_status"], "not_member");
}

#[test]
fn threshold_boundaries() {
    // (threshold, voters) -> S-LOW-TH expected? ("half or less of the voters", or 1-of-1)
    for (th, n, low) in [(1u16, 1usize, true), (1, 2, true), (2, 4, true), (3, 5, false), (2, 5, true), (5, 5, false)] {
        let members: Vec<([u8; 32], u8)> = (0..n).map(|i| ([i as u8 + 1; 32], PERM_INITIATE | PERM_VOTE)).collect();
        let ms = multisig_bytes(&Ms { config_authority: [0; 32], threshold: th, time_lock: 60, members });
        let url = chain_with(ms, |_, _| None);
        let o = kova(&["score", MS, "--json"], Some(&url));
        assert!(code(&o) == 0 || code(&o) == 2, "{th}-of-{n}: {}", stderr(&o));
        let v = json_out(&o);
        assert_eq!(rules_of(&v).contains(&"S-LOW-TH".to_string()), low, "{th}-of-{n}: {:?}", rules_of(&v));
    }
}

#[test]
fn degenerate_multisig_does_not_crash() {
    // zero members, threshold 0, maximal time_lock: parse and score must not panic
    let ms = multisig_bytes(&Ms { config_authority: [0; 32], threshold: 0, time_lock: u32::MAX, members: vec![] });
    let url = chain_with(ms, |_, _| None);
    let o = kova(&["score", MS, "--json"], Some(&url));
    assert!(code(&o) == 0 || code(&o) == 2, "exit {} {}", code(&o), stderr(&o));
    let v = json_out(&o);
    assert_eq!(v["members"].as_array().unwrap().len(), 0);
    assert_eq!(v["time_lock"].as_u64().unwrap(), u32::MAX as u64);
}

#[test]
fn controlled_multisig_is_critical() {
    let ms = multisig_bytes(&Ms { config_authority: key(M2), threshold: 2, time_lock: 3600, members: vec![(key(M1), all()), ([9u8; 32], all())] });
    let url = chain_with(ms, |_, _| None);
    let o = kova(&["score", MS, "--json"], Some(&url));
    assert_eq!(code(&o), 2, "{}", stderr(&o));
    let v = json_out(&o);
    assert_eq!(v["autonomous"], false);
    assert_eq!(v["installable"], false);
    assert!(rules_of(&v).contains(&"S-CTRL".to_string()));
}

#[test]
fn spending_limit_and_token_delegate_are_found() {
    let ms = multisig_bytes(&Ms { config_authority: [0; 32], threshold: 2, time_lock: 3600, members: vec![(key(M1), all()), ([9u8; 32], all())] });
    // SpendingLimit with no destination restriction
    let mut sl = Writer::default();
    sl.bytes(&[0u8; 8]).bytes(&key(MS)).bytes(&[1; 32]).u8(0).bytes(&[0; 32]).u64(1).u8(0).u64(1).i64(0).u8(255).u32(0).u32(0);
    let sl = sl.0;
    // token account slice @72..165: delegate COption = Some, close authority = None
    let mut tok = vec![0u8; 93];
    tok[0..4].copy_from_slice(&[1, 0, 0, 0]);
    let url = chain_with(ms, move |m, p| {
        if m != "getProgramAccounts" {
            return None;
        }
        let prog = p[0].as_str().unwrap_or("");
        if prog == SQUADS {
            return Some(Reply::Json(json!([{"pubkey": M2, "account": {"owner": SQUADS, "lamports": 1, "data": [B64.encode(&sl), "base64"]}}])));
        }
        if prog == TOKEN {
            return Some(Reply::Json(json!([{"pubkey": M2, "account": {"owner": TOKEN, "lamports": 1, "data": [B64.encode(&tok), "base64"]}}])));
        }
        None
    });
    let o = kova(&["score", MS, "--json"], Some(&url));
    assert_eq!(code(&o), 2, "{}", stderr(&o));
    let v = json_out(&o);
    let r = rules_of(&v);
    assert!(r.contains(&"S-SPEND".to_string()), "{r:?}");
    assert!(r.contains(&"S-TOKEN-DELEGATE".to_string()), "{r:?}");
}

#[test]
fn api_key_in_rpc_url_is_not_printed() {
    let ms = multisig_bytes(&Ms { config_authority: [0; 32], threshold: 1, time_lock: 0, members: vec![(key(M1), all())] });
    let url = chain_with(ms, |_, _| None);
    let secret = format!("{url}/v1/SECRETKEY123?api-key=SECRETKEY123");
    for args in [vec!["score", MS], vec!["score", MS, "--json"]] {
        let o = kova(&args, Some(&secret));
        assert!(code(&o) == 0 || code(&o) == 2, "{}", stderr(&o));
        assert!(!stdout(&o).contains("SECRETKEY123") && !stderr(&o).contains("SECRETKEY123"));
    }
}

// ---------------------------------------------------------------- web relay

struct Web(std::process::Child);
impl Drop for Web {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn start_web(rpc: &str) -> (Web, u16) {
    let port = free_port();
    let child = Command::new(env!("CARGO_BIN_EXE_kova"))
        .args(["web", "--port", &port.to_string(), "--rpc", rpc])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..50 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    (Web(child), port)
}

fn post(port: u16, body: &[u8]) -> (u16, String) {
    match ureq::post(&format!("http://127.0.0.1:{port}/rpc")).set("Content-Type", "application/json").send_bytes(body) {
        Ok(r) => (r.status(), r.into_string().unwrap_or_default()),
        Err(ureq::Error::Status(c, r)) => (c, r.into_string().unwrap_or_default()),
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn web_option_errors() {
    for (args, msg) in [(vec!["web", "--port", "abc"], "--port 숫자 오류"), (vec!["web", "--port", "70000"], "--port 숫자 오류"), (vec!["web", "--bogus"], "알 수 없는 옵션")] {
        let o = kova(&args, None);
        assert_eq!(code(&o), 1, "{args:?}");
        assert!(stderr(&o).contains(msg), "{args:?}: {}", stderr(&o));
    }
}

#[test]
fn web_serves_page_and_relays_only_reads() {
    let url = mock(Arc::new(|m, _| match m {
        "getAccountInfo" => Reply::Json(json!({"value": null})),
        _ => Reply::Status(500),
    }));
    let (_web, port) = start_web(&url);
    let page = ureq::get(&format!("http://127.0.0.1:{port}/")).call().unwrap();
    assert_eq!(page.status(), 200);
    assert!(page.into_string().unwrap().contains("<html"));
    for path in ["/app.js", "/kova.js", "/kova.wasm"] {
        assert_eq!(ureq::get(&format!("http://127.0.0.1:{port}{path}")).call().unwrap().status(), 200, "{path}");
    }
    match ureq::get(&format!("http://127.0.0.1:{port}/etc/passwd")).call() {
        Err(ureq::Error::Status(404, _)) => {}
        other => panic!("expected 404, got {:?}", other.map(|r| r.status())),
    }
    // read method is relayed
    let (c, b) = post(port, br#"{"jsonrpc":"2.0","id":1,"method":"getAccountInfo","params":["11111111111111111111111111111111"]}"#);
    assert_eq!(c, 200, "{b}");
    assert!(b.contains("\"value\":null"), "{b}");
    // anything that could write or spend is refused before it reaches the RPC
    for m in ["sendTransaction", "requestAirdrop", "simulateTransaction", "getSignaturesForAddress", ""] {
        let (c, _) = post(port, json!({"jsonrpc": "2.0", "id": 1, "method": m, "params": []}).to_string().as_bytes());
        assert_eq!(c, 403, "{m}");
    }
    // batch requests are not passed through either
    let (c, _) = post(port, br#"[{"jsonrpc":"2.0","id":1,"method":"getAccountInfo","params":[]},{"jsonrpc":"2.0","id":2,"method":"sendTransaction","params":[]}]"#);
    assert_eq!(c, 403);
    let (c, _) = post(port, b"not json");
    assert_eq!(c, 400);
    let big = vec![b' '; 64 * 1024 + 1];
    let (c, _) = post(port, &big);
    assert_eq!(c, 413);
}

#[test]
fn web_listens_on_loopback_only() {
    let url = mock(Arc::new(|_, _| Reply::Json(json!({"value": null}))));
    let (_web, port) = start_web(&url);
    assert!(std::net::TcpStream::connect(("127.0.0.1", port)).is_ok());
    // find a non-loopback local address, if any, and check the port is closed there
    let outward = std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| {
        s.connect("192.0.2.1:9")?;
        s.local_addr()
    });
    if let Ok(a) = outward {
        if !a.ip().is_loopback() && !a.ip().is_unspecified() {
            let r = std::net::TcpStream::connect_timeout(&std::net::SocketAddr::new(a.ip(), port), Duration::from_secs(2));
            assert!(r.is_err(), "web is reachable on {}", a.ip());
        }
    }
}

// ---------------------------------------------------------------- kova watch (12-03)

const GUARD: &str = "74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX";

fn pda(seeds: &[&[u8]], program: &str) -> String {
    use std::str::FromStr;
    let p = solana_address::Address::from_str(program).unwrap();
    solana_address::Address::find_program_address(seeds, &p).0.to_string()
}

/// GuardConfig bytes of the current layout (1,842 bytes)
fn guard_config_bytes(pending_eta: Option<i64>, exit_ready_at: i64, len: usize) -> Vec<u8> {
    use kova_rules::guard_state::DISC_GUARD_CONFIG;
    let pol = |w: &mut Writer, exit: i64| {
        w.u8(2).u8(0).u8(2).u8(2).u8(2).u8(2).i64(60).i64(exit).u32(0).u64(1).i64(3600).u64(2).u64(3).u8(2).u8(2);
    };
    let mut w = Writer::default();
    w.bytes(&DISC_GUARD_CONFIG).bytes(&key(MS)).bytes(&key(M1)).bytes(&key(M2)).u8(255).u8(254);
    pol(&mut w, 86_400);
    match pending_eta {
        Some(eta) => {
            w.u8(1);
            pol(&mut w, 864_000);
            w.i64(eta);
        }
        None => {
            w.u8(0);
        }
    }
    w.i64(0).u64(0).u64(0);
    w.bytes(&[0u8; 32 * 16]).u8(0).bytes(&[0u8; 8 * 16]).bytes(&[0u8; 16]).bytes(&[0u8; 8 * 16]).bytes(&[0u8; 12 * 48]).u8(0);
    w.bytes(&[0u8; 43 * 4]).u8(0).u64(3).bytes(&[0u8; 32]).i64(exit_ready_at);
    let mut d = w.0;
    d.resize(len, 0);
    d
}

fn review_bytes(index: u64, verdict: u8, reason: u8, hold_until: i64, cancel_requested: bool) -> Vec<u8> {
    use kova_rules::guard_state::DISC_REVIEW_RECORD;
    let mut w = Writer::default();
    w.bytes(&DISC_REVIEW_RECORD).bytes(&[1u8; 32]).u64(index).u8(1).bytes(&[0u8; 64]).i64(100).u8(verdict).u8(reason).i64(hold_until).u8(255).u8(cancel_requested as u8);
    w.0
}

fn proposal_bytes(index: u64, status_tag: u8) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&kova_rules::squads::DISC_PROPOSAL).bytes(&key(MS)).u64(index).u8(status_tag).i64(50).u8(255).u32(0).u32(0).u32(0);
    w.0
}

/// A chain with the multisig (transaction index 5), its guard config, and review records.
/// Every RPC method the CLI calls is logged in `seen`.
fn watch_chain(cfg: Vec<u8>, records: Vec<(u64, Vec<u8>, u8)>, seen: Arc<std::sync::Mutex<Vec<String>>>) -> String {
    watch_chain_with(cfg, records, vec![], false, seen)
}

/// `watch_chain` plus guard-owned accounts by proposal index at the rotation receipt PDA
/// (12-04); `fail_receipts` makes any batch that asks for a receipt address fail.
fn watch_chain_with(cfg: Vec<u8>, records: Vec<(u64, Vec<u8>, u8)>, receipts: Vec<(u64, Vec<u8>)>, fail_receipts: bool, seen: Arc<std::sync::Mutex<Vec<String>>>) -> String {
    let receipt_keys: Vec<String> = (1..=5u64).map(|i| pda(&[b"rotation", &key(&pda(&[b"guard", &key(MS)], GUARD)), &i.to_le_bytes()], GUARD)).collect();
    let ms = multisig_bytes(&Ms { config_authority: [0; 32], threshold: 2, time_lock: 0, members: vec![(key(M1), PERM_INITIATE | PERM_VOTE)] });
    let config = pda(&[b"guard", &key(MS)], GUARD);
    let mut by_key: Vec<(String, Value)> = vec![];
    for (i, rec, tag) in records {
        // an empty record = the proposal exists but the guard never reviewed it
        if !rec.is_empty() {
            by_key.push((pda(&[b"review", &key(&config), &i.to_le_bytes()], GUARD), account(GUARD, &rec, 1)["value"].clone()));
        }
        by_key.push((pda(&[b"multisig", &key(MS), b"transaction", &i.to_le_bytes(), b"proposal"], SQUADS), account(SQUADS, &proposal_bytes(i, tag), 1)["value"].clone()));
    }
    for (i, data) in receipts {
        by_key.push((receipt_keys[i as usize - 1].clone(), account(GUARD, &data, 1)["value"].clone()));
    }
    mock(Arc::new(move |method, params| {
        seen.lock().unwrap().push(method.to_string());
        match method {
            "getMultipleAccounts" if fail_receipts && params[0].as_array().unwrap().iter().any(|k| receipt_keys.iter().any(|r| r == k.as_str().unwrap())) => Reply::Status(503),
            "getAccountInfo" if params[0] == MS => Reply::Json(account(SQUADS, &ms, 5_000_000)),
            "getAccountInfo" if params[0] == config.as_str() => Reply::Json(account(GUARD, &cfg, 5_000_000)),
            "getAccountInfo" => Reply::Json(json!({"value": null})),
            "getMultipleAccounts" => {
                let list: Vec<Value> = params[0].as_array().unwrap().iter().map(|k| by_key.iter().find(|(x, _)| x == k.as_str().unwrap()).map(|(_, v)| v.clone()).unwrap_or(Value::Null)).collect();
                Reply::Json(json!({"value": list}))
            }
            "getSlot" => Reply::Json(json!(1000)),
            "getBlockTime" => Reply::Json(json!(1_000_000)),
            _ => Reply::Status(400),
        }
    }))
}

#[test]
fn watch_shows_waiting_hold_pending_policy_and_exit() {
    let seen = Arc::new(std::sync::Mutex::new(vec![]));
    let cfg = guard_config_bytes(Some(1_000_060), 1_086_400, kova_rules::guard_state::GUARD_CONFIG_LEN);
    let records = vec![
        (2, review_bytes(2, 0, 0, 100, false), 5),            // executed: counted only
        (3, review_bytes(3, 1, 1, 1_086_400, true), 3),       // Hold, Approved, cancel requested
        (4, review_bytes(4, 2, 15, 100, false), 2),           // rejected: counted only
    ];
    let rpc = watch_chain(cfg, records, seen.clone());
    let o = kova(&["watch", MS, "--json"], Some(&rpc));
    assert_eq!(code(&o), 3, "{}", stderr(&o));
    let v = json_out(&o);
    assert_eq!(v["now"], 1_000_000);
    assert_eq!(v["pending_policy"]["apply_from"], 1_000_060);
    assert_eq!(v["pending_policy"]["exit_delay_secs"], 864_000);
    assert_eq!(v["exit_ready_at"], 1_086_400);
    let w = v["waiting"].as_array().unwrap();
    assert_eq!(w.len(), 1);
    assert_eq!((w[0]["index"].as_u64(), w[0]["verdict"].as_str(), w[0]["reason_name"].as_str()), (Some(3), Some("Hold"), Some("AuthChange")));
    assert_eq!((w[0]["hold_until"].as_i64(), w[0]["cancel_requested"].as_bool()), (Some(1_086_400), Some(true)));
    assert_eq!(v["policy_authority"], M1);
    // read-only: no sending or signing method was ever called
    let methods = seen.lock().unwrap().clone();
    assert!(methods.iter().all(|m| ["getAccountInfo", "getMultipleAccounts", "getSlot", "getBlockTime"].contains(&m.as_str())), "{methods:?}");
    // text output says the same
    let t = kova(&["watch", MS], Some(&rpc));
    let out = stdout(&t);
    assert!(out.contains("탈출 요청   있음") && out.contains("#3") && out.contains("Hold(AuthChange)") && out.contains("취소 요청 있음"), "{out}");
}

#[test]
fn watch_quiet_guard_exits_zero() {
    let seen = Arc::new(std::sync::Mutex::new(vec![]));
    let cfg = guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN);
    let rpc = watch_chain(cfg, vec![(1, review_bytes(1, 0, 0, 100, false), 5)], seen);
    let o = kova(&["watch", MS, "--json"], Some(&rpc));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let v = json_out(&o);
    assert!(v["pending_policy"].is_null() && v["exit_ready_at"].is_null() && v["waiting"].as_array().unwrap().is_empty());
}

#[test]
fn watch_other_layout_and_missing_guard() {
    let seen = Arc::new(std::sync::Mutex::new(vec![]));
    let rpc = watch_chain(guard_config_bytes(None, 0, 1265), vec![], seen.clone());
    let o = kova(&["watch", MS], Some(&rpc));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("다른 빌드"), "{}", stderr(&o));
    let rpc = chain_with(multisig_bytes(&Ms { config_authority: [0; 32], threshold: 2, time_lock: 0, members: vec![] }), |_, _| None);
    let o = kova(&["watch", MS], Some(&rpc));
    assert_eq!(code(&o), 1);
    assert!(stderr(&o).contains("가드 설정 계정이 없어요"), "{}", stderr(&o));
    let o = kova(&["watch"], None);
    assert_eq!(code(&o), 1);
}

// ---------------------------------------------------------------- score: required lookups and install readiness (12-04)

fn guard_signer() -> String {
    pda(&[b"signer", &key(MS)], GUARD)
}

/// structure B: customer M1 (propose, vote) + guard signer (vote, execute), 2-of-2
fn structure_b(transaction_index: u64) -> Vec<u8> {
    let g = key(&guard_signer());
    multisig_bytes_at(&Ms { config_authority: [0; 32], threshold: 2, time_lock: 0, members: vec![(key(M1), PERM_INITIATE | PERM_VOTE), (g, PERM_VOTE | PERM_EXECUTE)] }, transaction_index)
}

fn fails_for_squads_program_accounts(m: &str, p: &Value) -> Option<Reply> {
    (m == "getProgramAccounts" && p[0] == SQUADS).then_some(Reply::Status(503))
}

#[test]
fn spending_limit_failure_is_not_the_same_as_zero_found() {
    // same multisig: the spending limit list read empty vs the read failed
    let ok = chain_with(structure_b(0), |_, _| None);
    let a = kova(&["score", MS, "--json"], Some(&ok));
    assert_eq!(code(&a), 0, "{}", stderr(&a));
    let va = json_out(&a);
    assert_eq!((va["install_check"].as_str(), va["installable"].as_bool()), (Some("ready"), Some(true)));
    assert_eq!(coverage_status(&va, "spending limit"), "확인");
    assert!(reason_codes(&va).is_empty());

    let bad = chain_with(structure_b(0), fails_for_squads_program_accounts);
    let b = kova(&["score", MS, "--json"], Some(&bad));
    assert_eq!(code(&b), 2, "{}", stderr(&b));
    let vb = json_out(&b);
    assert_eq!((vb["install_check"].as_str(), vb["installable"].as_bool()), (Some("unknown"), Some(false)));
    assert_eq!(coverage_status(&vb, "spending limit"), "실패");
    assert_eq!(reason_codes(&vb), ["spending_limit_unknown"]);
    // what is kept apart: score, critical flag and the rest of the coverage are unchanged
    assert_eq!(va["score"], vb["score"]);
    assert_eq!((va["critical_found"].as_bool(), vb["critical_found"].as_bool()), (Some(false), Some(false)));
    assert_eq!(rules_of(&va), rules_of(&vb));
    for item in ["stake 권한", "토큰 위임", "업그레이드 권한", "가드"] {
        assert_eq!(coverage_status(&va, item), coverage_status(&vb, item), "{item}");
    }
    // text: the failed case never says the guard can be installed
    let ta = stdout(&kova(&["score", MS], Some(&ok)));
    let tb = stdout(&kova(&["score", MS], Some(&bad)));
    assert!(ta.contains("가드 설치 가능"), "{ta}");
    assert!(tb.contains("가드 설치 판단 불가") && !tb.contains("가드 설치 가능"), "{tb}");
    assert!(tb.contains("지출 한도(spending limit)를 확인하지 못해"), "{tb}");
}

#[test]
fn proposals_already_made_block_a_direct_install() {
    // structure B, guard config not created yet, but 41 proposals exist: initialize says 6015
    let url = chain_with(structure_b(41), |_, _| None);
    let o = kova(&["score", MS, "--json"], Some(&url));
    assert_eq!(code(&o), 2, "{}", stderr(&o));
    let v = json_out(&o);
    assert_eq!(v["transaction_index"], 41);
    assert_eq!(v["guard_status"], "config_missing");
    assert_eq!(v["install_check"], "blocked");
    assert_eq!(reason_codes(&v), ["not_fresh"]);
    assert_eq!(v["critical_found"], false);
    let t = stdout(&kova(&["score", MS], Some(&url)));
    assert!(t.contains("6015(NotFresh)") && t.contains("안건 번호  41") && t.contains("가드 설정 없음"), "{t}");
}

#[test]
fn vault_balance_zero_missing_and_failed_stay_apart() {
    use std::str::FromStr;
    let squads = solana_address::Address::from_str(SQUADS).unwrap();
    let ms_addr = solana_address::Address::from_str(MS).unwrap();
    let vault = |i: u8| solana_address::Address::find_program_address(&[b"multisig", ms_addr.as_ref(), b"vault", &[i]], &squads).0.to_string();
    let (v0, v2) = (vault(0), vault(2));
    let url = chain_with(structure_b(0), move |m, p| {
        if m != "getAccountInfo" {
            return None;
        }
        if p[0] == v0.as_str() {
            return Some(Reply::Json(account(SYSTEM, &[], 2_500_000_000)));
        }
        if p[0] == v2.as_str() {
            return Some(Reply::Status(503));
        }
        None
    });
    let o = kova(&["score", MS, "--json", "--vaults", "0,1,2"], Some(&url));
    let v = json_out(&o);
    let vs = v["vaults"].as_array().unwrap();
    let got: Vec<(f64, &str)> = vs.iter().map(|x| (x["sol"].as_f64().unwrap(), x["sol_status"].as_str().unwrap())).collect();
    assert_eq!(got, [(2.5, "checked"), (0.0, "no_account"), (0.0, "failed")]);
    assert_eq!(v["vaults_checked"], json!([0, 1, 2]));
    assert_eq!(coverage_status(&v, "vault 잔액"), "실패");
    assert_eq!(coverage_status(&v, "vault 범위"), "확인");
    // a balance failure alone does not decide install readiness
    assert_eq!((code(&o), v["install_check"].as_str()), (0, Some("ready")));
    let t = stdout(&kova(&["score", MS, "--vaults", "0,1,2"], Some(&url)));
    assert!(t.contains("2.5000 SOL") && t.contains("0 SOL (계정 없음)") && t.contains("잔액 확인 못 함"), "{t}");
    // default scope is vault #0 only, and the coverage says so
    let d = json_out(&kova(&["score", MS, "--json"], Some(&url)));
    assert_eq!(d["vaults_checked"], json!([0]));
    let note = d["coverage"].as_array().unwrap().iter().find(|c| c["item"] == "vault 범위").unwrap()["note"].as_str().unwrap().to_string();
    assert!(note.contains("#0만") && note.contains("--vaults"), "{note}");
}

#[test]
fn guard_read_failure_is_not_shown_as_no_guard() {
    let config = pda(&[b"guard", &key(MS)], GUARD);
    let url = chain_with(structure_b(3), move |m, p| (m == "getAccountInfo" && p[0] == config.as_str()).then_some(Reply::Status(503)));
    let o = kova(&["score", MS, "--json"], Some(&url));
    assert_eq!(code(&o), 2, "{}", stderr(&o));
    let v = json_out(&o);
    assert_eq!(v["guard_installed"], false); // old key, old type
    assert_eq!(v["guard_status"], "unknown");
    assert_eq!(coverage_status(&v, "가드"), "실패");
    assert_eq!(v["install_check"], "unknown");
    // proposals do not block when it is unknown whether a guard is already installed
    assert_eq!(reason_codes(&v), ["guard_unknown"]);
    // the score is unchanged (S-NOGUARD stays) and the text says why
    assert!(rules_of(&v).contains(&"S-NOGUARD".to_string()));
    let t = stdout(&kova(&["score", MS], Some(&url)));
    assert!(t.contains("확인 못 함 (가드 설정 조회 실패)") && t.contains("S-NOGUARD 감점을 그대로"), "{t}");
    assert!(!t.contains("가드      없음"), "{t}");
}

#[test]
fn installed_guard_shows_roles_membership_and_independent_attester() {
    // config: policy authority M1 (a member), attester M2 (not a member)
    let cfg = guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN);
    let config = pda(&[b"guard", &key(MS)], GUARD);
    let url = chain_with(structure_b(7), move |m, p| (m == "getAccountInfo" && p[0] == config.as_str()).then(|| Reply::Json(account(GUARD, &cfg, 1))));
    let o = kova(&["score", MS, "--json"], Some(&url));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let v = json_out(&o);
    assert_eq!((v["guard_installed"].as_bool(), v["guard_status"].as_str()), (Some(true), Some("installed")));
    assert_eq!((v["install_check"].as_str(), v["installable"].as_bool()), (Some("installed"), Some(true)));
    assert_eq!((v["guard_policy_authority"].as_str(), v["guard_attester"].as_str()), (Some(M1), Some(M2)));
    assert_eq!(v["guard_policy_authority_is_member"], true);
    assert_eq!(v["guard_attester_is_member"], false);
    assert_eq!(v["guard_attester_independent"], true);
    assert_eq!(v["score"], 80); // only S-TL0 (time_lock 0)
    let t = stdout(&kova(&["score", MS], Some(&url)));
    assert!(t.contains(&format!("{M1}  (이 멀티시그 멤버)")) && t.contains(&format!("{M2}  (멤버 아님)")), "{t}");
    assert!(t.contains("독립 증명자: 증명자가 이 멀티시그 멤버가 아니에요"), "{t}");
    // no guard: the member flags are null, not false
    let plain = json_out(&kova(&["score", MS, "--json"], Some(&chain_with(structure_b(0), |_, _| None))));
    assert!(plain["guard_attester_is_member"].is_null() && plain["guard_attester_independent"].is_null());
}

#[test]
fn watch_unreadable_record_is_never_reported_as_quiet() {
    // #1 executed (readable), #2 a 132-byte record of an older build, Approved in Squads;
    // #4 Approved but never reviewed by the guard
    let seen = Arc::new(std::sync::Mutex::new(vec![]));
    let cfg = guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN);
    let old = review_bytes(2, 1, 1, 2_000_000, false)[..132].to_vec();
    let records = vec![(1, review_bytes(1, 0, 0, 100, false), 5), (2, old, 3), (4, vec![], 3)];
    let rpc = watch_chain(cfg, records, seen);
    let o = kova(&["watch", MS, "--json"], Some(&rpc));
    // 12-04: was 0 ("nothing waiting") before, because #2 was skipped silently
    assert_eq!(code(&o), 3, "{}", stderr(&o));
    let v = json_out(&o);
    assert!(v["waiting"].as_array().unwrap().is_empty());
    assert_eq!(v["complete"], false);
    assert_eq!(v["unreadable_records"], json!([{"index": 2, "len": 132}]));
    assert_eq!(v["approved_unreviewed"], json!([4]));
    assert_eq!(v["needs_attention"], true);
    let t = stdout(&kova(&["watch", MS], Some(&rpc)));
    assert!(t.contains("해석 못 한 검토 기록 1개: #2(132바이트)") && t.contains("가드 검토 전인 승인 안건: #4"), "{t}");
    // approved-but-unreviewed alone is shown, not counted as waiting (exit code unchanged)
    let rpc = watch_chain(guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN), vec![(4, vec![], 3)], Arc::new(std::sync::Mutex::new(vec![])));
    let o = kova(&["watch", MS, "--json"], Some(&rpc));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!((json_out(&o)["complete"].as_bool(), json_out(&o)["approved_unreviewed"].clone()), (Some(true), json!([4])));
}

#[test]
fn watch_read_failure_is_an_error_not_quiet() {
    // the config reads, the batched record read fails: exit 1, never 0
    let cfg = guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN);
    let config = pda(&[b"guard", &key(MS)], GUARD);
    let ms = multisig_bytes(&Ms { config_authority: [0; 32], threshold: 2, time_lock: 0, members: vec![(key(M1), PERM_INITIATE | PERM_VOTE)] });
    let rpc = mock(Arc::new(move |m, p| match m {
        "getAccountInfo" if p[0] == MS => Reply::Json(account(SQUADS, &ms, 1)),
        "getAccountInfo" if p[0] == config.as_str() => Reply::Json(account(GUARD, &cfg, 1)),
        "getMultipleAccounts" => Reply::Status(503),
        _ => Reply::Status(400),
    }));
    let o = kova(&["watch", MS, "--json"], Some(&rpc));
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    assert!(stdout(&o).is_empty());
}

#[test]
fn watch_cost_grows_with_the_proposal_count() {
    // 3,000 proposals: 6,000 PDAs, read 100 per getMultipleAccounts call -> 60 calls
    let n: u64 = 3_000;
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let c2 = calls.clone();
    let cfg = guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN);
    let config = pda(&[b"guard", &key(MS)], GUARD);
    let ms = multisig_bytes_at(&Ms { config_authority: [0; 32], threshold: 2, time_lock: 0, members: vec![(key(M1), PERM_INITIATE | PERM_VOTE)] }, n);
    let rpc = mock(Arc::new(move |m, p| match m {
        "getAccountInfo" if p[0] == MS => Reply::Json(account(SQUADS, &ms, 1)),
        "getAccountInfo" if p[0] == config.as_str() => Reply::Json(account(GUARD, &cfg, 1)),
        "getMultipleAccounts" => {
            c2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Reply::Json(json!({"value": vec![Value::Null; p[0].as_array().unwrap().len()]}))
        }
        "getSlot" => Reply::Json(json!(1)),
        "getBlockTime" => Reply::Json(json!(1_000_000)),
        _ => Reply::Status(400),
    }));
    let t = std::time::Instant::now();
    let o = kova(&["watch", MS, "--json"], Some(&rpc));
    let took = t.elapsed();
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 60);
    eprintln!("watch over {n} proposals: 60 getMultipleAccounts calls, {took:?} with a local mock (debug build)");
}

fn receipt_bytes(expires_at: i64) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&kova_rules::guard_state::DISC_ROTATION_APPROVAL).bytes(&[9u8; 32]).i64(expires_at);
    w.0
}

#[test]
fn watch_shows_whether_a_rotation_hold_has_a_receipt() {
    // 12-04 decision 5: reason 29 (RotationApprovalRequired) proposals show their receipt.
    // now = 1,000,000. #1 live receipt, #2 expired, #3 none, #4 Hold for another reason.
    let cfg = guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN);
    let records = vec![
        (1, review_bytes(1, 1, 29, 1_000_100, false), 3),
        (2, review_bytes(2, 1, 29, 1_000_100, false), 3),
        (3, review_bytes(3, 1, 29, 1_000_100, false), 3),
        (4, review_bytes(4, 1, 1, 1_000_100, false), 3),
    ];
    let receipts = vec![(1, receipt_bytes(1_000_500)), (2, receipt_bytes(999_000))];
    let rpc = watch_chain_with(cfg.clone(), records.clone(), receipts.clone(), false, Arc::new(std::sync::Mutex::new(vec![])));
    let o = kova(&["watch", MS, "--json"], Some(&rpc));
    assert_eq!(code(&o), 3, "{}", stderr(&o));
    let v = json_out(&o);
    let w = v["waiting"].as_array().unwrap();
    assert_eq!(w.iter().map(|r| r["rotation_receipt"].clone()).collect::<Vec<_>>(), vec![
        json!({"status": "registered", "expires_at": 1_000_500, "expired": false}),
        json!({"status": "registered", "expires_at": 999_000, "expired": true}),
        json!({"status": "missing"}),
        Value::Null,
    ]);
    assert_eq!((v["complete"].as_bool(), v["unreadable_receipts"].clone()), (Some(true), json!([])));
    let t = stdout(&kova(&["watch", MS], Some(&rpc)));
    assert!(t.contains("Hold(RotationApprovalRequired)") && t.contains("등록 있음(만료 1000500, 500초 남음)"), "{t}");
    assert!(t.contains("등록 있음, 만료됨(999000)") && t.contains("등록 없음: 대기가 끝나도 실행 안 됨"), "{t}");

    // a receipt of another layout, then a failed receipt read: partial failure, exit code unchanged
    let mut odd = receipts.clone();
    odd[0].1.push(0);
    let rpc = watch_chain_with(cfg.clone(), records.clone(), odd, false, Arc::new(std::sync::Mutex::new(vec![])));
    let v = json_out(&kova(&["watch", MS, "--json"], Some(&rpc)));
    assert_eq!((v["complete"].as_bool(), v["unreadable_receipts"].clone()), (Some(false), json!([1])));
    assert_eq!(v["waiting"][0]["rotation_receipt"], json!({"status": "unknown"}));
    let rpc = watch_chain_with(cfg, records, receipts, true, Arc::new(std::sync::Mutex::new(vec![])));
    let o = kova(&["watch", MS, "--json"], Some(&rpc));
    assert_eq!(code(&o), 3, "{}", stderr(&o));
    let v = json_out(&o);
    assert_eq!((v["complete"].as_bool(), v["unreadable_receipts"].clone()), (Some(false), json!([1, 2, 3])));
    assert!(stdout(&kova(&["watch", MS], Some(&rpc))).contains("등록 조회 실패: 판단 못 함"));
}

#[test]
fn installed_guard_with_an_old_spending_limit_is_blocked() {
    // shape of scene B-L4: limit added while controlled, then autonomous, then installed
    // (transaction_index 0). The guard cannot see the limit; the CLI must.
    let cfg = guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN);
    let config = pda(&[b"guard", &key(MS)], GUARD);
    let mut sl = Writer::default();
    sl.bytes(&[0u8; 8]).bytes(&key(MS)).bytes(&[1; 32]).u8(0).bytes(&[0; 32]).u64(400_000_000).u8(0).u64(400_000_000).i64(0).u8(255).u32(1).bytes(&[9u8; 32]).u32(0);
    let sl = sl.0;
    let url = chain_with(structure_b(0), move |m, p| match m {
        "getAccountInfo" if p[0] == config.as_str() => Some(Reply::Json(account(GUARD, &cfg, 1))),
        "getProgramAccounts" if p[0] == SQUADS => Some(Reply::Json(json!([{"pubkey": M2, "account": {"owner": SQUADS, "lamports": 1, "data": [B64.encode(&sl), "base64"]}}]))),
        _ => None,
    });
    let o = kova(&["score", MS, "--json"], Some(&url));
    assert_eq!(code(&o), 2, "{}", stderr(&o));
    let v = json_out(&o);
    assert_eq!(v["guard_status"], "installed");
    assert!(rules_of(&v).contains(&"S-SPEND".to_string()));
    assert_eq!((v["install_check"].as_str(), v["critical_found"].as_bool()), (Some("blocked"), Some(true)));
    assert_eq!(reason_codes(&v), ["critical"]);
}

/// Writes real outputs of the cases above to $KOVA_EXAMPLES_DIR (doc and handoff examples).
/// Does nothing when the variable is unset.
#[test]
fn dump_examples_for_docs() {
    let Ok(dir) = std::env::var("KOVA_EXAMPLES_DIR") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let save = |name: &str, args: &[&str], rpc: &str| {
        let o = kova(args, Some(rpc));
        let body = format!("$ kova {}\n# exit {}\n{}", args.join(" "), code(&o), stdout(&o));
        std::fs::write(dir.join(name), body).unwrap();
    };
    let config = pda(&[b"guard", &key(MS)], GUARD);
    let ready = chain_with(structure_b(0), |_, _| None);
    save("score-ready.json.txt", &["score", MS, "--json"], &ready);
    save("score-ready.txt", &["score", MS], &ready);
    let sl_fail = chain_with(structure_b(0), fails_for_squads_program_accounts);
    save("score-sl-failed.json.txt", &["score", MS, "--json"], &sl_fail);
    save("score-sl-failed.txt", &["score", MS], &sl_fail);
    save("score-tx41.txt", &["score", MS], &chain_with(structure_b(41), |_, _| None));
    let c2 = config.clone();
    let gfail = chain_with(structure_b(3), move |m, p| (m == "getAccountInfo" && p[0] == c2.as_str()).then_some(Reply::Status(503)));
    save("score-guard-failed.txt", &["score", MS], &gfail);
    let cfg = guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN);
    let c3 = config.clone();
    let inst = chain_with(structure_b(7), move |m, p| (m == "getAccountInfo" && p[0] == c3.as_str()).then(|| Reply::Json(account(GUARD, &cfg, 1))));
    save("score-installed.json.txt", &["score", MS, "--json"], &inst);
    save("score-installed.txt", &["score", MS], &inst);
    let old = review_bytes(2, 1, 1, 2_000_000, false)[..132].to_vec();
    let w = watch_chain(guard_config_bytes(None, 0, kova_rules::guard_state::GUARD_CONFIG_LEN), vec![(1, review_bytes(1, 0, 0, 100, false), 5), (2, old, 3), (4, vec![], 3)], Arc::new(std::sync::Mutex::new(vec![])));
    save("watch-unreadable.json.txt", &["watch", MS, "--json"], &w);
    save("watch-unreadable.txt", &["watch", MS], &w);
}

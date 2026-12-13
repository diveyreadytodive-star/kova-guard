//! Signing commands (12-12): `kova install`, `kova propose`, `kova crank` against a mock
//! JSON-RPC server. No real cluster is touched. Key files are made fresh in a temp folder.

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use kova_rules::borsh::Writer;
use kova_rules::squads::{DISC_MULTISIG, DISC_PROPOSAL, DISC_VAULT_TX, PERM_EXECUTE, PERM_INITIATE, PERM_VOTE};
use serde_json::{json, Value};
use solana_address::Address;
use solana_keypair::Keypair;
use solana_signer::Signer;
use std::process::{Command, Output};
use std::str::FromStr;
use std::sync::{Arc, Mutex};

const SQUADS: &str = "SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf";
const LOADER_V3: &str = "BPFLoaderUpgradeab1e11111111111111111111111";
const GUARD: &str = "AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ";
const MS: &str = "7mwFp219cFKMosmqGBPN6gU727nsVum1LTzDWZQwTWLC";
const OTHER: &str = "9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM";
const OTHER2: &str = "FUDkwHzQZdi4b3ecGj8zMyvVmZPFkZQxqXyQQvM72jjr";
const GENESIS_MAINNET: &str = "5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d";
const GENESIS_DEVNET: &str = "EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG";
const SIG: &str = "5VERv8NMvzbJMEkV8xnrLkEaWRtSz9CosKDYjCJjBRnbJLgp8uirBgmQpjKhoR4tjF3ZpRzrFmBV6UjKdiSZkQUW";

type Seen = Arc<Mutex<Vec<(String, Value)>>>;
type Handler = dyn Fn(&str, &Value) -> Option<Value> + Send + Sync;

/// Mock JSON-RPC: every call is logged in `seen`; `None` from the handler = HTTP 400.
fn mock(seen: Seen, handler: Arc<Handler>) -> String {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let v: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let method = v["method"].as_str().unwrap_or("").to_string();
            seen.lock().unwrap().push((method.clone(), v["params"].clone()));
            match handler(&method, &v["params"]) {
                Some(result) => {
                    let _ = req.respond(tiny_http::Response::from_string(json!({"jsonrpc": "2.0", "id": 1, "result": result}).to_string()));
                }
                None => {
                    let _ = req.respond(tiny_http::Response::from_string("{}").with_status_code(400));
                }
            }
        }
    });
    format!("http://127.0.0.1:{port}")
}

fn acc(owner: &str, data: &[u8]) -> Value {
    json!({"owner": owner, "lamports": 1_000_000, "data": [B64.encode(data), "base64"], "executable": false, "rentEpoch": 0})
}

fn key(s: &str) -> [u8; 32] {
    Address::from_str(s).unwrap().to_bytes()
}

fn pda(seeds: &[&[u8]], program: &str) -> String {
    Address::find_program_address(seeds, &Address::from_str(program).unwrap()).0.to_string()
}

fn multisig_bytes(transaction_index: u64, members: &[([u8; 32], u8)]) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&DISC_MULTISIG).bytes(&key(OTHER)).bytes(&[0u8; 32]).u16(2).u32(0).u64(transaction_index).u64(0).u8(0).u8(255);
    w.u32(members.len() as u32);
    for (k, m) in members {
        w.bytes(k).u8(*m);
    }
    w.0
}

fn guard_config_bytes() -> Vec<u8> {
    use kova_rules::guard_state::{DISC_GUARD_CONFIG, GUARD_CONFIG_LEN};
    let mut w = Writer::default();
    w.bytes(&DISC_GUARD_CONFIG).bytes(&key(MS)).bytes(&key(OTHER)).bytes(&key(OTHER)).u8(255).u8(254);
    // layout 3 (12-12): policy from the shared encoder, no pending policy, book bump,
    // 16 protocol slots, seq, hash, exit ready / expires, three empty pending changes, payer, exited
    let mut p = kova_rules::decide::Policy::demo();
    (p.delay_secs, p.exit_delay_secs, p.proof_threshold, p.cap_window_secs, p.cap_lamports, p.new_dest_cap_lamports) = (60, 86_400, 1, 3600, 2, 3);
    kova_rules::guard_ix::write_policy(&mut w, &p);
    w.u8(0).u8(253).bytes(&[0u8; 76 * 16]).u8(0).u64(3).bytes(&[0u8; 32]).i64(0).i64(0);
    w.u8(0).u8(0).u8(0).bytes(&[9u8; 32]).u8(0);
    let mut d = w.0;
    d.resize(GUARD_CONFIG_LEN, 0);
    d
}

fn review_bytes(index: u64, verdict: u8, reason: u8, hold_until: i64) -> Vec<u8> {
    use kova_rules::guard_state::DISC_REVIEW_RECORD;
    let mut w = Writer::default();
    w.bytes(&DISC_REVIEW_RECORD).bytes(&[1u8; 32]).u64(index).u8(0).bytes(&[0u8; 64]).i64(100).u8(verdict).u8(reason).i64(hold_until).u8(255).u8(0);
    w.bytes(&[9u8; 32]).u8(0).i64(0);
    w.0
}

fn proposal_bytes(index: u64, status_tag: u8) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&DISC_PROPOSAL).bytes(&key(MS)).u64(index).u8(status_tag).i64(50).u8(255).u32(0).u32(0).u32(0);
    w.0
}

/// vault transaction: vault → `to`, 1000 lamports (no lookup tables)
fn vault_tx_bytes(index: u64, vault: &str, to: &str) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&DISC_VAULT_TX).bytes(&key(MS)).bytes(&key(OTHER)).u64(index).u8(255).u8(0).u8(255).u32(0);
    w.u8(1).u8(1).u8(1).u32(3).bytes(&key(vault)).bytes(&key(to)).bytes(&[0u8; 32]);
    let mut data = 2u32.to_le_bytes().to_vec();
    data.extend_from_slice(&1000u64.to_le_bytes());
    w.u32(1).u8(2).u32(2).u8(0).u8(1).u32(data.len() as u32).bytes(&data);
    w.u32(0);
    w.0
}

fn keyfile(dir: &std::path::Path, name: &str) -> (String, Address) {
    let k = Keypair::new();
    let p = dir.join(name);
    std::fs::write(&p, serde_json::to_string(&k.to_bytes().to_vec()).unwrap()).unwrap();
    (p.to_string_lossy().to_string(), k.pubkey())
}

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("kova-ops-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn kova(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kova"))
        .args(args)
        .env_remove("KOVA_DEV")
        .env_remove("KOVA_SIGNING_RPC_URL")
        .env_remove("KOVA_RPC_URL")
        .env("KOVA_RPC_TIMEOUT_SECS", "2")
        .env("KOVA_CONFIRM_POLL_MS", "10")
        .output()
        .unwrap()
}

fn out(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

fn methods(seen: &Seen) -> Vec<String> {
    seen.lock().unwrap().iter().map(|(m, _)| m.clone()).collect()
}

fn install_args<'a>(kp: &'a str, rpc: &'a str) -> Vec<&'a str> {
    vec!["install", "--keypair", kp, "--guard-program", GUARD, "--attester", OTHER, "--policy-authority", OTHER, "--proof-threshold", "0.1", "--cap", "0.5", "--new-dest-cap", "0.15", "--rpc", rpc]
}

#[test]
fn signing_commands_refuse_mainnet_by_genesis_hash() {
    let dir = tmpdir("mainnet");
    let (kp, _) = keyfile(&dir, "k.json");
    let seen: Seen = Arc::default();
    let url = mock(seen.clone(), Arc::new(|m, _| (m == "getGenesisHash").then(|| json!(GENESIS_MAINNET))));
    let mut runs = vec![install_args(&kp, &url)];
    let mut y = install_args(&kp, &url);
    y.push("--yes");
    runs.push(y);
    runs.push(vec!["propose", MS, "--keypair", &kp, "--to", OTHER, "--sol", "0.01", "--rpc", &url, "--yes"]);
    runs.push(vec!["crank", MS, "--guard-program", GUARD, "--keypair", &kp, "--rpc", &url]);
    for args in runs {
        let o = kova(&args);
        assert_eq!(o.status.code(), Some(1), "{}", out(&o));
        assert!(out(&o).contains("메인넷"), "{}", out(&o));
    }
    assert!(!methods(&seen).iter().any(|m| m == "sendTransaction" || m == "getLatestBlockhash"));
}

#[test]
fn install_refuses_a_policy_below_the_floors_before_any_rpc_call() {
    let dir = tmpdir("floor");
    let (kp, _) = keyfile(&dir, "k.json");
    let seen: Seen = Arc::default();
    let url = mock(seen.clone(), Arc::new(|_, _| None));
    for extra in [["--delay", "10"], ["--exit-delay", "3600"], ["--cap-window", "0"]] {
        let mut a = install_args(&kp, &url);
        a.extend_from_slice(&extra);
        let o = kova(&a);
        assert_eq!(o.status.code(), Some(1));
        assert!(out(&o).contains("운영 바닥"), "{}", out(&o));
    }
    assert!(methods(&seen).is_empty());
    // a missing money limit is an error, not a hidden default
    let o = kova(&["install", "--keypair", &kp, "--guard-program", GUARD, "--attester", OTHER, "--policy-authority", OTHER, "--rpc", &url]);
    assert!(out(&o).contains("--proof-threshold"), "{}", out(&o));
    // the policy authority has no default either (12-12 review)
    let o = kova(&["install", "--keypair", &kp, "--guard-program", GUARD, "--attester", OTHER, "--proof-threshold", "0.1", "--cap", "0.5", "--new-dest-cap", "0.15", "--rpc", &url]);
    assert_eq!(o.status.code(), Some(1));
    assert!(out(&o).contains("--policy-authority 가 필요해요"), "{}", out(&o));
    // a bad key file is reported without its content
    std::fs::write(dir.join("bad.json"), "[1,2,3]").unwrap();
    let bad = dir.join("bad.json").to_string_lossy().to_string();
    let o = kova(&install_args(&bad, &url));
    assert!(out(&o).contains("64바이트"), "{}", out(&o));
}

fn devnet_chain(seen: Seen, ms: Vec<u8>, extra: Vec<(String, Value)>, sim_logs: Vec<String>) -> String {
    devnet_chain_bin(seen, ms, extra, sim_logs, b"ELF production build ... KOVA-GUARD layout 3 (12-12) ...")
}

/// same, with the guard's ProgramData bytes after the 45-byte header
fn devnet_chain_bin(seen: Seen, ms: Vec<u8>, extra: Vec<(String, Value)>, sim_logs: Vec<String>, bin: &'static [u8]) -> String {
    let pdata = OTHER2;
    let mut prog = vec![2u8, 0, 0, 0];
    prog.extend_from_slice(&key(pdata));
    let mut pd = vec![3u8, 0, 0, 0];
    pd.extend_from_slice(&[0u8; 41]);
    pd.extend_from_slice(bin);
    let pc = pda(&[b"multisig", b"program_config"], SQUADS);
    let config = pda(&[b"guard", &key(MS)], GUARD);
    let cfg = guard_config_bytes();
    // 12-13: score also checks the payment book (layout 3, 2,400 bytes)
    let book = pda(&[b"book", &key(MS)], GUARD);
    let mut bk = kova_rules::guard_state::DISC_GUARD_BOOK.to_vec();
    bk.resize(kova_rules::guard_state::GUARD_BOOK_LEN, 0);
    mock(
        seen,
        Arc::new(move |m, p| match m {
            "getGenesisHash" => Some(json!(GENESIS_DEVNET)),
            "getAccountInfo" => {
                let k = p[0].as_str().unwrap();
                Some(json!({"value": if k == GUARD {
                    acc(LOADER_V3, &prog)
                } else if k == pdata {
                    acc(LOADER_V3, &pd)
                } else if k == pc {
                    acc(SQUADS, &[7u8; 96])
                } else if k == MS {
                    acc(SQUADS, &ms)
                } else if k == config {
                    acc(GUARD, &cfg)
                } else if k == book {
                    acc(GUARD, &bk)
                } else {
                    extra.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()).unwrap_or(Value::Null)
                }}))
            }
            "getMultipleAccounts" => {
                let list: Vec<Value> = p[0].as_array().unwrap().iter().map(|k| extra.iter().find(|(x, _)| x == k.as_str().unwrap()).map(|(_, v)| v.clone()).unwrap_or(Value::Null)).collect();
                Some(json!({"value": list}))
            }
            "getSlot" => Some(json!(1000)),
            "getBlockTime" => Some(json!(1_000_000)),
            "getLatestBlockhash" => Some(json!({"value": {"blockhash": "11111111111111111111111111111111", "lastValidBlockHeight": 1}})),
            "sendTransaction" => Some(json!(SIG)),
            "getTransaction" => Some(json!({"meta": {"err": null, "logMessages": ["Program log: ok"], "computeUnitsConsumed": 1234, "fee": 5000, "preBalances": [], "postBalances": []}, "transaction": {"message": {"accountKeys": []}}})),
            "simulateTransaction" => Some(json!({"value": {"err": null, "logs": sim_logs}})),
            _ => None,
        }),
    )
}

#[test]
fn install_without_yes_shows_the_plan_and_sends_nothing() {
    let dir = tmpdir("plan");
    let (kp, me) = keyfile(&dir, "k.json");
    let seen: Seen = Arc::default();
    let url = devnet_chain(seen.clone(), vec![], vec![], vec![]);
    let o = kova(&install_args(&kp, &url));
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    let s = out(&o);
    assert!(s.contains("2-of-2") && s.contains(&me.to_string()) && s.contains("보내지 않았어요"), "{s}");
    assert!(s.contains("time_lock 0 인 이유") && !s.contains("정책 권한자가 고객 키와 같아요"), "{s}");
    assert!(!methods(&seen).iter().any(|m| m == "sendTransaction"));
    // the customer key as policy authority: allowed, with a warning naming the loosening wait
    // (12-13: max(delay, exit delay), not the delay alone)
    let me_s = me.to_string();
    let mut a = install_args(&kp, &url);
    let i = a.iter().position(|x| *x == "--policy-authority").unwrap();
    a[i + 1] = &me_s;
    a.extend_from_slice(&["--delay", "3600"]);
    let o = kova(&a);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    assert!(out(&o).contains("정책 권한자가 고객 키와 같아요") && out(&o).contains("정책 완화 대기 604800초"), "{}", out(&o));
}

#[test]
fn install_for_an_inner_multisig_customer_prints_initialize_for_its_proposal() {
    let dir = tmpdir("inner");
    let (payer, _) = keyfile(&dir, "payer.json");
    let seen: Seen = Arc::default();
    let url = devnet_chain(seen.clone(), vec![], vec![], vec![]);
    let o = kova(&["install", "--customer-vault", OTHER, "--fee-payer", &payer, "--guard-program", GUARD, "--attester", OTHER, "--policy-authority", OTHER, "--proof-threshold", "1", "--cap", "5", "--new-dest-cap", "0.5", "--rpc", &url, "--yes"]);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    let s = out(&o);
    // one transaction (multisig create); initialize is printed for the inner proposal
    assert_eq!(methods(&seen).iter().filter(|m| *m == "sendTransaction").count(), 1);
    assert!(s.contains("data_base64") && s.contains(GUARD) && s.contains("안쪽 멀티시그"), "{s}");
}

#[test]
fn propose_sends_create_proposal_and_approve_in_one_transaction() {
    let dir = tmpdir("propose");
    let (kp, me) = keyfile(&dir, "k.json");
    let seen: Seen = Arc::default();
    let ms = multisig_bytes(5, &[(me.to_bytes(), PERM_INITIATE | PERM_VOTE), (key(OTHER), PERM_VOTE | PERM_EXECUTE)]);
    let url = devnet_chain(seen.clone(), ms, vec![], vec![]);
    let o = kova(&["propose", MS, "--keypair", &kp, "--to", OTHER, "--sol", "0.01", "--rpc", &url, "--yes"]);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    assert!(out(&o).contains("#6"), "{}", out(&o));
    let raw = seen.lock().unwrap().iter().find(|(m, _)| m == "sendTransaction").map(|(_, p)| p[0].as_str().unwrap().to_string()).unwrap();
    let t: solana_transaction::Transaction = bincode::deserialize(&B64.decode(raw).unwrap()).unwrap();
    let progs: Vec<String> = t.message.instructions.iter().map(|ix| t.message.account_keys[ix.program_id_index as usize].to_string()).collect();
    assert_eq!(progs, vec![SQUADS, SQUADS, SQUADS]);
    // proposal_create carries index 6 (transaction_index 5 + 1)
    assert_eq!(&t.message.instructions[1].data[8..16], &6u64.to_le_bytes());
    assert_eq!(t.signatures.len(), 1, "customer is also the fee payer: one signature");
}

#[test]
fn propose_refuses_a_key_that_is_not_a_member() {
    let dir = tmpdir("nonmember");
    let (kp, _) = keyfile(&dir, "k.json");
    let seen: Seen = Arc::default();
    let url = devnet_chain(seen.clone(), multisig_bytes(5, &[(key(OTHER), PERM_INITIATE | PERM_VOTE)]), vec![], vec![]);
    let o = kova(&["propose", MS, "--keypair", &kp, "--to", OTHER, "--sol", "0.01", "--rpc", &url, "--yes"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(out(&o).contains("멤버가 아니에요"), "{}", out(&o));
    assert!(!methods(&seen).iter().any(|m| m == "sendTransaction"));
}

/// #1 Active (not reviewed), #2 Approved and reviewed Allow, #3 Approved on Hold until later
fn crank_accounts() -> Vec<(String, Value)> {
    let config = pda(&[b"guard", &key(MS)], GUARD);
    let vault = pda(&[b"multisig", &key(MS), b"vault", &[0]], SQUADS);
    let mut v = vec![];
    for (i, tag) in [(1u64, 1u8), (2, 3), (3, 3)] {
        v.push((pda(&[b"multisig", &key(MS), b"transaction", &i.to_le_bytes(), b"proposal"], SQUADS), acc(SQUADS, &proposal_bytes(i, tag))));
        v.push((pda(&[b"multisig", &key(MS), b"transaction", &i.to_le_bytes()], SQUADS), acc(SQUADS, &vault_tx_bytes(i, &vault, OTHER))));
    }
    v.push((pda(&[b"review", &key(&config), &2u64.to_le_bytes()], GUARD), acc(GUARD, &review_bytes(2, 0, 0, 0))));
    v.push((pda(&[b"review", &key(&config), &3u64.to_le_bytes()], GUARD), acc(GUARD, &review_bytes(3, 1, 1, 1_000_500))));
    v
}

#[test]
fn crank_dry_run_lists_review_execute_and_hold() {
    let seen: Seen = Arc::default();
    let url = devnet_chain(seen.clone(), multisig_bytes(3, &[]), crank_accounts(), vec![]);
    let o = kova(&["crank", MS, "--guard-program", GUARD, "--rpc", &url, "--dry-run"]);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    let s = out(&o);
    assert!(s.contains("#1 Active: review 할 차례"), "{s}");
    assert!(s.contains("#2 Approved: execute 할 차례"), "{s}");
    assert!(s.contains("#3 Approved: Hold") && s.contains("500초 남음"), "{s}");
    assert!(!methods(&seen).iter().any(|m| m == "sendTransaction"));
}

#[test]
fn crank_reviews_and_does_not_send_an_execute_the_guard_would_block() {
    let dir = tmpdir("crank");
    let (kp, _) = keyfile(&dir, "k.json");
    let seen: Seen = Arc::default();
    let blocked = vec!["Program log: kova: execute blocked, reason 9".to_string()];
    let url = devnet_chain(seen.clone(), multisig_bytes(3, &[]), crank_accounts(), blocked);
    let o = kova(&["crank", MS, "--guard-program", GUARD, "--keypair", &kp, "--rpc", &url]);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    let s = out(&o);
    // one transaction: the review of #1. #2 would be blocked (reason 9), so it is only simulated
    assert_eq!(methods(&seen).iter().filter(|m| *m == "sendTransaction").count(), 1, "{s}");
    assert!(s.contains("#1 review") && s.contains("사유 9") && s.contains("--send-blocked"), "{s}");
    // with --send-blocked the blocked execute is sent too (a record on chain)
    let seen2: Seen = Arc::default();
    let url = devnet_chain(seen2.clone(), multisig_bytes(3, &[]), crank_accounts(), vec!["Program log: kova: execute blocked, reason 9".into()]);
    let o = kova(&["crank", MS, "--guard-program", GUARD, "--keypair", &kp, "--rpc", &url, "--send-blocked"]);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    assert_eq!(methods(&seen2).iter().filter(|m| *m == "sendTransaction").count(), 2);
}

#[test]
fn rpc_connection_errors_do_not_print_the_url_path_or_query() {
    // nothing listens on port 1: a transport error, whose ureq text carries the whole URL
    let url = "http://127.0.0.1:1/v1/SECRETPATH?api-key=SECRETKEY";
    for args in [vec!["score", MS, "--rpc", url], vec!["watch", MS, "--guard-program", GUARD, "--rpc", url], vec!["crank", MS, "--guard-program", GUARD, "--dry-run", "--rpc", url]] {
        let o = kova(&args);
        let s = out(&o);
        assert_ne!(o.status.code(), Some(0), "{s}");
        assert!(!s.contains("SECRET"), "{s}");
        assert!(s.contains("127.0.0.1:1"), "{s}");
    }
}

#[test]
fn score_does_not_count_time_lock_zero_on_a_guarded_outer_multisig() {
    let seen: Seen = Arc::default();
    let gs = pda(&[b"signer", &key(MS)], GUARD);
    let ms = multisig_bytes(0, &[(key(OTHER), PERM_INITIATE | PERM_VOTE), (key(&gs), PERM_VOTE | PERM_EXECUTE)]);
    let url = devnet_chain(seen, ms, vec![], vec![]);
    let o = kova(&["score", MS, "--guard-program", GUARD, "--rpc", &url]);
    let s = out(&o);
    assert!(s.contains("가드      설치됨"), "{s}");
    // F4 (12-12): the guard requires time_lock 0, so S-TL0 is not a finding here any more
    assert!(!s.contains("] S-TL0  사전 서명"), "{s}");
    // score v2 (12-13): it is listed as closed by the guard, with no deduction
    assert!(s.contains("[가드가 막음] S-TL0"), "{s}");
    assert!(!s.contains("[-20점] S-TL0"), "{s}");
}

#[test]
fn install_refuses_a_dev_mode_guard_build_unless_kova_dev_is_set() {
    let dir = tmpdir("devbuild");
    let (kp, _) = keyfile(&dir, "k.json");
    let seen: Seen = Arc::default();
    let url = devnet_chain_bin(seen.clone(), vec![], vec![], vec![], b"ELF ... KOVA-DEV-BUILD: short waits ... KOVA-GUARD layout 3 (12-12)");
    let o = kova(&install_args(&kp, &url));
    assert_eq!(o.status.code(), Some(1), "{}", out(&o));
    assert!(out(&o).contains("개발 모드 빌드") && out(&o).contains("KOVA_DEV=1"), "{}", out(&o));
    let o = Command::new(env!("CARGO_BIN_EXE_kova")).args(install_args(&kp, &url)).env("KOVA_DEV", "1").env_remove("KOVA_SIGNING_RPC_URL").output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    assert!(out(&o).contains("개발 모드 빌드: 대기 단축"), "{}", out(&o));
    assert!(!methods(&seen).iter().any(|m| m == "sendTransaction"));
}

#[test]
fn install_refuses_a_guard_build_without_the_layout_3_marker() {
    // D5 (12-12): build D and earlier (or another program) would misread layout 3 instructions
    let dir = tmpdir("oldbuild");
    let (kp, _) = keyfile(&dir, "k.json");
    let seen: Seen = Arc::default();
    let url = devnet_chain_bin(seen.clone(), vec![], vec![], vec![], b"ELF production build D (no layout marker)");
    let o = kova(&install_args(&kp, &url));
    assert_eq!(o.status.code(), Some(1), "{}", out(&o));
    assert!(out(&o).contains("레이아웃 3(12-12)"), "{}", out(&o));
    assert!(!methods(&seen).iter().any(|m| m == "sendTransaction"));
}

#[test]
fn propose_inner_wraps_the_outer_proposal_in_one_inner_proposal() {
    // D3 (12-12): the outer customer member is an inner multisig vault (the board)
    let dir = tmpdir("inner");
    let (kp, me) = keyfile(&dir, "k.json");
    let seen: Seen = Arc::default();
    let inner = Keypair::new().pubkey().to_string();
    let inner_vault = pda(&[b"multisig", &key(&inner), b"vault", &[0]], SQUADS);
    let outer = multisig_bytes(5, &[(key(&inner_vault), PERM_INITIATE | PERM_VOTE), (key(OTHER), PERM_VOTE | PERM_EXECUTE)]);
    let inner_ms = multisig_bytes(2, &[(me.to_bytes(), PERM_INITIATE | PERM_VOTE), (key(OTHER2), PERM_VOTE | PERM_EXECUTE)]);
    let url = devnet_chain(seen.clone(), outer.clone(), vec![(inner.clone(), acc(SQUADS, &inner_ms))], vec![]);
    // without --inner the key is not an outer member: the error points to --inner
    let o = kova(&["propose", MS, "--keypair", &kp, "--to", OTHER, "--sol", "0.01", "--rpc", &url]);
    assert_eq!(o.status.code(), Some(1), "{}", out(&o));
    assert!(out(&o).contains("--inner"), "{}", out(&o));
    let o = kova(&["propose", MS, "--keypair", &kp, "--to", OTHER, "--sol", "0.01", "--inner", &inner, "--rpc", &url, "--yes"]);
    assert_eq!(o.status.code(), Some(0), "{}", out(&o));
    assert!(out(&o).contains("새 안건 #6") && out(&o).contains("감싸는 안건 #3"), "{}", out(&o));
    let raw = seen.lock().unwrap().iter().find(|(m, _)| m == "sendTransaction").map(|(_, p)| p[0].as_str().unwrap().to_string()).unwrap();
    let t: solana_transaction::Transaction = bincode::deserialize(&B64.decode(raw).unwrap()).unwrap();
    let keys: Vec<String> = t.message.account_keys.iter().map(|k| k.to_string()).collect();
    // the inner multisig gets vault_transaction_create, proposal_create(#3), approve
    assert_eq!(t.message.instructions.len(), 3);
    assert_eq!(keys[t.message.instructions[0].accounts[0] as usize], inner);
    assert_eq!(&t.message.instructions[1].data[8..16], &3u64.to_le_bytes());
    // the wrapped message names the outer multisig and is signed by the inner vault
    let msg = &t.message.instructions[0].data;
    assert!(msg.windows(32).any(|w| w == key(MS)), "outer multisig in the inner message");
    assert!(msg.windows(32).any(|w| w == key(&inner_vault)), "inner vault in the inner message");
    assert_eq!(t.signatures.len(), 1, "only the board member signs; the inner vault signs at inner execute");
}

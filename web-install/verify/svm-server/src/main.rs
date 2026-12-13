//! LiteSVM 체인을 JSON 줄 단위(stdin/stdout)로 열어 두는 시험용 서버.
//! web-install/verify/local-flow.mjs 가 화면과 같은 코드로 거래를 만들어 여기로 보낸다.
//! 프로그램: Squads v4 (fixtures/squads_v4.so), KOVA 가드 운영 바닥 빌드 (devnet에서 읽어 온 .so).
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use litesvm::LiteSVM;
use serde_json::{json, Value};
use solana_address::Address;
use solana_transaction::versioned::VersionedTransaction;
use std::io::{BufRead, Write};
use std::str::FromStr;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (squads_so, guard_so, pc_b64, guard_id) = (&a[1], &a[2], &a[3], &a[4]);
    let squads = Address::from_str("SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf").unwrap();
    let guard = Address::from_str(guard_id).unwrap();
    // 다섯째 인자 --ui: 화면 시험용. 서명 없는 시뮬레이션(지갑 팝업 전 점검)을 받으려고 서명, 블록 해시 검사를 끈다.
    let ui = a.get(5).map(|s| s == "--ui").unwrap_or(false);
    let mut svm = LiteSVM::new().with_sigverify(!ui).with_blockhash_check(!ui);
    svm.add_program_from_file(squads, squads_so).expect("squads .so");
    svm.add_program_from_file(guard, guard_so).expect("guard .so");
    let pc = B64.decode(std::fs::read_to_string(pc_b64).unwrap().trim()).unwrap();
    let (pc_key, _) = Address::find_program_address(&[b"multisig", b"program_config"], &squads);
    let lamports = svm.minimum_balance_for_rent_exemption(pc.len());
    svm.set_account(pc_key, solana_account::Account { lamports, data: pc, owner: squads, executable: false, rent_epoch: 0 }).unwrap();

    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        let req: Value = serde_json::from_str(&line).unwrap();
        let res = handle(&mut svm, &req);
        writeln!(out, "{}", res).unwrap();
        out.flush().unwrap();
    }
}

fn handle(svm: &mut LiteSVM, req: &Value) -> Value {
    let key = |k: &str| Address::from_str(req[k].as_str().unwrap()).unwrap();
    match req["op"].as_str().unwrap() {
        "blockhash" => json!({ "blockhash": svm.latest_blockhash().to_string() }),
        "airdrop" => {
            let r = svm.airdrop(&key("key"), req["lamports"].as_u64().unwrap());
            json!({ "ok": r.is_ok() })
        }
        "account" => match svm.get_account(&key("key")).filter(|a| a.lamports > 0) {
            Some(a) => json!({ "lamports": a.lamports, "owner": a.owner.to_string(), "data": B64.encode(&a.data), "executable": a.executable }),
            None => Value::Null,
        },
        "rent" => json!({ "lamports": svm.minimum_balance_for_rent_exemption(req["len"].as_u64().unwrap() as usize) }),
        "send" | "simulate" => {
            let bytes = B64.decode(req["tx"].as_str().unwrap()).unwrap();
            let tx: VersionedTransaction = match bincode::deserialize(&bytes) {
                Ok(t) => t,
                Err(e) => return json!({ "ok": false, "err": format!("decode: {e}"), "logs": [] }),
            };
            let sig = tx.signatures.first().map(|s| s.to_string()).unwrap_or_default();
            if req["op"] == "simulate" {
                return match svm.simulate_transaction(tx) {
                    Ok(m) => json!({ "ok": true, "logs": m.meta.logs, "sig": sig }),
                    Err(e) => json!({ "ok": false, "err": format!("{:?}", e.err), "logs": e.meta.logs, "sig": sig }),
                };
            }
            let r = svm.send_transaction(tx);
            svm.expire_blockhash();
            match r {
                Ok(m) => json!({ "ok": true, "logs": m.logs, "cu": m.compute_units_consumed, "sig": sig }),
                Err(e) => json!({ "ok": false, "err": format!("{:?}", e.err), "logs": e.meta.logs, "sig": sig }),
            }
        }
        op => json!({ "ok": false, "err": format!("unknown op {op}") }),
    }
}

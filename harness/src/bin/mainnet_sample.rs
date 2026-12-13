//! Verification V3b (2026-12-03): read real Squads v4 proposals on mainnet (read-only) and
//! run them through the guard's review-time rules (`classify_message` + `decide_vault`,
//! demo policy, no protocol registered). Nothing is signed or sent.
//!
//!   cargo run --release -p kova_harness --bin mainnet_sample -- <out.json> [multisigs] [per_multisig]
//!   cargo run --release -p kova_harness --bin mainnet_sample -- rejudge <in.json> <out.json>
//!
//! `rejudge` (12-03, after the lookup-table fix): re-reads the vault transactions of a saved
//! sample and their address lookup tables (read-only) and judges them again, resolving the
//! tables the way the guard now does on-chain.
//!
//! RPC: KOVA_MAINNET_RPC (default: public mainnet RPC). Calls are paced and retried on 429.
//! Sampling: recent Squads program signatures -> accounts touched -> Squads multisig accounts
//! -> the last `per_multisig` transaction indexes of each (VaultTransaction / ConfigTransaction
//! accounts that still exist, plus their Proposal status).

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use kova_rules::classify::{alt_addresses, classify_message, classify_resolved, foreign_signer, resolve_lookups, Action, Known};
use kova_rules::decide::{decide_vault, Policy, Verdict};
use kova_rules::squads::{ConfigTransaction, Multisig, Proposal, VaultTransaction, DISC_CONFIG_TX, DISC_MULTISIG, DISC_PROPOSAL, DISC_VAULT_TX};
use serde_json::{json, Value};
use solana_address::Address;
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;
use std::time::Duration;

const SQUADS: &str = "SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf";

struct Rpc {
    url: String,
    agent: ureq::Agent,
    calls: u32,
}

impl Rpc {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        let mut wait = 2000u64;
        for _ in 0..6 {
            std::thread::sleep(Duration::from_millis(350)); // pacing: under 3 requests per second
            self.calls += 1;
            match self.agent.post(&self.url).send_json(body.clone()) {
                Ok(r) => {
                    let v: Value = r.into_json().map_err(|e| e.to_string())?;
                    if let Some(e) = v.get("error") {
                        return Err(e.to_string());
                    }
                    return Ok(v["result"].clone());
                }
                Err(ureq::Error::Status(429, _)) => {
                    std::thread::sleep(Duration::from_millis(wait));
                    wait *= 2;
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        Err("429 after retries".into())
    }

    /// (key, owner, data) for up to 100 keys; missing accounts are left out
    fn multiple(&mut self, keys: &[String], slice: Option<(usize, usize)>) -> Result<Vec<(String, String, Vec<u8>)>, String> {
        let mut out = vec![];
        for chunk in keys.chunks(100) {
            let mut cfg = json!({"encoding": "base64", "commitment": "confirmed"});
            if let Some((o, l)) = slice {
                cfg["dataSlice"] = json!({"offset": o, "length": l});
            }
            let r = self.call("getMultipleAccounts", json!([chunk, cfg]))?;
            for (k, a) in chunk.iter().zip(r["value"].as_array().cloned().unwrap_or_default()) {
                if a.is_null() {
                    continue;
                }
                let data = B64.decode(a["data"][0].as_str().unwrap_or("")).unwrap_or_default();
                out.push((k.clone(), a["owner"].as_str().unwrap_or("").to_string(), data));
            }
        }
        Ok(out)
    }
}

fn known() -> Known {
    let k = |s: &str| Address::from_str(s).unwrap().to_bytes();
    Known {
        system: k("11111111111111111111111111111111"),
        stake: k("Stake11111111111111111111111111111111111111"),
        loader_upgradeable: k("BPFLoaderUpgradeab1e11111111111111111111111"),
        compute_budget: k("ComputeBudget111111111111111111111111111111"),
        squads: k(SQUADS),
        guard: k("74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX"),
        token: k("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
        token_2022: k("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"),
        ata: k("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"),
        protocols: vec![],
    }
}

fn pda(seeds: &[&[u8]]) -> String {
    Address::find_program_address(seeds, &Address::from_str(SQUADS).unwrap()).0.to_string()
}

fn verdict_name(v: &Verdict) -> (&'static str, String) {
    match v {
        Verdict::Allow => ("허용", String::new()),
        Verdict::Hold { reason, .. } => ("보류", format!("{reason:?}")),
        Verdict::Reject(r) => ("거부", format!("{r:?}")),
        Verdict::Unverifiable(r) => ("검증 불가", format!("{r:?}")),
    }
}

fn action_name(a: &Action) -> String {
    match a {
        Action::Benign => "Benign".into(),
        Action::Outflow { kind, .. } => format!("Outflow({kind:?})"),
        Action::TokenOutflow { .. } => "TokenOutflow".into(),
        Action::TokenBurn { .. } => "TokenBurn".into(),
        Action::TokenAuth { kind, .. } => format!("TokenAuth({kind:?})"),
        Action::ProtocolWithdrawUnknown { .. } => "ProtocolWithdrawUnknown".into(),
        Action::Auth { kind, .. } => format!("Auth({kind:?})"),
        Action::OwnerChange { .. } => "OwnerChange".into(),
        Action::CallsGuard => "CallsGuard".into(),
        Action::CallsSquads => "CallsSquads".into(),
        Action::Unknown { why, .. } => format!("Unknown({why:?})"),
    }
}

const ALT_PROGRAM: &str = "AddressLookupTab1e1111111111111111111111111";

fn rejudge(rpc: &mut Rpc, inp: &str, out_path: &str) {
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(inp).expect("read sample")).expect("sample json");
    let policy = Policy::demo();
    let kn = known();
    let rows: Vec<Value> = saved["proposals"].as_array().cloned().unwrap_or_default().into_iter().filter(|r| r["kind"] == "vault" && r["verdict"].is_string()).collect();
    let tx_keys: Vec<String> = rows
        .iter()
        .map(|r| {
            let msb = Address::from_str(r["multisig"].as_str().unwrap()).unwrap().to_bytes();
            pda(&[b"multisig", &msb, b"transaction", &r["index"].as_u64().unwrap().to_le_bytes()])
        })
        .collect();
    let txs: BTreeMap<String, Vec<u8>> = rpc.multiple(&tx_keys, None).expect("transactions").into_iter().filter(|(_, o, _)| o == SQUADS).map(|(k, _, d)| (k, d)).collect();
    let parsed: Vec<Option<VaultTransaction>> = tx_keys.iter().map(|k| txs.get(k).and_then(|d| VaultTransaction::parse(d).ok())).collect();
    let mut tables: BTreeSet<String> = BTreeSet::new();
    for vt in parsed.iter().flatten() {
        for l in &vt.message.address_table_lookups {
            tables.insert(Address::new_from_array(l.account_key).to_string());
        }
    }
    let tables: Vec<String> = tables.into_iter().collect();
    let alt: BTreeMap<String, (String, Vec<u8>)> = rpc.multiple(&tables, None).expect("tables").into_iter().map(|(k, o, d)| (k, (o, d))).collect();
    let mut out_rows = vec![];
    for ((r, vt), key) in rows.iter().zip(&parsed).zip(&tx_keys) {
        let mut row = json!({
            "multisig": r["multisig"], "index": r["index"], "status": r["status"],
            "before_verdict": r["verdict"], "before_reason": r["reason"], "alt": r["alt"],
        });
        let Some(vt) = vt else {
            row["after_verdict"] = json!(null);
            row["note"] = json!(if txs.contains_key(key) { "transaction account unparseable" } else { "transaction account gone (closed since the sample)" });
            out_rows.push(row);
            continue;
        };
        let (acts, table_note) = if vt.message.address_table_lookups.is_empty() {
            (classify_message(&vt.message, &kn), None)
        } else {
            let mut lists = vec![];
            let mut missing = None;
            for l in &vt.message.address_table_lookups {
                let k = Address::new_from_array(l.account_key).to_string();
                match alt.get(&k).filter(|(o, _)| o == ALT_PROGRAM).and_then(|(_, d)| alt_addresses(d)) {
                    Some(t) => lists.push(t),
                    None => {
                        missing = Some(format!("table {k} missing or not a table"));
                        break;
                    }
                }
            }
            match (missing, resolve_lookups(&vt.message, &lists)) {
                (Some(m), _) => (None, Some(m)),
                (None, None) => (None, Some("index past the end of a table".to_string())),
                (None, Some(loaded)) => (Some(classify_resolved(&vt.message, &loaded, &kn)), Some(format!("{} key(s) loaded from {} table(s)", loaded.len(), lists.len()))),
            }
        };
        let dec = decide_vault(acts.as_deref(), &policy);
        // the guard's signer check (reason 27, V1b B-L3): message signers must be the vault PDA
        // or a Squads ephemeral signer PDA of this transaction
        let sq = Address::from_str(SQUADS).unwrap();
        let msb = Address::from_str(r["multisig"].as_str().unwrap()).unwrap();
        let txk = Address::from_str(key).unwrap();
        let mut allowed = vec![];
        if let Ok(v) = Address::create_program_address(&[b"multisig", msb.as_ref(), b"vault", &[vt.vault_index], &[vt.vault_bump]], &sq) {
            allowed.push(v.to_bytes());
        }
        for (i, b) in vt.ephemeral_signer_bumps.iter().enumerate() {
            if let Ok(e) = Address::create_program_address(&[b"multisig", txk.as_ref(), b"ephemeral_signer", &[i as u8], &[*b]], &sq) {
                allowed.push(e.to_bytes());
            }
        }
        let foreign = foreign_signer(&vt.message, &allowed);
        row["signers"] = json!(vt.message.num_signers);
        row["foreign_signer"] = json!(foreign.map(|k| Address::new_from_array(k).to_string()));
        let dec_verdict = if dec.verdict.approves() && foreign.is_some() { Verdict::Reject(kova_rules::decide::Reason::ForeignSigner) } else { dec.verdict };
        let (verdict, reason) = verdict_name(&dec_verdict);
        let unknown_programs: Vec<String> = acts
            .as_ref()
            .map(|a| a.iter().filter_map(|x| if let Action::Unknown { program, .. } = x { Some(Address::new_from_array(*program).to_string()) } else { None }).collect())
            .unwrap_or_default();
        row["after_verdict"] = json!(verdict);
        row["after_reason"] = json!(reason);
        row["actions"] = json!(acts.as_ref().map(|a| a.iter().map(action_name).collect::<Vec<_>>()));
        row["unknown_programs"] = json!(unknown_programs);
        row["outflow_lamports"] = json!(dec.outflow_total);
        row["needs_proof_at_execute"] = json!(dec.outflow_total > policy.proof_threshold);
        if let Some(n) = table_note {
            row["tables"] = json!(n);
        }
        out_rows.push(row);
    }
    let out = json!({
        "note": "re-judged read-only: same rules and Policy::demo() as the sample, lookup tables resolved from their current mainnet state, plus the guard's message signer check (reason 27)",
        "source": inp, "rpc_calls": rpc.calls, "tables_read": tables.len(), "proposals": out_rows,
    });
    std::fs::write(out_path, serde_json::to_string_pretty(&out).unwrap()).unwrap();
    println!("wrote {out_path}: vault proposals {}, tables {}, rpc calls {}", out["proposals"].as_array().unwrap().len(), tables.len(), rpc.calls);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("rejudge") {
        let url = std::env::var("KOVA_MAINNET_RPC").unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".into());
        let mut rpc = Rpc { url, agent: ureq::AgentBuilder::new().timeout(Duration::from_secs(60)).user_agent("kova-sample/0.1").build(), calls: 0 };
        rejudge(&mut rpc, &args[1], &args[2]);
        return;
    }
    let out_path = args.first().cloned().unwrap_or_else(|| "mainnet_sample.json".into());
    let want_ms: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(40);
    let per_ms: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
    let url = std::env::var("KOVA_MAINNET_RPC").unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".into());
    let mut rpc = Rpc { url, agent: ureq::AgentBuilder::new().timeout(Duration::from_secs(60)).user_agent("kova-sample/0.1").build(), calls: 0 };
    let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();

    // 1. recent Squads signatures
    let sigs = rpc.call("getSignaturesForAddress", json!([SQUADS, {"limit": 1000, "commitment": "confirmed"}])).expect("signatures");
    let sigs: Vec<String> = sigs.as_array().unwrap().iter().filter(|s| s["err"].is_null()).filter_map(|s| s["signature"].as_str().map(String::from)).collect();
    eprintln!("signatures: {}", sigs.len());

    // 2. multisig accounts touched by those transactions
    let mut multisigs: BTreeSet<String> = BTreeSet::new();
    let mut seen_keys: BTreeSet<String> = BTreeSet::new();
    let mut tx_read = 0;
    for sig in &sigs {
        if multisigs.len() >= want_ms || tx_read >= 400 {
            break;
        }
        tx_read += 1;
        let Ok(tx) = rpc.call("getTransaction", json!([sig, {"encoding": "json", "maxSupportedTransactionVersion": 0, "commitment": "confirmed"}])) else { continue };
        let mut keys: Vec<String> = tx["transaction"]["message"]["accountKeys"].as_array().cloned().unwrap_or_default().iter().filter_map(|k| k.as_str().map(String::from)).collect();
        for side in ["writable", "readonly"] {
            keys.extend(tx["meta"]["loadedAddresses"][side].as_array().cloned().unwrap_or_default().iter().filter_map(|k| k.as_str().map(String::from)));
        }
        let fresh: Vec<String> = keys.into_iter().filter(|k| seen_keys.insert(k.clone())).collect();
        if fresh.is_empty() {
            continue;
        }
        if let Ok(accs) = rpc.multiple(&fresh, Some((0, 8))) {
            for (k, owner, d) in accs {
                if owner == SQUADS && d.len() == 8 && d[..] == DISC_MULTISIG[..] {
                    multisigs.insert(k);
                }
            }
        }
        eprintln!("tx {tx_read}: multisigs {}", multisigs.len());
    }

    // 3. last transactions of each multisig, judged with the guard's review rules
    let policy = Policy::demo();
    let kn = known();
    let mut rows = vec![];
    let mut ms_rows = vec![];
    for ms_key in &multisigs {
        let Ok(accs) = rpc.multiple(&[ms_key.clone()], None) else { continue };
        let Some((_, _, data)) = accs.into_iter().next() else { continue };
        let Ok(ms) = Multisig::parse(&data) else { continue };
        ms_rows.push(json!({
            "multisig": ms_key, "threshold": ms.threshold, "members": ms.members.len(), "voters": ms.voters(),
            "time_lock": ms.time_lock, "autonomous": ms.is_autonomous(), "transaction_index": ms.transaction_index,
        }));
        let msb = Address::from_str(ms_key).unwrap().to_bytes();
        let hi = ms.transaction_index;
        let lo = hi.saturating_sub(per_ms - 1).max(1);
        let mut keys = vec![];
        for i in lo..=hi {
            keys.push(pda(&[b"multisig", &msb, b"transaction", &i.to_le_bytes()]));
            keys.push(pda(&[b"multisig", &msb, b"transaction", &i.to_le_bytes(), b"proposal"]));
        }
        let Ok(accs) = rpc.multiple(&keys, None) else { continue };
        let by_key: BTreeMap<String, Vec<u8>> = accs.into_iter().filter(|(_, o, _)| o == SQUADS).map(|(k, _, d)| (k, d)).collect();
        for (n, i) in (lo..=hi).enumerate() {
            let tx_key = &keys[2 * n];
            let prop_key = &keys[2 * n + 1];
            let status = by_key.get(prop_key).filter(|d| d.len() >= 8 && d[..8] == DISC_PROPOSAL[..]).and_then(|d| Proposal::parse(d).ok()).map(|p| format!("{:?}", p.status).split('(').next().unwrap_or("").to_string());
            let Some(d) = by_key.get(tx_key) else { continue };
            if d.len() < 8 {
                continue;
            }
            if d[..8] == DISC_VAULT_TX[..] {
                let Ok(vt) = VaultTransaction::parse(d) else {
                    rows.push(json!({"multisig": ms_key, "index": i, "kind": "vault", "parse": "fail", "status": status}));
                    continue;
                };
                let acts = classify_message(&vt.message, &kn);
                let dec = decide_vault(acts.as_deref(), &policy);
                let (verdict, reason) = verdict_name(&dec.verdict);
                let unknown_programs: Vec<String> = acts
                    .as_ref()
                    .map(|a| a.iter().filter_map(|x| if let Action::Unknown { program, .. } = x { Some(Address::new_from_array(*program).to_string()) } else { None }).collect())
                    .unwrap_or_default();
                rows.push(json!({
                    "multisig": ms_key, "index": i, "kind": "vault", "status": status,
                    "verdict": verdict, "reason": reason,
                    "alt": !vt.message.address_table_lookups.is_empty(),
                    "instructions": vt.message.instructions.len(),
                    "actions": acts.as_ref().map(|a| a.iter().map(action_name).collect::<Vec<_>>()),
                    "unknown_programs": unknown_programs,
                    "outflow_lamports": dec.outflow_total,
                    "needs_proof_at_execute": dec.outflow_total > policy.proof_threshold,
                }));
            } else if d[..8] == DISC_CONFIG_TX[..] {
                let actions = ConfigTransaction::parse(d).map(|c| c.actions.iter().map(|a| format!("{a:?}").split(['(', ' ', '{']).next().unwrap_or("").to_string()).collect::<Vec<_>>()).ok();
                rows.push(json!({"multisig": ms_key, "index": i, "kind": "config", "status": status, "config_actions": actions}));
            } else {
                rows.push(json!({"multisig": ms_key, "index": i, "kind": "other", "status": status}));
            }
        }
        eprintln!("{ms_key}: index {hi}, rows {}", rows.len());
    }

    let out = json!({
        "note": "read-only mainnet sample; review-time rules (classify_message + decide_vault), Policy::demo(), no registered protocols",
        "started_unix": started, "rpc_calls": rpc.calls, "signatures": sigs.len(), "transactions_read": tx_read,
        "multisigs": ms_rows, "proposals": rows,
    });
    std::fs::write(&out_path, serde_json::to_string_pretty(&out).unwrap()).unwrap();
    println!("wrote {out_path}: multisigs {}, transactions {}, rpc calls {}", multisigs.len(), out["proposals"].as_array().unwrap().len(), rpc.calls);
}

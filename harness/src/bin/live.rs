//! KOVA live runner — every scene the web page and docs claim, built only from real
//! Squads v4 instructions (multisig_create_v2, vault/config_transaction_create,
//! proposal_create, proposal_approve, …). No account is written by hand, so the same
//! script runs on a real cluster.
//!
//!   cargo run -p kova_harness --bin live -- local                 # LiteSVM, clock warped
//!   cargo run -p kova_harness --bin live -- devnet                # phase 1 on devnet
//!   cargo run -p kova_harness --bin live -- devnet-exit           # phase 2 (≥ 24 h later)
//!
//! Development mode (short waits: delay floor 10 s, exit floor 120 s): build the guard with
//! `cargo build-sbf --features dev` and run with `KOVA_DEV=1`. The runner refuses a mode /
//! binary mismatch, and dev reports go to `docs/research/07-live-dev-*.md`, titled
//! "개발 모드(대기 단축)". Production floors (60 s / 24 h) are unchanged.
//!
//! devnet needs `.keys/devnet-payer.json` funded with devnet SOL and the guard program
//! deployed at 74kJ…voX. State between phases lives in `.keys/devnet-state.json`.
//! A markdown report with explorer links is written to `docs/research/`.

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use kova_rules::borsh::Writer;
use kova_rules::squads::*;
use serde_json::{json, Value};
use solana_address::Address;
use solana_hash::Hash;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_transaction::Transaction;
use std::str::FromStr;
use std::time::{Duration, Instant};

const SQUADS: Address = Address::from_str_const("SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf");
const GUARD_MAIN: Address = Address::from_str_const("74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX");
/// Second devnet program: production-floor build (`--features prod-id`), verification V4.
const GUARD_PROD: Address = Address::from_str_const("AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ");
fn prod_id() -> bool {
    std::env::var("KOVA_PROD_ID").map(|v| v == "1").unwrap_or(false)
}
fn guard() -> Address {
    if prod_id() { GUARD_PROD } else { GUARD_MAIN }
}
fn state_path() -> &'static str {
    if prod_id() { ".keys/devnet-state-prod.json" } else { ".keys/devnet-state.json" }
}
const SYSTEM: Address = Address::from_str_const("11111111111111111111111111111111");
const STAKE: Address = Address::from_str_const("Stake11111111111111111111111111111111111111");
const LOADER_V3: Address = Address::from_str_const("BPFLoaderUpgradeab1e11111111111111111111111");
const ED25519: Address = Address::from_str_const("Ed25519SigVerify111111111111111111111111111");
const IX_SYSVAR: Address = Address::from_str_const("Sysvar1nstructions1111111111111111111111111");
const CLOCK_SYSVAR: Address = Address::from_str_const("SysvarC1ock11111111111111111111111111111111");
const TOKEN: Address = Address::from_str_const("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const ATA: Address = Address::from_str_const("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const RENT_SYSVAR: Address = Address::from_str_const("SysvarRent111111111111111111111111111111111");
const SOL: u64 = 1_000_000_000;
const MSOL: u64 = SOL / 1000; // 0.001 SOL

// devnet-sized policy: proof above 0.2 SOL, 0.5 SOL / h, 0.15 SOL / h to unseen destinations
const P_PROOF: u64 = 200 * MSOL;
const P_CAP: u64 = 500 * MSOL;
const P_NEW_DEST: u64 = 150 * MSOL;

// ---------------------------------------------------------------- build mode

/// Development mode (short waits): `KOVA_DEV=1`, against a guard built with `--features dev`.
/// Production floors stay 60 s / 24 h; dev floors are 10 s / 120 s (kova_rules::decide::DEV_FLOORS).
fn dev() -> bool {
    std::env::var("KOVA_DEV").map(|v| v == "1").unwrap_or(false)
}
fn floors() -> kova_rules::decide::Floors {
    if dev() { kova_rules::decide::DEV_FLOORS } else { kova_rules::decide::FLOORS }
}
fn p_delay() -> i64 {
    floors().delay_secs
}
fn p_exit() -> i64 {
    floors().exit_delay_secs
}
const DEV_MARKER: &[u8] = b"KOVA-DEV-BUILD";
fn has_dev_marker(bin: &[u8]) -> bool {
    bin.windows(DEV_MARKER.len()).any(|w| w == DEV_MARKER)
}
/// The guard binary must match the mode: a dev run needs the dev build, a normal run the production build.
fn check_build(bin: &[u8], source: &str) {
    let is_dev = has_dev_marker(bin);
    println!("guard build at {source}: {}", if is_dev { "DEV (short waits)" } else { "production floors" });
    if is_dev != dev() {
        eprintln!("guard build and run mode differ: binary is {}, KOVA_DEV={}. Rebuild or set KOVA_DEV to match.", if is_dev { "dev" } else { "production" }, if dev() { "1" } else { "unset" });
        std::process::exit(4);
    }
}
/// Deployed guard bytes on a cluster: program account -> programdata account (upgradeable loader v3).
fn deployed_guard(chain: &mut dyn Chain) -> Vec<u8> {
    let (_, prog) = chain.account(&guard()).expect("guard program account");
    let pd = Address::new_from_array(prog[4..36].try_into().unwrap());
    chain.account(&pd).expect("guard programdata account").1
}

// ---------------------------------------------------------------- helpers

fn anchor_disc(name: &str) -> [u8; 8] {
    let h = solana_sha256_hasher::hash(format!("global:{name}").as_bytes()).to_bytes();
    h[..8].try_into().unwrap()
}
fn pda(seeds: &[&[u8]], program: &Address) -> Address {
    Address::find_program_address(seeds, program).0
}
fn sol(l: u64) -> String {
    format!("{:.3} SOL", l as f64 / SOL as f64)
}

// ---------------------------------------------------------------- chain backends

struct TxOut {
    ok: bool,
    err: String,
    logs: Vec<String>,
    cu: u64,
    sig: String,
}

trait Chain {
    fn name(&self) -> &'static str;
    fn blockhash(&mut self) -> Hash;
    fn submit(&mut self, tx: Transaction) -> TxOut;
    fn account(&mut self, k: &Address) -> Option<(u64, Vec<u8>)>;
    fn rent(&mut self, len: usize) -> u64;
    fn now(&mut self) -> i64;
    fn wait(&mut self, secs: i64);
    fn has_ed25519(&self) -> bool;
    fn explorer(&self, _sig: &str) -> Option<String> {
        None
    }
}

struct Local {
    svm: litesvm::LiteSVM,
}

impl Chain for Local {
    fn name(&self) -> &'static str {
        "local LiteSVM"
    }
    fn blockhash(&mut self) -> Hash {
        self.svm.latest_blockhash()
    }
    fn submit(&mut self, tx: Transaction) -> TxOut {
        let sig = tx.signatures[0].to_string();
        let r = self.svm.send_transaction(tx);
        self.svm.expire_blockhash();
        match r {
            Ok(m) => TxOut { ok: true, err: String::new(), logs: m.logs, cu: m.compute_units_consumed, sig },
            Err(e) => TxOut { ok: false, err: format!("{:?}", e.err), logs: e.meta.logs, cu: e.meta.compute_units_consumed, sig },
        }
    }
    fn account(&mut self, k: &Address) -> Option<(u64, Vec<u8>)> {
        self.svm.get_account(k).filter(|a| a.lamports > 0).map(|a| (a.lamports, a.data))
    }
    fn rent(&mut self, len: usize) -> u64 {
        self.svm.minimum_balance_for_rent_exemption(len)
    }
    fn now(&mut self) -> i64 {
        self.svm.get_sysvar::<solana_clock::Clock>().unix_timestamp
    }
    fn wait(&mut self, secs: i64) {
        let mut c: solana_clock::Clock = self.svm.get_sysvar();
        c.unix_timestamp += secs;
        c.slot += (secs as u64) * 3;
        self.svm.set_sysvar(&c);
    }
    fn has_ed25519(&self) -> bool {
        false // litesvm "precompiles" feature needs OpenSSL on this machine
    }
}

struct Rpc {
    url: String,
    agent: ureq::Agent,
}

impl Rpc {
    fn call(&self, method: &str, params: Value) -> Result<Value, Value> {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        let mut backoff = 1500;
        for _ in 0..6 {
            match self.agent.post(&self.url).send_json(body.clone()) {
                Ok(r) => {
                    let v: Value = r.into_json().map_err(|e| json!(e.to_string()))?;
                    return match v.get("error") {
                        Some(e) => Err(e.clone()),
                        None => Ok(v["result"].clone()),
                    };
                }
                Err(ureq::Error::Status(429, _)) | Err(ureq::Error::Transport(_)) => {
                    std::thread::sleep(Duration::from_millis(backoff));
                    backoff *= 2;
                }
                Err(e) => return Err(json!(e.to_string())),
            }
        }
        Err(json!("rpc retries exhausted"))
    }
}

impl Chain for Rpc {
    fn name(&self) -> &'static str {
        "devnet"
    }
    fn blockhash(&mut self) -> Hash {
        let v = self.call("getLatestBlockhash", json!([{"commitment": "confirmed"}])).expect("blockhash");
        Hash::from_str(v["value"]["blockhash"].as_str().unwrap()).unwrap()
    }
    fn submit(&mut self, tx: Transaction) -> TxOut {
        let sig = tx.signatures[0].to_string();
        let raw = B64.encode(bincode::serialize(&tx).unwrap());
        // skipPreflight: expected failures land on chain too, so every step has a signature
        if let Err(e) = self.call("sendTransaction", json!([raw, {"encoding": "base64", "skipPreflight": true, "maxRetries": 5}])) {
            return TxOut { ok: false, err: format!("send: {e}"), logs: vec![], cu: 0, sig };
        }
        let start = Instant::now();
        loop {
            std::thread::sleep(Duration::from_millis(1200));
            if let Ok(v) = self.call("getTransaction", json!([sig, {"encoding": "json", "commitment": "confirmed", "maxSupportedTransactionVersion": 0}])) {
                if !v.is_null() {
                    let meta = &v["meta"];
                    let logs = meta["logMessages"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
                    let cu = meta["computeUnitsConsumed"].as_u64().unwrap_or(0);
                    let ok = meta["err"].is_null();
                    return TxOut { ok, err: if ok { String::new() } else { meta["err"].to_string() }, logs, cu, sig };
                }
            }
            if start.elapsed() > Duration::from_secs(90) {
                return TxOut { ok: false, err: "not confirmed within 90 s (expired?)".into(), logs: vec![], cu: 0, sig };
            }
        }
    }
    fn account(&mut self, k: &Address) -> Option<(u64, Vec<u8>)> {
        let v = self.call("getAccountInfo", json!([k.to_string(), {"encoding": "base64", "commitment": "confirmed"}])).ok()?;
        let a = &v["value"];
        if a.is_null() {
            return None;
        }
        Some((a["lamports"].as_u64()?, B64.decode(a["data"][0].as_str()?).ok()?))
    }
    fn rent(&mut self, len: usize) -> u64 {
        self.call("getMinimumBalanceForRentExemption", json!([len])).unwrap().as_u64().unwrap()
    }
    fn now(&mut self) -> i64 {
        let slot = self.call("getSlot", json!([{"commitment": "confirmed"}])).unwrap();
        self.call("getBlockTime", json!([slot])).ok().and_then(|v| v.as_i64()).unwrap_or(0)
    }
    fn wait(&mut self, secs: i64) {
        println!("         (waiting {secs} s of real time)");
        std::thread::sleep(Duration::from_secs(secs as u64));
    }
    fn has_ed25519(&self) -> bool {
        true
    }
    fn explorer(&self, sig: &str) -> Option<String> {
        Some(format!("https://explorer.solana.com/tx/{sig}?cluster=devnet"))
    }
}

// ---------------------------------------------------------------- report

#[derive(Clone, Copy)]
enum Expect {
    Ok,
    /// transaction must fail with this text in the error
    Fail(&'static str),
    /// transaction must succeed and print this in the logs (guard "blocked" path)
    Log(&'static str),
}

struct Step {
    scene: String,
    label: String,
    pass: bool,
    detail: String,
    cu: u64,
    link: Option<String>,
}

struct Run<'a> {
    chain: &'a mut dyn Chain,
    payer: Keypair,
    steps: Vec<Step>,
    scene: String,
    notes: Vec<String>,
}

impl<'a> Run<'a> {
    fn scene(&mut self, s: &str) {
        println!("== {s} ==");
        self.scene = s.to_string();
    }
    fn note(&mut self, s: String) {
        println!("  · {s}");
        self.notes.push(format!("[{}] {s}", self.scene));
    }
    fn tx(&mut self, ixs: &[Instruction], extra: &[&Keypair]) -> Transaction {
        let bh = self.chain.blockhash();
        let mut signers: Vec<&Keypair> = vec![&self.payer];
        signers.extend_from_slice(extra);
        Transaction::new(&signers, Message::new(ixs, Some(&self.payer.pubkey())), bh)
    }
    fn send(&mut self, label: &str, ixs: &[Instruction], extra: &[&Keypair], expect: Expect) -> bool {
        let tx = self.tx(ixs, extra);
        self.submit(label, tx, expect)
    }
    fn submit(&mut self, label: &str, tx: Transaction, expect: Expect) -> bool {
        let out = self.chain.submit(tx);
        let pass = match expect {
            // a guard "execute blocked" also lands Ok: an Ok step must not be one (12-03)
            Expect::Ok => out.ok && !out.logs.iter().any(|l| l.contains("execute blocked")),
            Expect::Fail(code) => !out.ok && (out.err.contains(code) || out.logs.iter().any(|l| l.contains(code))),
            Expect::Log(text) => out.ok && out.logs.iter().any(|l| l.contains(text)),
        };
        let detail = if out.ok {
            out.logs.iter().filter(|l| l.contains("kova:")).map(|l| l.replace("Program log: ", "")).collect::<Vec<_>>().join("; ")
        } else {
            let last = out.logs.iter().rev().find(|l| l.contains("Error Message") || l.contains("failed")).cloned().unwrap_or_default();
            format!("{} {}", out.err, last.replace("Program log: ", ""))
        };
        let mark = if pass { "PASS" } else { "FAIL" };
        println!("  [{mark}] {label} — {} CU {}", out.cu, if detail.is_empty() { String::new() } else { format!("({detail})") });
        if !pass {
            for l in out.logs.iter().rev().take(6).rev() {
                println!("         {l}");
            }
        }
        let link = self.chain.explorer(&out.sig);
        self.steps.push(Step { scene: self.scene.clone(), label: label.into(), pass, detail, cu: out.cu, link });
        pass
    }
    fn check(&mut self, label: &str, pass: bool, detail: String) {
        println!("  [{}] {label} — {detail}", if pass { "PASS" } else { "FAIL" });
        self.steps.push(Step { scene: self.scene.clone(), label: label.into(), pass, detail, cu: 0, link: None });
    }
    fn balance(&mut self, k: &Address) -> u64 {
        self.chain.account(k).map(|a| a.0).unwrap_or(0)
    }
}

// ---------------------------------------------------------------- Squads + guard instruction builders

#[derive(Clone)]
struct Outer {
    ms: Address,
    vault: Address,
    guard_signer: Address,
    config: Address,
}

impl Outer {
    fn new(create_key: &Address) -> Self {
        let ms = pda(&[b"multisig", b"multisig", create_key.as_ref()], &SQUADS);
        Outer {
            ms,
            vault: pda(&[b"multisig", ms.as_ref(), b"vault", &[0]], &SQUADS),
            guard_signer: pda(&[b"signer", ms.as_ref()], &guard()),
            config: pda(&[b"guard", ms.as_ref()], &guard()),
        }
    }
    fn tx(&self, i: u64) -> Address {
        pda(&[b"multisig", self.ms.as_ref(), b"transaction", &i.to_le_bytes()], &SQUADS)
    }
    fn proposal(&self, i: u64) -> Address {
        pda(&[b"multisig", self.ms.as_ref(), b"transaction", &i.to_le_bytes(), b"proposal"], &SQUADS)
    }
    fn record(&self, i: u64) -> Address {
        pda(&[b"review", self.config.as_ref(), &i.to_le_bytes()], &guard())
    }
}

fn multisig_create_ix(creator: &Address, create_key: &Address, ms: &Address, treasury: &Address, threshold: u16, time_lock: u32, members: &[(Address, u8)]) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("multisig_create_v2")).u8(0).u16(threshold).u32(members.len() as u32);
    for (k, m) in members {
        w.bytes(k.as_ref()).u8(*m);
    }
    w.u32(time_lock).u8(0).u8(0);
    let program_config = pda(&[b"multisig", b"program_config"], &SQUADS);
    Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new_readonly(program_config, false),
            AccountMeta::new(*treasury, false),
            AccountMeta::new(*ms, false),
            AccountMeta::new_readonly(*create_key, true),
            AccountMeta::new(*creator, true),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: w.0,
    }
}

/// Compile instructions signed by `vault` into a Squads TransactionMessage.
/// Returns (message bytes, the execute-time remaining accounts in message key order).
fn compile_vault_message(vault: &Address, ixs: &[Instruction]) -> (Vec<u8>, Vec<AccountMeta>) {
    let mut writable: Vec<Address> = vec![];
    let mut readonly: Vec<Address> = vec![];
    let mut add = |k: Address, w: bool| {
        if k == *vault {
            return;
        }
        if w {
            readonly.retain(|x| *x != k);
            if !writable.contains(&k) {
                writable.push(k);
            }
        } else if !writable.contains(&k) && !readonly.contains(&k) {
            readonly.push(k);
        }
    };
    for ix in ixs {
        for a in &ix.accounts {
            add(a.pubkey, a.is_writable);
        }
        add(ix.program_id, false);
    }
    let mut keys = vec![*vault];
    keys.extend(writable.iter().copied());
    keys.extend(readonly.iter().copied());
    let idx = |k: &Address| keys.iter().position(|x| x == k).unwrap() as u8;
    let mut m: Vec<u8> = vec![1, 1, writable.len() as u8, keys.len() as u8];
    for k in &keys {
        m.extend_from_slice(k.as_ref());
    }
    m.push(ixs.len() as u8);
    for ix in ixs {
        m.push(idx(&ix.program_id));
        m.push(ix.accounts.len() as u8);
        for a in &ix.accounts {
            m.push(idx(&a.pubkey));
        }
        m.extend_from_slice(&(ix.data.len() as u16).to_le_bytes());
        m.extend_from_slice(&ix.data);
    }
    m.push(0); // no address lookup tables
    let metas = keys
        .iter()
        .enumerate()
        .map(|(i, k)| if i == 0 || i <= writable.len() { AccountMeta::new(*k, false) } else { AccountMeta::new_readonly(*k, false) })
        .collect();
    (m, metas)
}

fn vault_tx_create_ix(o: &Outer, index: u64, creator: &Address, rent_payer: &Address, message: &[u8]) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("vault_transaction_create")).u8(0).u8(0).vec_u8(message).u8(0);
    Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new(o.ms, false),
            AccountMeta::new(o.tx(index), false),
            AccountMeta::new_readonly(*creator, true),
            AccountMeta::new(*rent_payer, true),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: w.0,
    }
}

fn config_tx_create_ix(o: &Outer, index: u64, creator: &Address, rent_payer: &Address, actions: &[ConfigAction]) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("config_transaction_create")).u32(actions.len() as u32);
    for a in actions {
        match a {
            ConfigAction::AddMember(m) => { w.u8(0).bytes(&m.key).u8(m.mask); }
            ConfigAction::RemoveMember(k) => { w.u8(1).bytes(k); }
            ConfigAction::ChangeThreshold(t) => { w.u8(2).u16(*t); }
            ConfigAction::SetTimeLock(t) => { w.u8(3).u32(*t); }
            ConfigAction::SetRentCollector(k) => {
                w.u8(6);
                match k {
                    Some(k) => { w.u8(1).bytes(k); }
                    None => { w.u8(0); }
                }
            }
            ConfigAction::AddSpendingLimit { amount, mint, .. } => {
                // create_key, vault_index 0, mint, amount, period OneTime, members [creator], destinations []
                w.u8(4).bytes(Address::new_unique().as_ref()).u8(0).bytes(mint).u64(*amount).u8(0).u32(1).bytes(creator.as_ref()).u32(0);
            }
            _ => unimplemented!(),
        }
    }
    w.u8(0); // memo None
    Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new(o.ms, false),
            AccountMeta::new(o.tx(index), false),
            AccountMeta::new_readonly(*creator, true),
            AccountMeta::new(*rent_payer, true),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: w.0,
    }
}

fn proposal_create_ix(o: &Outer, index: u64, creator: &Address, rent_payer: &Address) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("proposal_create")).u64(index).u8(0);
    Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new(o.proposal(index), false),
            AccountMeta::new_readonly(*creator, true),
            AccountMeta::new(*rent_payer, true),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: w.0,
    }
}

fn approve_ix(o: &Outer, member: &Address, index: u64) -> Instruction {
    let mut data = IX_PROPOSAL_APPROVE.to_vec();
    data.push(0);
    Instruction {
        program_id: SQUADS,
        accounts: vec![AccountMeta::new_readonly(o.ms, false), AccountMeta::new(*member, true), AccountMeta::new(o.proposal(index), false)],
        data,
    }
}

fn direct_execute_ix(o: &Outer, member: &Address, index: u64, pass: &[AccountMeta]) -> Instruction {
    let mut accounts = vec![
        AccountMeta::new_readonly(o.ms, false),
        AccountMeta::new(o.proposal(index), false),
        AccountMeta::new_readonly(o.tx(index), false),
        AccountMeta::new_readonly(*member, true),
    ];
    accounts.extend_from_slice(pass);
    Instruction { program_id: SQUADS, accounts, data: IX_VAULT_TX_EXECUTE.to_vec() }
}

#[derive(Clone, Copy)]
struct PolicyV {
    auth_delay: bool,
    m_proof: u8,
    m_cap: u8,
    delay: i64,
    cap: u64,
    exit: i64,
    m_token: u8,
    m_config: u8,
    /// M-AUTH response 2 = registered rotation only (12-04); overrides `auth_delay`
    rr: bool,
}

impl PolicyV {
    fn base() -> Self {
        PolicyV { auth_delay: false, m_proof: 2, m_cap: 2, delay: p_delay(), cap: P_CAP, exit: p_exit(), m_token: 2, m_config: 2, rr: false }
    }
}

fn policy_bytes(w: &mut Writer, p: &PolicyV) {
    // modes: auth, auth_response, owner, config, proof, cap
    w.u8(2).u8(if p.rr { 2 } else if p.auth_delay { 1 } else { 0 }).u8(2).u8(p.m_config).u8(p.m_proof).u8(p.m_cap);
    w.i64(p.delay).i64(p.exit).u32(0).u64(P_PROOF).i64(3600).u64(p.cap).u64(P_NEW_DEST);
    w.u8(p.m_token).u8(2); // m_token, m_lookalike
}

/// (program, discriminator, class, amount_off, dest_idx)
type Proto = (Address, [u8; 8], u8, u8, u8);

/// `customer`: a Vote member of the outer multisig other than the guard; signs (H1 fix 12-03).
fn guard_init_ix(payer: &Address, customer: &Address, o: &Outer, authority: &Address, attester: &Address) -> Instruction {
    guard_init_ix_with(payer, customer, o, authority, attester, &[])
}

fn guard_init_ix_with(payer: &Address, customer: &Address, o: &Outer, authority: &Address, attester: &Address, protocols: &[Proto]) -> Instruction {
    guard_init_ix_policy(payer, customer, o, authority, attester, protocols, &PolicyV::base())
}

fn guard_init_ix_policy(payer: &Address, customer: &Address, o: &Outer, authority: &Address, attester: &Address, protocols: &[Proto], policy: &PolicyV) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("initialize"));
    policy_bytes(&mut w, policy);
    w.bytes(authority.as_ref()).bytes(attester.as_ref()).u32(protocols.len() as u32);
    for (prog, disc, class, off, dest) in protocols {
        w.bytes(prog.as_ref()).bytes(disc).u8(*class).u8(*off).u8(*dest);
    }
    Instruction {
        program_id: guard(),
        accounts: vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new_readonly(*customer, true),
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new(o.config, false),
            AccountMeta::new_readonly(o.guard_signer, false),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: w.0,
    }
}

fn review_ix(payer: &Address, o: &Outer, index: u64) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("review")).u64(index);
    Instruction {
        program_id: guard(),
        accounts: vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new(o.config, false),
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new(o.proposal(index), false),
            AccountMeta::new_readonly(o.tx(index), false),
            AccountMeta::new(o.guard_signer, false),
            AccountMeta::new(o.record(index), false),
            AccountMeta::new_readonly(SQUADS, false),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: w.0,
    }
}

fn execute_ix(o: &Outer, index: u64, pass: &[AccountMeta], proof: Option<([u8; 16], i64)>) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("execute")).u64(index);
    match proof {
        None => { w.u8(0); }
        Some((rid, exp)) => { w.u8(1).bytes(&rid).i64(exp); }
    }
    let mut accounts = vec![
        AccountMeta::new(o.config, false),
        AccountMeta::new(o.ms, false),
        AccountMeta::new(o.proposal(index), false),
        AccountMeta::new_readonly(o.tx(index), false),
        AccountMeta::new_readonly(o.record(index), false),
        AccountMeta::new_readonly(o.guard_signer, false),
        AccountMeta::new_readonly(SQUADS, false),
        AccountMeta::new_readonly(IX_SYSVAR, false),
    ];
    accounts.extend_from_slice(pass);
    Instruction { program_id: guard(), accounts, data: w.0 }
}

/// Receipt of a registered program-authority rotation (12-04): `["rotation", config, index]`.
fn rotation_receipt(o: &Outer, i: u64) -> Address {
    pda(&[b"rotation", o.config.as_ref(), &i.to_le_bytes()], &guard())
}

fn register_rotation_ix(registrar: &Address, o: &Outer, i: u64, program: &Address, successor: &Address, expires_at: i64) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("register_rotation")).u64(i).bytes(program.as_ref()).bytes(o.vault.as_ref()).bytes(successor.as_ref()).i64(expires_at);
    Instruction {
        program_id: guard(),
        accounts: vec![
            AccountMeta::new(*registrar, true),
            AccountMeta::new_readonly(o.config, false),
            AccountMeta::new_readonly(o.tx(i), false),
            AccountMeta::new(rotation_receipt(o, i), false),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: w.0,
    }
}

fn close_rotation_ix(registrar: &Address, o: &Outer, i: u64) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("close_rotation")).u64(i);
    Instruction {
        program_id: guard(),
        accounts: vec![AccountMeta::new(*registrar, true), AccountMeta::new_readonly(o.config, false), AccountMeta::new(rotation_receipt(o, i), false)],
        data: w.0,
    }
}

/// Upgradeable loader SetAuthority (4): programdata, current authority (signer), new authority.
fn loader_set_authority(program_data: &Address, current: &Address, new: &Address) -> Instruction {
    Instruction {
        program_id: LOADER_V3,
        accounts: vec![AccountMeta::new(*program_data, false), AccountMeta::new_readonly(*current, true), AccountMeta::new_readonly(*new, false)],
        data: 4u32.to_le_bytes().to_vec(),
    }
}

/// Upgrade authority stored in a ProgramData account (tag 3, slot, Option<Pubkey>).
fn upgrade_authority(run: &mut Run, program_data: &Address) -> Option<Address> {
    let d = run.chain.account(program_data)?.1;
    if d.len() >= 45 && d[12] == 1 { Some(Address::new_from_array(d[13..45].try_into().unwrap())) } else { None }
}

fn policy_auth_ix(name: &str, authority: &Address, o: &Outer, extra: Option<&PolicyV>) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc(name));
    if let Some(p) = extra {
        policy_bytes(&mut w, p);
    }
    Instruction { program_id: guard(), accounts: vec![AccountMeta::new_readonly(*authority, true), AccountMeta::new(o.config, false)], data: w.0 }
}

/// `request_exit` / `cancel_exit` (12-03): signed by a customer member, not the policy authority.
fn exit_auth_ix(name: &str, customer: &Address, o: &Outer) -> Instruction {
    Instruction {
        program_id: guard(),
        accounts: vec![AccountMeta::new_readonly(*customer, true), AccountMeta::new(o.config, false), AccountMeta::new_readonly(o.ms, false)],
        data: anchor_disc(name).to_vec(),
    }
}

fn apply_policy_ix(o: &Outer) -> Instruction {
    Instruction { program_id: guard(), accounts: vec![AccountMeta::new(o.config, false)], data: anchor_disc("apply_policy").to_vec() }
}

fn exit_ix(o: &Outer, index: u64) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("exit")).u64(index);
    Instruction {
        program_id: guard(),
        accounts: vec![
            AccountMeta::new(o.config, false),
            AccountMeta::new(o.ms, false),
            AccountMeta::new(o.proposal(index), false),
            AccountMeta::new_readonly(o.tx(index), false),
            AccountMeta::new(o.guard_signer, false),
            AccountMeta::new_readonly(SQUADS, false),
        ],
        data: w.0,
    }
}

/// Ed25519 precompile instruction: one signature, all data inside this instruction.
fn ed25519_ix(signer: &Keypair, msg: &[u8]) -> Instruction {
    let sig = signer.sign_message(msg);
    let (pk_off, sig_off, msg_off) = (16u16, 48u16, 112u16);
    let mut d = vec![1u8, 0];
    for v in [sig_off, u16::MAX, pk_off, u16::MAX, msg_off, msg.len() as u16, u16::MAX] {
        d.extend_from_slice(&v.to_le_bytes());
    }
    d.extend_from_slice(signer.pubkey().as_ref());
    d.extend_from_slice(sig.as_ref());
    d.extend_from_slice(msg);
    Instruction { program_id: ED25519, accounts: vec![], data: d }
}

fn transfer(from: &Address, to: &Address, l: u64) -> Instruction {
    solana_system_interface::instruction::transfer(from, to, l)
}

// ---------------------------------------------------------------- scene helpers

fn status(run: &mut Run, o: &Outer, i: u64) -> String {
    match run.chain.account(&o.proposal(i)).map(|a| Proposal::parse(&a.1)) {
        Some(Ok(p)) => format!("{:?}", p.status),
        Some(Err(e)) => format!("unparseable {e:?}"),
        None => "none".into(),
    }
}

fn members(run: &mut Run, o: &Outer) -> (u16, Vec<(String, u8)>) {
    let m = Multisig::parse(&run.chain.account(&o.ms).unwrap().1).unwrap();
    (m.threshold, m.members.iter().map(|x| (Address::new_from_array(x.key).to_string(), x.mask)).collect())
}

struct Ctx {
    o: Outer,
    human: Keypair,
    attester: Keypair,
    next: u64,
}

impl Ctx {
    /// customer (human member) proposes a vault transaction and approves it
    fn propose(&mut self, run: &mut Run, label: &str, ixs: &[Instruction], approve: bool) -> (u64, Vec<AccountMeta>) {
        let i = self.next;
        self.next += 1;
        let (msg, pass) = compile_vault_message(&self.o.vault, ixs);
        let mut v = vec![vault_tx_create_ix(&self.o, i, &self.human.pubkey(), &run.payer.pubkey(), &msg), proposal_create_ix(&self.o, i, &self.human.pubkey(), &run.payer.pubkey())];
        if approve {
            v.push(approve_ix(&self.o, &self.human.pubkey(), i));
        }
        let human = self.human.insecure_clone();
        run.send(&format!("#{i} {label}: create{}", if approve { " + customer approves" } else { "" }), &v, &[&human], Expect::Ok);
        (i, pass)
    }
    fn propose_config(&mut self, run: &mut Run, label: &str, actions: &[ConfigAction], approve: bool) -> u64 {
        let i = self.next;
        self.next += 1;
        let mut v = vec![config_tx_create_ix(&self.o, i, &self.human.pubkey(), &run.payer.pubkey(), actions), proposal_create_ix(&self.o, i, &self.human.pubkey(), &run.payer.pubkey())];
        if approve {
            v.push(approve_ix(&self.o, &self.human.pubkey(), i));
        }
        let human = self.human.insecure_clone();
        run.send(&format!("#{i} {label}: config tx + customer approves"), &v, &[&human], Expect::Ok);
        i
    }
    fn review(&self, run: &mut Run, i: u64, expect_status: &str) {
        let payer = run.payer.pubkey();
        run.send(&format!("#{i} guard review (anyone can call)"), &[review_ix(&payer, &self.o, i)], &[], Expect::Ok);
        let s = status(run, &self.o, i);
        run.check(&format!("#{i} proposal status after review"), s.starts_with(expect_status), format!("{s} (expected {expect_status})"));
    }
    fn proof(&self, run: &mut Run, i: u64) -> (Instruction, ([u8; 16], i64)) {
        self.proof_at(run, i, 300)
    }
    fn proof_at(&self, run: &mut Run, i: u64, ttl: i64) -> (Instruction, ([u8; 16], i64)) {
        let data = run.chain.account(&self.o.tx(i)).unwrap().1;
        let vt = VaultTransaction::parse(&data).unwrap();
        let h = solana_sha256_hasher::hashv(&[&data[vt.message_offset..vt.message_end]]).to_bytes();
        let rid: [u8; 16] = *b"kova-devnet-0001";
        let exp = run.chain.now() + ttl;
        let msg = kova_rules::proof::proof_message(&self.o.config.to_bytes(), &self.o.ms.to_bytes(), i, &h, &rid, exp);
        (ed25519_ix(&self.attester, &msg), (rid, exp))
    }
}

// ---------------------------------------------------------------- phase 1: all scenes except the 24 h exit

fn treasury(run: &mut Run) -> Address {
    let pc = pda(&[b"multisig", b"program_config"], &SQUADS);
    let d = run.chain.account(&pc).expect("Squads program_config").1;
    Address::new_from_array(d[48..80].try_into().unwrap())
}

fn install(run: &mut Run, fund: u64) -> Ctx {
    install_with(run, fund, &[])
}

fn install_with(run: &mut Run, fund: u64, protocols: &[Proto]) -> Ctx {
    install_policy(run, fund, protocols, &PolicyV::base())
}

fn install_policy(run: &mut Run, fund: u64, protocols: &[Proto], policy: &PolicyV) -> Ctx {
    let human = Keypair::new();
    let attester = Keypair::new();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    let ms_ix = multisig_create_ix(&payer, &create_key.pubkey(), &o.ms, &t, 2, 0, &[(human.pubkey(), PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]);
    run.send("Squads multisig_create_v2 (autonomous, time_lock 0)", &[ms_ix, transfer(&payer, &o.vault, fund)], &[&create_key], Expect::Ok);
    run.send("KOVA initialize (checks structure B, customer signs)", &[guard_init_ix_policy(&payer, &human.pubkey(), &o, &human.pubkey(), &attester.pubkey(), protocols, policy)], &[&human], Expect::Ok);
    run.note(format!("multisig {} / vault {} / guard PDA {}", o.ms, o.vault, o.guard_signer));
    Ctx { o, human, attester, next: 1 }
}

fn phase1(run: &mut Run) -> Ctx {
    let payer = run.payer.pubkey();
    run.scene("0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard");
    let mut c = install(run, SOL);
    let o = c.o.clone();

    run.scene("1. normal payment (0.05 SOL) passes review and execute");
    let a = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.05 SOL to A", &[transfer(&o.vault, &a, 50 * MSOL)], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} guard execute"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Ok);
    let b = run.balance(&a);
    run.check("A received 0.05 SOL", b == 50 * MSOL, sol(b));

    run.scene("2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)");
    let stake = Keypair::new();
    let srent = run.chain.rent(200);
    let mut init = Writer::default();
    init.u32(0).bytes(o.vault.as_ref()).bytes(o.vault.as_ref()).i64(0).u64(0).bytes(&[0; 32]);
    let create_stake = solana_system_interface::instruction::create_account(&payer, &stake.pubkey(), srent, 200, &STAKE);
    let init_stake = Instruction { program_id: STAKE, accounts: vec![AccountMeta::new(stake.pubkey(), false), AccountMeta::new_readonly(RENT_SYSVAR, false)], data: init.0 };
    run.send("real stake account, staker + withdrawer = vault", &[create_stake, init_stake], &[&stake], Expect::Ok);
    let attacker = Keypair::new().pubkey();
    let authorize = |new: &Address| {
        let mut d = Writer::default();
        d.u32(1).bytes(new.as_ref()).u32(1); // Authorize(new, Withdrawer)
        Instruction {
            program_id: STAKE,
            accounts: vec![AccountMeta::new(stake.pubkey(), false), AccountMeta::new_readonly(CLOCK_SYSVAR, false), AccountMeta::new_readonly(o.vault, true)],
            data: d.0,
        }
    };
    let (i, _) = c.propose(run, "stake Authorize(withdrawer → attacker)", &[authorize(&attacker)], true);
    c.review(run, i, "Rejected");

    run.scene("3. owner phishing: system Assign of the vault to another program (M-OWNER)");
    let (i, _) = c.propose(run, "system Assign(vault → attacker program)", &[solana_system_interface::instruction::assign(&o.vault, &attacker)], true);
    c.review(run, i, "Rejected");

    run.scene("4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later");
    let nonce = Keypair::new();
    let nrent = run.chain.rent(80);
    let mk = solana_system_interface::instruction::create_nonce_account(&payer, &nonce.pubkey(), &payer, nrent);
    let ok = run.send("durable nonce account (authority = payer)", &mk, &[&nonce], Expect::Ok);
    let target = c.next;
    if ok {
        let nd = run.chain.account(&nonce.pubkey()).unwrap().1;
        let nhash = Hash::new_from_array(nd[40..72].try_into().unwrap());
        let ixs = [solana_system_interface::instruction::advance_nonce_account(&nonce.pubkey(), &payer), approve_ix(&o, &c.human.pubkey(), target)];
        let msg = Message::new_with_blockhash(&ixs, Some(&payer), &nhash);
        let presigned = Transaction::new(&[&run.payer, &c.human], msg, nhash);
        run.note(format!("approval for #{target} signed now, before the proposal exists"));
        // the hidden admin change: upgrade authority of a program handed to the attacker
        let fake_programdata = Keypair::new().pubkey();
        let set_auth = Instruction {
            program_id: LOADER_V3,
            accounts: vec![AccountMeta::new(fake_programdata, false), AccountMeta::new_readonly(o.vault, true), AccountMeta::new_readonly(attacker, false)],
            data: 4u32.to_le_bytes().to_vec(), // SetAuthority
        };
        let (i, _) = c.propose(run, "upgrade authority → attacker (created without approval)", &[set_auth], false);
        run.wait_note(5);
        run.submit(&format!("#{i} pre-signed approval submitted later (lands)"), presigned, Expect::Ok);
        c.review(run, i, "Rejected");
    }

    run.scene("5. config change adding an executor (M-CONFIG)");
    let i = c.propose_config(run, "add attacker with Execute", &[ConfigAction::AddMember(Member { key: attacker.to_bytes(), mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE })], true);
    c.review(run, i, "Rejected");

    run.scene("6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)");
    let thief = Keypair::new().pubkey();
    let (bi, bpass) = c.propose(run, "pay 0.3 SOL to a new address", &[transfer(&o.vault, &thief, 300 * MSOL)], true);
    c.review(run, bi, "Approved");
    let v0 = run.balance(&o.vault);
    run.send(&format!("#{bi} guard execute, no proof"), &[execute_ix(&o, bi, &bpass, None)], &[], Expect::Log("reason 9"));
    let (t, v1) = (run.balance(&thief), run.balance(&o.vault));
    run.check("thief got nothing, vault unchanged", t == 0 && v1 == v0, format!("thief {} / vault {} → {}", sol(t), sol(v0), sol(v1)));

    run.scene("7. bypass: the customer member calls Squads execute directly");
    let human = c.human.insecure_clone();
    run.send(&format!("#{bi} direct vault_transaction_execute by customer"), &[direct_execute_ix(&o, &human.pubkey(), bi, &bpass)], &[&human], Expect::Fail("6004"));

    run.scene("8. large payment with a valid attester proof passes (M-PROOF)");
    if run.chain.has_ed25519() {
        let (i, pass) = c.propose(run, "pay 0.25 SOL to A (known)", &[transfer(&o.vault, &a, 250 * MSOL)], true);
        c.review(run, i, "Approved");
        let (bad_ed, bad) = {
            let other = Keypair::new();
            let (_, p) = c.proof(run, i);
            let data = run.chain.account(&o.tx(i)).unwrap().1;
            let vt = VaultTransaction::parse(&data).unwrap();
            let h = solana_sha256_hasher::hashv(&[&data[vt.message_offset..vt.message_end]]).to_bytes();
            let msg = kova_rules::proof::proof_message(&o.config.to_bytes(), &o.ms.to_bytes(), i, &h, &p.0, p.1);
            (ed25519_ix(&other, &msg), p)
        };
        run.send(&format!("#{i} execute with a proof signed by the wrong key"), &[bad_ed, execute_ix(&o, i, &pass, Some(bad))], &[], Expect::Log("reason 10"));
        let (ed, p) = c.proof(run, i);
        let before = run.balance(&a);
        run.send(&format!("#{i} execute with attester proof"), &[ed, execute_ix(&o, i, &pass, Some(p))], &[], Expect::Ok);
        let after = run.balance(&a);
        run.check("A received 0.25 SOL", after - before == 250 * MSOL, sol(after - before));
    } else {
        run.note("skipped here: Ed25519 precompile not available in this local build (runs on devnet)".into());
    }

    run.scene("9. rolling caps: new-destination cap and total cap (M-CAP)");
    let b2 = Keypair::new().pubkey();
    let c2 = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.08 SOL to new B", &[transfer(&o.vault, &b2, 80 * MSOL)], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute (new-dest total 0.13 ≤ 0.15)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Ok);
    let (i, pass) = c.propose(run, "pay 0.05 SOL to new C", &[transfer(&o.vault, &c2, 50 * MSOL)], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute (new-dest total would be 0.18 > 0.15)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Log("reason 12"));
    // A was first paid in scene 1. Since the M7(a) fix (12-03) a destination counts as known
    // only one new-destination window (1 h) after its first payment, so wait that out first.
    // The wait also starts a fresh cap window.
    // On devnet this is a real hour (b', HQ 12-03): skip the wait and the total-cap steps after
    // it, and say so in the report. They are checked locally (clock warp), not counted as failures.
    if run.chain.name() == "devnet" {
        run.note("devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다".into());
        println!("  -- (devnet: the 3600 s wait and the total-cap steps after it are skipped; local runs check them) --");
    } else {
    run.wait_note(3600);
    // keep paying 0.19 SOL (below the proof threshold) to known A until the 0.5 SOL / h window overflows
    let mut spent: u64 = 0;
    loop {
        let (i, pass) = c.propose(run, "pay 0.190 SOL to A (known)", &[transfer(&o.vault, &a, 190 * MSOL)], true);
        c.review(run, i, "Approved");
        let over = spent + 190 > P_CAP / MSOL;
        let exp = if over { Expect::Log("reason 11") } else { Expect::Ok };
        run.send(&format!("#{i} execute (window total {} / 500 mSOL)", spent + 190), &[execute_ix(&o, i, &pass, None)], &[], exp);
        if over { break; }
        spent += 190;
    }
    }

    run.scene("10. loosening the policy waits; Delay mode holds, then releases");
    let h = c.human.insecure_clone();
    run.send("customer set_policy(auth response Reject → Delay) = loosening", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { auth_delay: true, ..PolicyV::base() }))], &[&h], Expect::Ok);
    run.send("apply_policy right away (expects HoldNotElapsed)", &[apply_policy_ix(&o)], &[], Expect::Fail("6009"));
    run.wait_note(p_delay() + 5);
    run.send("apply_policy after the delay", &[apply_policy_ix(&o)], &[], Expect::Ok);
    let new_w = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "stake Authorize(withdrawer → new key), now in Delay mode", &[authorize(&new_w)], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute immediately (expects hold)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Log("reason 13"));
    run.wait_note(p_delay() + 5);
    run.send(&format!("#{i} execute after the hold"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Ok);
    let sd = run.chain.account(&stake.pubkey()).unwrap().1;
    run.check("stake withdrawer changed only after the hold", sd[44..76] == new_w.to_bytes(), Address::new_from_array(sd[44..76].try_into().unwrap()).to_string());

    run.scene("11. exit, phase 1: request and early attempts");
    let g = o.guard_signer.to_bytes();
    let hk = c.human.pubkey().to_bytes();
    let bad = c.propose_config(run, "bad exit shape (guard out, nobody can execute)", &[ConfigAction::RemoveMember(g)], true);
    let good = c.propose_config(run, "exit: guard out, customer back 1-of-1", &[
        ConfigAction::RemoveMember(g),
        ConfigAction::RemoveMember(hk),
        ConfigAction::AddMember(Member { key: hk, mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ], true);
    run.send(&format!("#{good} exit before any request (expects ExitNotReady)"), &[exit_ix(&o, good)], &[], Expect::Fail("6011"));
    let h = c.human.insecure_clone();
    run.send(&format!("customer request_exit ({} s exit clock starts, event emitted)", p_exit()), &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h], Expect::Ok);
    run.send(&format!("#{good} exit right after the request (expects ExitNotReady)"), &[exit_ix(&o, good)], &[], Expect::Fail("6011"));
    run.note(format!("exit proposals: bad #{bad}, good #{good}"));
    c.next = good + 1;
    c
}

fn phase2(run: &mut Run, c: &mut Ctx, bad: u64, good: u64) {
    let o = c.o.clone();
    run.scene("12. exit, phase 2: after the delay anyone can finish it");
    run.send(&format!("#{bad} bad shape (expects ExitInvalid)"), &[exit_ix(&o, bad)], &[], Expect::Fail("6012"));
    let before = members(run, &o);
    run.send(&format!("#{good} exit by an unrelated payer"), &[exit_ix(&o, good)], &[], Expect::Ok);
    let after = members(run, &o);
    let hs = c.human.pubkey().to_string();
    run.check(
        "multisig is customer-only 1-of-1",
        after.0 == 1 && after.1.len() == 1 && after.1[0].0 == hs && after.1[0].1 == 7,
        format!("before threshold {} members {:?} → after threshold {} members {:?}", before.0, before.1.iter().map(|m| m.1).collect::<Vec<_>>(), after.0, after.1.iter().map(|m| m.1).collect::<Vec<_>>()),
    );
    let d = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "customer pays 0.01 SOL alone", &[transfer(&o.vault, &d, 10 * MSOL)], true);
    let h = c.human.insecure_clone();
    run.send(&format!("#{i} customer executes directly (guard gone)"), &[direct_execute_ix(&o, &h.pubkey(), i, &pass)], &[&h], Expect::Ok);
    let b = run.balance(&d);
    run.check("payment landed without the guard", b == 10 * MSOL, sol(b));
}


// ---------------------------------------------------------------- phase 3: more cases on a fresh multisig

fn phase3(run: &mut Run) {
    let payer = run.payer.pubkey();
    run.scene("13. install is refused unless the guard is really required");
    let t = treasury(run);
    for (label, hmask, threshold) in [
        ("customer also has Execute (could run proposals alone)", PERM_INITIATE | PERM_VOTE | PERM_EXECUTE, 2u16),
        ("threshold 1 (customer alone reaches it)", PERM_INITIATE | PERM_VOTE, 1u16),
    ] {
        let ck = Keypair::new();
        let o = Outer::new(&ck.pubkey());
        let hk = Keypair::new();
        let h = hk.pubkey();
        let ms_ix = multisig_create_ix(&payer, &ck.pubkey(), &o.ms, &t, threshold, 0, &[(h, hmask), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]);
        run.send(&format!("Squads multisig: {label}"), &[ms_ix], &[&ck], Expect::Ok);
        run.send("KOVA initialize on it (expects InstallInvariant)", &[guard_init_ix(&payer, &h, &o, &h, &h)], &[&hk], Expect::Fail("6000"));
    }

    run.scene("14. hidden instruction bundled with a normal payment");
    let mut c = install(run, 500 * MSOL);
    let o = c.o.clone();
    let a = Keypair::new().pubkey();
    let attacker = Keypair::new();
    let some_stake = Keypair::new().pubkey();
    let mut d = Writer::default();
    d.u32(1).bytes(attacker.pubkey().as_ref()).u32(1);
    let hidden = Instruction {
        program_id: STAKE,
        accounts: vec![AccountMeta::new(some_stake, false), AccountMeta::new_readonly(CLOCK_SYSVAR, false), AccountMeta::new_readonly(o.vault, true)],
        data: d.0,
    };
    let (i, pass) = c.propose(run, "pay 0.01 SOL + stake Authorize in one proposal", &[transfer(&o.vault, &a, 10 * MSOL), hidden], true);
    c.review(run, i, "Rejected");
    run.send(&format!("#{i} execute the rejected proposal (expects NotApproved)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Fail("6007"));

    run.scene("15. fail-closed: calls the guard cannot interpret are rejected");
    let memo = Address::from_str_const("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");
    let (i, _) = c.propose(run, "unknown program (Memo) signed by the vault", &[Instruction { program_id: memo, accounts: vec![AccountMeta::new_readonly(o.vault, true)], data: b"kova".to_vec() }], true);
    c.review(run, i, "Rejected");
    let mut g = exit_auth_ix("cancel_exit", &o.vault, &o);
    g.accounts[0].is_signer = true;
    let (i, _) = c.propose(run, "vault calls the KOVA guard itself", &[g], true);
    c.review(run, i, "Rejected");
    let (i, _) = c.propose(run, "vault calls Squads (votes on a proposal)", &[approve_ix(&o, &o.vault, 1)], true);
    c.review(run, i, "Rejected");

    run.scene("16. config: guard removal outside the exit path, spending limit (M-CONFIG)");
    let gk = o.guard_signer.to_bytes();
    // guard removal is for the exit path only: review casts no vote, the proposal stays as it was
    let i = c.propose_config(run, "remove guard + threshold 1 (normal path)", &[ConfigAction::RemoveMember(gk), ConfigAction::ChangeThreshold(1)], true);
    let payer = run.payer.pubkey();
    run.send(&format!("#{i} review on a guard-removal proposal (expects UseExitPath)"), &[review_ix(&payer, &o, i)], &[], Expect::Fail("6013"));
    let st = status(run, &o, i);
    run.check(&format!("#{i} still Active, nothing executable"), st.starts_with("Active"), st);
    let i = c.propose_config(run, "add a 1 SOL spending limit (bypasses votes)", &[ConfigAction::AddSpendingLimit { destinations_empty: true, amount: SOL, mint: [0; 32] }], true);
    c.review(run, i, "Rejected");

    run.scene("17. execute without a guard review");
    let (i, pass) = c.propose(run, "pay 0.01 SOL to A", &[transfer(&o.vault, &a, 10 * MSOL)], true);
    run.send(&format!("#{i} execute before review (no review record)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Fail("3012"));
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute after review"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Ok);

    run.scene("18. proof misuse: other proposal, expired, too long-lived (M-PROOF)");
    if run.chain.has_ed25519() {
        let (i1, _) = c.propose(run, "pay 0.25 SOL to A (proposal X)", &[transfer(&o.vault, &a, 250 * MSOL)], true);
        c.review(run, i1, "Approved");
        let (i2, pass2) = c.propose(run, "pay 0.25 SOL to A (proposal Y)", &[transfer(&o.vault, &a, 250 * MSOL)], true);
        c.review(run, i2, "Approved");
        let (ed, p) = c.proof(run, i1);
        run.send(&format!("#{i2} execute with the proof issued for #{i1}"), &[ed, execute_ix(&o, i2, &pass2, Some(p))], &[], Expect::Log("reason 10"));
        let (ed, p) = c.proof_at(run, i2, -30);
        run.send(&format!("#{i2} execute with an expired proof"), &[ed, execute_ix(&o, i2, &pass2, Some(p))], &[], Expect::Log("reason 10"));
        let (ed, p) = c.proof_at(run, i2, 3600);
        run.send(&format!("#{i2} execute with a proof valid for 1 h (max 10 min)"), &[ed, execute_ix(&o, i2, &pass2, Some(p))], &[], Expect::Log("reason 10"));
        let (ed, p) = c.proof(run, i2);
        run.send(&format!("#{i2} execute with its own fresh proof"), &[ed, execute_ix(&o, i2, &pass2, Some(p))], &[], Expect::Ok);
    } else {
        run.note("skipped here: Ed25519 precompile not available in this local build (runs on devnet)".into());
    }

    run.scene("19. policy authority: only the customer, never below floors, tightening is instant");
    let h = c.human.insecure_clone();
    run.send("attacker key calls set_policy (expects has_one violation)", &[policy_auth_ix("set_policy", &attacker.pubkey(), &o, Some(&PolicyV { m_cap: 0, ..PolicyV::base() }))], &[&attacker], Expect::Fail("2001"));
    run.send("attacker key calls request_exit (not a customer member; expects NotCustomer)", &[exit_auth_ix("request_exit", &attacker.pubkey(), &o)], &[&attacker], Expect::Fail("6014"));
    run.send(&format!("customer sets delay {} s (below the {} s floor)", p_delay() - 1, p_delay()), &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { delay: p_delay() - 1, ..PolicyV::base() }))], &[&h], Expect::Fail("6001"));
    run.send("customer tightens the cap to 0.05 SOL / h (applies at once)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { cap: 50 * MSOL, ..PolicyV::base() }))], &[&h], Expect::Ok);
    let (i, pass) = c.propose(run, "pay 0.06 SOL to A", &[transfer(&o.vault, &a, 60 * MSOL)], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute right after tightening"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Log("reason 11"));

    run.scene("20. Observe mode records instead of blocking (after the loosening delay)");
    run.send("customer switches M-CAP to Observe (loosening, waits)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { m_cap: 1, cap: 50 * MSOL, ..PolicyV::base() }))], &[&h], Expect::Ok);
    run.send(&format!("#{i} execute before the change applies"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Log("reason 11"));
    run.wait_note(p_delay() + 5);
    run.send("apply_policy (anyone)", &[apply_policy_ix(&o)], &[], Expect::Ok);
    let before = run.balance(&a);
    run.send(&format!("#{i} execute in Observe mode (over cap, recorded)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Ok);
    let after = run.balance(&a);
    run.check("payment went through; the over-cap reason is recorded in the event", after - before == 60 * MSOL, sol(after - before));

    run.scene("21. an exit request can be cancelled");
    let hk = h.pubkey().to_bytes();
    let good = c.propose_config(run, "exit: guard out, customer back 1-of-1", &[
        ConfigAction::RemoveMember(gk),
        ConfigAction::RemoveMember(hk),
        ConfigAction::AddMember(Member { key: hk, mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ], true);
    run.send("customer request_exit", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h], Expect::Ok);
    run.send("second request_exit (expects ExitAlreadyRequested)", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h], Expect::Fail("6010"));
    run.send("customer cancel_exit", &[exit_auth_ix("cancel_exit", &h.pubkey(), &o)], &[&h], Expect::Ok);
    run.wait_note(p_exit() + 1);
    run.send(&format!("#{good} exit after cancel (expects ExitNotReady)"), &[exit_ix(&o, good)], &[], Expect::Fail("6011"));
}

// ---------------------------------------------------------------- phase 4: M-TOKEN and M-LOOKALIKE

fn ata(owner: &Address, mint: &Address) -> Address {
    pda(&[owner.as_ref(), TOKEN.as_ref(), mint.as_ref()], &ATA)
}
fn ata_create(payer: &Address, owner: &Address, mint: &Address) -> Instruction {
    Instruction {
        program_id: ATA,
        accounts: vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new(ata(owner, mint), false),
            AccountMeta::new_readonly(*owner, false),
            AccountMeta::new_readonly(*mint, false),
            AccountMeta::new_readonly(SYSTEM, false),
            AccountMeta::new_readonly(TOKEN, false),
        ],
        data: vec![1],
    }
}
fn tok_ix(data: Vec<u8>, accounts: Vec<AccountMeta>) -> Instruction {
    Instruction { program_id: TOKEN, accounts, data }
}
fn with_amt(tag: u8, amount: u64) -> Vec<u8> {
    let mut d = vec![tag];
    d.extend_from_slice(&amount.to_le_bytes());
    d
}

/// Same first 4 and last 4 base58 characters as `real`, different key in the middle.
fn lookalike_of(real: &Address) -> Address {
    let s = real.to_string();
    let alpha = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    for c in alpha.chars() {
        let mut v: Vec<char> = s.chars().collect();
        let mid = v.len() / 2;
        if v[mid] == c {
            continue;
        }
        v[mid] = c;
        v[mid + 1] = if v[mid + 1] == 'z' { 'y' } else { 'z' };
        let t: String = v.into_iter().collect();
        if let Ok(a) = Address::from_str(&t) {
            if a.to_string() == t && a != *real {
                return a;
            }
        }
    }
    panic!("no lookalike found")
}

fn phase4(run: &mut Run) {
    let payer = run.payer.pubkey();
    run.scene("22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)");
    let mut c = install(run, 300 * MSOL);
    let o = c.o.clone();
    let mint = Keypair::new();
    let mrent = run.chain.rent(82);
    let mut init_mint = vec![20u8, 6];
    init_mint.extend_from_slice(payer.as_ref());
    init_mint.push(0);
    let recipient = Keypair::new().pubkey();
    let attacker = Keypair::new().pubkey();
    run.send(
        "test mint (6 decimals) + vault token account + 1,000 tokens + recipient account",
        &[
            solana_system_interface::instruction::create_account(&payer, &mint.pubkey(), mrent, 82, &TOKEN),
            tok_ix(init_mint, vec![AccountMeta::new(mint.pubkey(), false)]),
            ata_create(&payer, &o.vault, &mint.pubkey()),
            ata_create(&payer, &recipient, &mint.pubkey()),
            tok_ix(with_amt(7, 1_000_000_000), vec![AccountMeta::new(mint.pubkey(), false), AccountMeta::new(ata(&o.vault, &mint.pubkey()), false), AccountMeta::new_readonly(payer, true)]),
        ],
        &[&mint],
        Expect::Ok,
    );
    let src = ata(&o.vault, &mint.pubkey());
    let dst = ata(&recipient, &mint.pubkey());
    let mut tc = with_amt(12, 100_000_000);
    tc.push(6);
    let transfer_checked = tok_ix(tc, vec![AccountMeta::new(src, false), AccountMeta::new_readonly(mint.pubkey(), false), AccountMeta::new(dst, false), AccountMeta::new_readonly(o.vault, true)]);
    let (i, pass) = c.propose(run, "TransferChecked 100 tokens to a new token account", &[transfer_checked], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute without proof (new token account)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Log("reason 25"));
    if run.chain.has_ed25519() {
        let (ed, p) = c.proof(run, i);
        run.send(&format!("#{i} execute with attester proof"), &[ed, execute_ix(&o, i, &pass, Some(p))], &[], Expect::Ok);
        let bal = run.chain.account(&dst).map(|a| u64::from_le_bytes(a.1[64..72].try_into().unwrap())).unwrap_or(0);
        run.check("recipient token balance", bal == 100_000_000, format!("{} tokens", bal as f64 / 1e6));
    } else {
        run.note("proof path skipped here (no Ed25519 precompile locally)".into());
    }
    let (i, _) = c.propose(run, "Approve(attacker, u64::MAX) on the vault token account", &[tok_ix(with_amt(4, u64::MAX), vec![AccountMeta::new(src, false), AccountMeta::new_readonly(attacker, false), AccountMeta::new_readonly(o.vault, true)])], true);
    c.review(run, i, "Rejected");
    let mut sa = vec![6u8, 2, 1];
    sa.extend_from_slice(attacker.as_ref());
    let (i, _) = c.propose(run, "SetAuthority(AccountOwner → attacker)", &[tok_ix(sa, vec![AccountMeta::new(src, false), AccountMeta::new_readonly(o.vault, true)])], true);
    c.review(run, i, "Rejected");
    let (i, _) = c.propose(run, "CloseAccount sending rent to attacker", &[tok_ix(vec![9], vec![AccountMeta::new(src, false), AccountMeta::new(attacker, false), AccountMeta::new_readonly(o.vault, true)])], true);
    c.review(run, i, "Rejected");
    let (i, _) = c.propose(run, "MintTo attacker (vault as mint authority, Cashio/Wormhole shape)", &[tok_ix(with_amt(7, 1), vec![AccountMeta::new(mint.pubkey(), false), AccountMeta::new(dst, false), AccountMeta::new_readonly(o.vault, true)])], true);
    c.review(run, i, "Rejected");

    run.scene("23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)");
    let partner = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.01 SOL to partner P", &[transfer(&o.vault, &partner, 10 * MSOL)], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute (P becomes a known destination)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Ok);
    let fake = lookalike_of(&partner);
    let (ps, fs) = (partner.to_string(), fake.to_string());
    run.note(format!("P {}…{} = {ps}", &ps[..4], &ps[ps.len() - 4..]));
    run.note(format!("look-alike {}…{} = {fs}", &fs[..4], &fs[fs.len() - 4..]));
    let (i, pass) = c.propose(run, "pay 0.01 SOL to the look-alike", &[transfer(&o.vault, &fake, 10 * MSOL)], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute (looks like P, never paid)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Log("reason 26"));
    let b = run.balance(&fake);
    run.check("look-alike received nothing", b == 0, sol(b));
    let other = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.01 SOL to an unrelated new address", &[transfer(&o.vault, &other, 10 * MSOL)], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute (new but not a look-alike)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Ok);
}

// ---------------------------------------------------------------- phase 5: registered protocol withdrawals

fn phase5(run: &mut Run) {
    run.scene("24. registered protocol withdrawal: amount read from the data, or proof every time");
    // Stand-in protocol: the Memo program (harmless, exists on every cluster). Two
    // "withdraw" instructions are registered the way a customer would register
    // Pump.fun withdraw (u64 amount at offset 8) and Raydium WithdrawPnl (no amount).
    let memo = Address::from_str_const("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");
    let with_amount: [u8; 8] = *b"WITHDRAW";
    let no_amount: [u8; 8] = *b"WDRAWPNL";
    let mut c = install_with(run, 200 * MSOL, &[(memo, with_amount, 3, 8, 0), (memo, no_amount, 3, 255, 0)]);
    let o = c.o.clone();
    let memo_ix = |disc: &[u8; 8], amount: Option<[u8; 8]>| {
        let mut data = disc.to_vec();
        if let Some(a) = amount {
            data.extend_from_slice(&a); // bytes chosen to stay valid UTF-8 for the Memo program
        }
        Instruction { program_id: memo, accounts: vec![AccountMeta::new_readonly(o.vault, true)], data }
    };
    // 48 lamports ("0" + NULs) and 808,464,432 lamports ("0000" + NULs)
    let small = [0x30, 0, 0, 0, 0, 0, 0, 0];
    let big = [0x30, 0x30, 0x30, 0x30, 0, 0, 0, 0];
    let (i, pass) = c.propose(run, "registered withdraw, amount 48 lamports", &[memo_ix(&with_amount, Some(small))], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute (small: no proof needed)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Ok);
    let (i, pass) = c.propose(run, "registered withdraw, amount 0.808 SOL", &[memo_ix(&with_amount, Some(big))], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute (above the 0.2 SOL proof threshold)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Log("reason 9"));
    let (i, pass) = c.propose(run, "registered WithdrawPnl-type call, no amount in the data", &[memo_ix(&no_amount, None)], true);
    c.review(run, i, "Approved");
    run.send(&format!("#{i} execute without proof (size unknown)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Log("reason 9"));
    if run.chain.has_ed25519() {
        let (ed, p) = c.proof(run, i);
        run.send(&format!("#{i} execute with attester proof"), &[ed, execute_ix(&o, i, &pass, Some(p))], &[], Expect::Ok);
    } else {
        run.note("proof path skipped here (no Ed25519 precompile locally)".into());
    }
    let (i, _) = c.propose(run, "same protocol, an instruction that was not registered", &[memo_ix(b"SETADMIN", None)], true);
    c.review(run, i, "Rejected");
}

// ---------------------------------------------------------------- phase 6: exit griefing (report from HQ review)

fn phase6(run: &mut Run) {
    run.scene("25. griefing: a stranger calls review on a valid exit proposal during the wait");
    let mut c = install(run, 50 * MSOL);
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let gk = o.guard_signer.to_bytes();
    let hk = h.pubkey().to_bytes();
    let good = c.propose_config(run, "exit: guard out, customer back 1-of-1", &[
        ConfigAction::RemoveMember(gk),
        ConfigAction::RemoveMember(hk),
        ConfigAction::AddMember(Member { key: hk, mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ], true);
    run.send("customer request_exit", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h], Expect::Ok);
    let payer = run.payer.pubkey();
    run.send(&format!("#{good} stranger calls review on the exit proposal (expects UseExitPath)"), &[review_ix(&payer, &o, good)], &[], Expect::Fail("6013"));
    let st = status(run, &o, good);
    run.check(&format!("#{good} exit proposal must stay alive (not Rejected)"), !st.starts_with("Rejected"), st);
    // devnet: a small margin so the chain clock is surely past the exit time
    run.wait_note(p_exit() + if run.chain.name() == "devnet" { 30 } else { 1 });
    run.send(&format!("#{good} exit after the delay"), &[exit_ix(&o, good)], &[], Expect::Ok);
    let after = members(run, &o);
    run.check("customer is back 1-of-1", after.0 == 1 && after.1.len() == 1, format!("threshold {} members {}", after.0, after.1.len()));
}

// ---------------------------------------------------------------- phase 7: registered rotation (12-04)

fn rv_text(rv: &Option<Result<kova_rules::guard_state::ReviewView, kova_rules::guard_state::ViewError>>) -> String {
    match rv {
        Some(Ok(r)) => format!("verdict {} reason {} reviewed_at {} hold_until {}", r.verdict, r.reason, r.reviewed_at, r.hold_until),
        other => format!("{other:?}"),
    }
}

/// Scenes 26 to 30: M-AUTH response "registered rotation only" (auth_response 2, 12-04).
/// `program` is an upgradeable program whose upgrade authority is the payer when the run
/// starts. The run ends with two held rotations left waiting (one registered, one not) for
/// `kova watch`; the program's upgrade authority then stays with that multisig's vault.
fn phase7(run: &mut Run, program: Address) {
    use kova_rules::guard_state::ReviewView;
    let payer = run.payer.pubkey();
    let pd = pda(&[program.as_ref()], &LOADER_V3);

    run.scene("26. install with M-AUTH response \"registered rotation only\" (policy authority = a separate registrar)");
    let human = Keypair::new();
    let attester = Keypair::new();
    let registrar = Keypair::new();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let t = treasury(run);
    let ms_ix = multisig_create_ix(&payer, &create_key.pubkey(), &o.ms, &t, 2, 0, &[(human.pubkey(), PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]);
    run.send("Squads multisig_create_v2 + fund the registrar 0.02 SOL", &[ms_ix, transfer(&payer, &registrar.pubkey(), 20 * MSOL)], &[&create_key], Expect::Ok);
    let pol = PolicyV { rr: true, ..PolicyV::base() };
    run.send("KOVA initialize (auth_response 2 = registered rotation only, policy authority = registrar, customer signs)", &[guard_init_ix_policy(&payer, &human.pubkey(), &o, &registrar.pubkey(), &attester.pubkey(), &[], &pol)], &[&human], Expect::Ok);
    run.note(format!("multisig {} / vault {} / guard PDA {} / registrar {} / target program {program} (programdata {pd})", o.ms, o.vault, o.guard_signer, registrar.pubkey()));
    let mut c = Ctx { o: o.clone(), human, attester, next: 1 };
    let reg = registrar.insecure_clone();

    let give = |run: &mut Run| {
        run.send("setup: target program upgrade authority payer → vault (payer signs)", &[loader_set_authority(&pd, &payer, &o.vault)], &[], Expect::Ok);
    };
    let rotation = |c: &mut Ctx, run: &mut Run, label: &str| -> (u64, Vec<AccountMeta>) {
        let (i, pass) = c.propose(run, label, &[loader_set_authority(&pd, &c.o.vault, &payer)], true);
        run.send(&format!("#{i} guard review"), &[review_ix(&payer, &c.o, i)], &[], Expect::Ok);
        let rv = run.chain.account(&c.o.record(i)).map(|a| ReviewView::parse(&a.1));
        let ok = matches!(&rv, Some(Ok(r)) if r.verdict == 1 && r.reason == 29 && r.hold_until > 0);
        run.check(&format!("#{i} review record: Hold, reason 29 (RotationApprovalRequired)"), ok, rv_text(&rv));
        (i, pass)
    };
    let auth_is = |run: &mut Run, label: &str, want: Address| {
        let a = upgrade_authority(run, &pd);
        run.check(label, a == Some(want), format!("{a:?}"));
    };

    run.scene("27. a registered rotation: blocked (29) without the receipt, executes with it");
    give(run);
    let (i, pass) = rotation(&mut c, run, "rotate the upgrade authority vault → payer");
    run.wait_note(p_delay() + 5);
    run.send(&format!("#{i} execute after the hold, no registration (expects blocked, reason 29)"), &[execute_ix(&o, i, &pass, None)], &[], Expect::Log("reason 29"));
    auth_is(run, "upgrade authority is still the vault", o.vault);
    let exp = run.chain.now() + 3600;
    run.send(&format!("registrar register_rotation #{i} (expires in 1 h, emits RotationRegistered)"), &[register_rotation_ix(&reg.pubkey(), &o, i, &program, &payer, exp)], &[&reg], Expect::Log("Program data:"));
    let mut with = pass.clone();
    with.push(AccountMeta::new_readonly(rotation_receipt(&o, i), false));
    run.send(&format!("#{i} execute with the receipt as the last account"), &[execute_ix(&o, i, &with, None)], &[], Expect::Ok);
    let s = status(run, &o, i);
    run.check(&format!("#{i} proposal status"), s.starts_with("Executed"), s);
    auth_is(run, "upgrade authority moved to the successor (payer)", payer);
    run.send(&format!("registrar close_rotation #{i} (rent back, emits RotationClosed)"), &[close_rotation_ix(&reg.pubkey(), &o, i)], &[&reg], Expect::Log("Program data:"));

    run.scene("28. an expired registration blocks (29); close and register again, then it executes");
    give(run);
    let (i, pass) = rotation(&mut c, run, "rotate the upgrade authority vault → payer");
    let exp = run.chain.now() + 20;
    run.send(&format!("registrar register_rotation #{i} (expires in 20 s)"), &[register_rotation_ix(&reg.pubkey(), &o, i, &program, &payer, exp)], &[&reg], Expect::Ok);
    run.wait_note(30.max(p_delay() + 5));
    let mut with = pass.clone();
    with.push(AccountMeta::new_readonly(rotation_receipt(&o, i), false));
    run.send(&format!("#{i} execute with the expired receipt (expects blocked, reason 29)"), &[execute_ix(&o, i, &with, None)], &[], Expect::Log("reason 29"));
    auth_is(run, "upgrade authority is still the vault", o.vault);
    let exp = run.chain.now() + 3600;
    run.send(&format!("registrar registers #{i} again without closing (expects already in use)"), &[register_rotation_ix(&reg.pubkey(), &o, i, &program, &payer, exp)], &[&reg], Expect::Fail("already in use"));
    run.send(&format!("registrar close_rotation + register_rotation #{i} in one transaction"), &[close_rotation_ix(&reg.pubkey(), &o, i), register_rotation_ix(&reg.pubkey(), &o, i, &program, &payer, exp)], &[&reg], Expect::Ok);
    run.send(&format!("#{i} execute with the new receipt"), &[execute_ix(&o, i, &with, None)], &[], Expect::Ok);
    auth_is(run, "upgrade authority moved to the successor (payer)", payer);
    run.send(&format!("registrar close_rotation #{i}"), &[close_rotation_ix(&reg.pubkey(), &o, i)], &[&reg], Expect::Ok);

    run.scene("29. other authority changes stay rejected under \"registered rotation only\" (program upgrade)");
    let buffer = Keypair::new().pubkey();
    let upgrade = Instruction {
        program_id: LOADER_V3,
        accounts: vec![
            AccountMeta::new(pd, false), AccountMeta::new(program, false), AccountMeta::new(buffer, false), AccountMeta::new(payer, false),
            AccountMeta::new_readonly(RENT_SYSVAR, false), AccountMeta::new_readonly(CLOCK_SYSVAR, false), AccountMeta::new_readonly(o.vault, true),
        ],
        data: 3u32.to_le_bytes().to_vec(),
    };
    let (i, _) = c.propose(run, "program Upgrade from a buffer (loader 3)", &[upgrade], true);
    c.review(run, i, "Rejected");
    let rv = run.chain.account(&o.record(i)).map(|a| ReviewView::parse(&a.1));
    run.check(&format!("#{i} review record: Reject, reason 1 (AuthChange)"), matches!(&rv, Some(Ok(r)) if r.verdict == 2 && r.reason == 1), rv_text(&rv));
    run.send(&format!("registrar register_rotation #{i} for the Upgrade proposal (expects 6018)"), &[register_rotation_ix(&reg.pubkey(), &o, i, &program, &payer, exp)], &[&reg], Expect::Fail("6018"));

    run.scene("30. left waiting for kova watch: one registered rotation, one without registration");
    give(run);
    let (a, _) = rotation(&mut c, run, "rotation A (will be registered, left waiting)");
    let exp_a = run.chain.now() + 7 * 86_400;
    run.send(&format!("registrar register_rotation #{a} (expires in 7 days)"), &[register_rotation_ix(&reg.pubkey(), &o, a, &program, &payer, exp_a)], &[&reg], Expect::Ok);
    let (b, _) = rotation(&mut c, run, "rotation B (no registration, left waiting)");
    run.note(format!("left for kova watch on {}: #{a} registered (expires unix {exp_a}), #{b} not registered. The target program's upgrade authority stays with vault {}", o.ms, o.vault));
}

#[path = "../attacks_v1v2.rs"]
mod attacks_v1v2;

impl<'a> Run<'a> {
    fn wait_note(&mut self, secs: i64) {
        // KOVA_DEVNET_LONG_WAIT=1 (12-05): wait up to 2 h of real time on devnet instead of skipping
        let long_ok = std::env::var("KOVA_DEVNET_LONG_WAIT").map(|v| v == "1").unwrap_or(false) && secs <= 7200;
        if secs > 3600 && self.chain.name() == "devnet" && !long_ok {
            println!("  -- (devnet: {secs} s wait skipped) --");
            self.note(format!("devnet: {secs} 초 대기를 생략하고 다음 단계로 갔다"));
            return;
        }
        println!("  -- wait {secs} s --");
        self.chain.wait(secs);
    }
}

// ---------------------------------------------------------------- report + state

fn report(run: &Run, title: &str, path: &str) {
    let pass = run.steps.iter().filter(|s| s.pass).count();
    // dev runs get their own file and a marked title, so they never pass for production numbers
    let (title, path) = if dev() { (format!("{title} — 개발 모드(대기 단축)"), path.replace("07-live-", "07-live-dev-")) } else { (title.to_string(), path.to_string()) };
    // second program (production-floor build) gets its own files
    let (title, path) = if prod_id() { (format!("{title} (둘째 프로그램, 운영 하한)"), path.replace("07-live-devnet", "07-live-devnet-prod")) } else { (title, path) };
    let path = path.as_str();
    let mut md = format!("# {title}\n\nchain: {} · steps {} · pass {} · fail {}\n\n", run.chain.name(), run.steps.len(), pass, run.steps.len() - pass);
    md.push_str(&format!("Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard {}\n\n", guard()));
    if dev() {
        let f = floors();
        md.push_str(&format!("> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 {} 초, 탈출 {} 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.\n\n", f.delay_secs, f.exit_delay_secs));
    }
    for n in &run.notes {
        md.push_str(&format!("- {n}\n"));
    }
    let mut scene = String::new();
    for s in &run.steps {
        if s.scene != scene {
            scene = s.scene.clone();
            md.push_str(&format!("\n## {scene}\n\n| | step | CU | detail | tx |\n|---|---|---|---|---|\n"));
        }
        let link = s.link.as_ref().filter(|_| s.cu > 0 || !s.detail.is_empty() || s.pass).map(|l| format!("[tx]({l})")).unwrap_or_default();
        md.push_str(&format!("| {} | {} | {} | {} | {} |\n", if s.pass { "✅" } else { "❌" }, s.label, if s.cu > 0 { s.cu.to_string() } else { String::new() }, s.detail.replace('|', "/"), link));
    }
    std::fs::write(path, md).expect("write report");
    println!("\nreport: {path}  ({pass}/{} pass)", run.steps.len());
}

fn read_key(path: &str) -> Keypair {
    let s = std::fs::read_to_string(path).unwrap_or_else(|_| panic!("missing {path}"));
    let v: Vec<u8> = serde_json::from_str(&s).unwrap();
    Keypair::try_from(v.as_slice()).unwrap()
}

fn save_state(c: &Ctx, bad: u64, good: u64, ready_hint: i64) {
    let st = json!({
        "multisig_create_key_note": "derive the multisig from ms",
        "ms": c.o.ms.to_string(), "vault": c.o.vault.to_string(), "guard_signer": c.o.guard_signer.to_string(), "config": c.o.config.to_string(),
        "human": c.human.to_bytes().to_vec(), "attester": c.attester.to_bytes().to_vec(),
        "bad": bad, "good": good, "next": c.next, "exit_ready_after": ready_hint,
    });
    std::fs::write(state_path(), serde_json::to_string_pretty(&st).unwrap()).unwrap();
}

fn load_state() -> (Ctx, u64, u64, i64) {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(state_path()).expect("run phase 1 first")).unwrap();
    let addr = |k: &str| Address::from_str(v[k].as_str().unwrap()).unwrap();
    let kp = |k: &str| Keypair::try_from(v[k].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect::<Vec<_>>().as_slice()).unwrap();
    let o = Outer { ms: addr("ms"), vault: addr("vault"), guard_signer: addr("guard_signer"), config: addr("config") };
    (Ctx { o, human: kp("human"), attester: kp("attester"), next: v["next"].as_u64().unwrap() }, v["bad"].as_u64().unwrap(), v["good"].as_u64().unwrap(), v["exit_ready_after"].as_i64().unwrap())
}

fn exit_pair(run: &Run) -> (u64, u64) {
    let n = run.notes.iter().rev().find(|n| n.contains("exit proposals")).unwrap();
    let nums: Vec<u64> = n.split('#').skip(1).map(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap()).collect();
    (nums[0], nums[1])
}

fn main() {
    if prod_id() && dev() {
        eprintln!("KOVA_PROD_ID=1 is the production-floor program: do not combine it with KOVA_DEV=1");
        std::process::exit(1);
    }
    let mode = std::env::args().nth(1).unwrap_or_else(|| "local".into());
    let date = std::env::var("KOVA_RUN_DATE").unwrap_or_else(|_| "run".into());
    match mode.as_str() {
        "local" => {
            let mut svm = litesvm::LiteSVM::new();
            svm.add_program_from_file(SQUADS, "fixtures/squads_v4.so").expect("fixtures/squads_v4.so");
            check_build(&std::fs::read("target/deploy/kova_guard.so").expect("target/deploy/kova_guard.so"), "target/deploy/kova_guard.so");
            svm.add_program_from_file(guard(), "target/deploy/kova_guard.so").expect("target/deploy/kova_guard.so");
            // Squads global program_config, copied from devnet (fee 0)
            let pc = B64.decode(std::fs::read_to_string("fixtures/squads_program_config_devnet.b64").expect("program config fixture").trim()).unwrap();
            let lamports = svm.minimum_balance_for_rent_exemption(pc.len());
            svm.set_account(pda(&[b"multisig", b"program_config"], &SQUADS), solana_account::Account { lamports, data: pc, owner: SQUADS, executable: false, rent_epoch: 0 }).unwrap();
            let payer = Keypair::new();
            svm.airdrop(&payer.pubkey(), 20 * SOL).unwrap();
            let mut chain = Local { svm };
            let mut run = Run { chain: &mut chain, payer, steps: vec![], scene: String::new(), notes: vec![] };
            let mut c = phase1(&mut run);
            let (bad, good) = exit_pair(&run);
            run.wait_note(p_exit() + 1);
            phase2(&mut run, &mut c, bad, good);
            phase3(&mut run);
            phase4(&mut run);
            phase5(&mut run);
            phase6(&mut run);
            report(&run, "KOVA live scenes — local LiteSVM (real Squads instructions)", &format!("docs/research/07-live-local-{date}.md"));
        }
        "attacks" => {
            // verification V1/V2 (2026-12-03): attack scenes, local LiteSVM only
            let mut svm = litesvm::LiteSVM::new();
            svm.add_program_from_file(SQUADS, "fixtures/squads_v4.so").expect("fixtures/squads_v4.so");
            check_build(&std::fs::read("target/deploy/kova_guard.so").expect("target/deploy/kova_guard.so"), "target/deploy/kova_guard.so");
            svm.add_program_from_file(guard(), "target/deploy/kova_guard.so").expect("target/deploy/kova_guard.so");
            let pc = B64.decode(std::fs::read_to_string("fixtures/squads_program_config_devnet.b64").expect("program config fixture").trim()).unwrap();
            let lamports = svm.minimum_balance_for_rent_exemption(pc.len());
            svm.set_account(pda(&[b"multisig", b"program_config"], &SQUADS), solana_account::Account { lamports, data: pc, owner: SQUADS, executable: false, rent_epoch: 0 }).unwrap();
            let payer = Keypair::new();
            svm.airdrop(&payer.pubkey(), 50 * SOL).unwrap();
            let mut chain = Local { svm };
            let mut run = Run { chain: &mut chain, payer, steps: vec![], scene: String::new(), notes: vec![] };
            attacks_v1v2::all(&mut run);
            report(&run, "KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)", &format!("docs/research/10-v1-v2-attacks-run-{date}.md"));
        }
        "rotation" => {
            // registered rotation scenes 26 to 30 (12-04 change), local LiteSVM. The target
            // program is a ProgramData account written here with the payer as upgrade authority.
            let mut svm = litesvm::LiteSVM::new();
            svm.add_program_from_file(SQUADS, "fixtures/squads_v4.so").expect("fixtures/squads_v4.so");
            check_build(&std::fs::read("target/deploy/kova_guard.so").expect("target/deploy/kova_guard.so"), "target/deploy/kova_guard.so");
            svm.add_program_from_file(guard(), "target/deploy/kova_guard.so").expect("target/deploy/kova_guard.so");
            let pc = B64.decode(std::fs::read_to_string("fixtures/squads_program_config_devnet.b64").expect("program config fixture").trim()).unwrap();
            let lamports = svm.minimum_balance_for_rent_exemption(pc.len());
            svm.set_account(pda(&[b"multisig", b"program_config"], &SQUADS), solana_account::Account { lamports, data: pc, owner: SQUADS, executable: false, rent_epoch: 0 }).unwrap();
            let payer = Keypair::new();
            svm.airdrop(&payer.pubkey(), 20 * SOL).unwrap();
            let program = Address::new_unique();
            let mut pdata = Writer::default();
            pdata.u32(3).u64(0).u8(1).bytes(payer.pubkey().as_ref());
            let lamports = svm.minimum_balance_for_rent_exemption(pdata.0.len());
            svm.set_account(pda(&[program.as_ref()], &LOADER_V3), solana_account::Account { lamports, data: pdata.0, owner: LOADER_V3, executable: false, rent_epoch: 0 }).unwrap();
            let mut chain = Local { svm };
            let mut run = Run { chain: &mut chain, payer, steps: vec![], scene: String::new(), notes: vec![] };
            run.note("로컬: 대상 프로그램의 ProgramData 계정(업그레이드 권한 = 지불자)을 직접 써 넣었다. 권한 교체 명령은 실제 loader가 처리한다".into());
            phase7(&mut run, program);
            report(&run, "KOVA live scenes — local LiteSVM, registered program-authority rotation (scenes 26-30)", &format!("docs/research/07-live-local-rotation-{date}.md"));
        }
        "devnet-rotation" | "devnet-attacks" => {
            let url = std::env::var("KOVA_DEVNET_RPC").unwrap_or_else(|_| "https://api.devnet.solana.com".into());
            let mut chain = Rpc { url, agent: ureq::AgentBuilder::new().timeout(Duration::from_secs(60)).user_agent("kova-live/0.1").build() };
            let payer = read_key(".keys/devnet-payer.json");
            let bal = chain.account(&payer.pubkey()).map(|a| a.0).unwrap_or(0);
            println!("payer {} balance {}", payer.pubkey(), sol(bal));
            let bin = deployed_guard(&mut chain);
            check_build(&bin, &format!("devnet {}", guard()));
            let mut run = Run { chain: &mut chain, payer, steps: vec![], scene: String::new(), notes: vec![] };
            if mode == "devnet-rotation" {
                // an upgradeable program deployed on devnet whose upgrade authority is the payer
                let program = Address::from_str(&std::env::var("KOVA_ROTATION_PROGRAM").expect("KOVA_ROTATION_PROGRAM = upgradeable program id (upgrade authority = payer)")).expect("program id");
                phase7(&mut run, program);
                report(&run, "KOVA live scenes — devnet registered program-authority rotation (scenes 26-30)", &format!("docs/research/07-live-devnet-rotation-{date}.md"));
            } else {
                attacks_v1v2::devnet_subset(&mut run);
                let path = if dev() { format!("docs/research/10-v1-v2-attacks-dev-devnet-{date}.md") } else { format!("docs/research/10-v1-v2-attacks-devnet-{date}.md") };
                report(&run, "KOVA attack scenes on devnet (subset: H1, H3, M1, V2-05, B-H1, B-M2, D-M5-inner, D-V2-20-inner)", &path);
            }
        }
        "devnet" | "devnet-exit" | "devnet-extra" | "devnet-modules" | "devnet-exit-demo" => {
            let url = std::env::var("KOVA_DEVNET_RPC").unwrap_or_else(|_| "https://api.devnet.solana.com".into());
            let mut chain = Rpc { url, agent: ureq::AgentBuilder::new().timeout(Duration::from_secs(60)).user_agent("kova-live/0.1").build() };
            let payer = read_key(".keys/devnet-payer.json");
            let bal = chain.account(&payer.pubkey()).map(|a| a.0).unwrap_or(0);
            println!("payer {} balance {}", payer.pubkey(), sol(bal));
            let bin = deployed_guard(&mut chain);
            check_build(&bin, &format!("devnet {}", guard()));
            let mut run = Run { chain: &mut chain, payer, steps: vec![], scene: String::new(), notes: vec![] };
            if mode == "devnet-exit-demo" {
                // scene 25 on a fresh multisig: request, a stranger's review is refused, wait, exit.
                // Only in development mode: the production 24 h wait is not run inside one process.
                if !dev() {
                    eprintln!("devnet-exit-demo needs KOVA_DEV=1 and a dev guard deploy (exit wait 120 s)");
                    std::process::exit(1);
                }
                phase6(&mut run);
                report(&run, "KOVA live scenes — devnet exit path and griefing (scene 25)", &format!("docs/research/07-live-devnet-exit-demo-{date}.md"));
            } else if mode == "devnet-modules" {
                phase4(&mut run);
                phase5(&mut run);
                report(&run, "KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE", &format!("docs/research/07-live-devnet-modules-{date}.md"));
            } else if mode == "devnet-extra" {
                phase3(&mut run);
                report(&run, "KOVA live scenes — devnet extra cases", &format!("docs/research/07-live-devnet-extra-{date}.md"));
            } else if mode == "devnet" {
                let c = phase1(&mut run);
                let (bad, good) = exit_pair(&run);
                let ready = run.chain.now() + p_exit() + 30;
                save_state(&c, bad, good, ready);
                if dev() {
                    // dev mode: the exit wait is minutes, so phase 2 runs in the same report
                    let mut c = c;
                    run.wait_note(p_exit() + 30);
                    phase2(&mut run, &mut c, bad, good);
                    report(&run, "KOVA live scenes — devnet phase 1 + 2 (exit)", &format!("docs/research/07-live-devnet-{date}.md"));
                } else {
                    run.note(format!("phase 2 (exit) can run after unix {ready}"));
                    report(&run, "KOVA live scenes — devnet phase 1", &format!("docs/research/07-live-devnet-{date}.md"));
                }
            } else {
                let (mut c, bad, good, ready) = load_state();
                let now = run.chain.now();
                if now < ready {
                    println!("exit delay not over yet: {} s left", ready - now);
                    std::process::exit(3);
                }
                phase2(&mut run, &mut c, bad, good);
                report(&run, "KOVA live scenes — devnet phase 2 (exit)", &format!("docs/research/07-live-devnet-exit-{date}.md"));
            }
        }
        _ => {
            eprintln!("usage: live [local|attacks|rotation|devnet|devnet-exit|devnet-extra|devnet-modules|devnet-exit-demo|devnet-rotation|devnet-attacks]");
            std::process::exit(1);
        }
    }
}

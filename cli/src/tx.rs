//! Squads v4 and KOVA guard instructions, keypair files and sending (12-12).
//! The builders are copied from the harness (`harness/src/bin/live.rs`), which is left as is.
//! Key file contents are never printed.

use crate::rpc::Rpc;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use kova_rules::borsh::Writer;
use kova_rules::squads::{ConfigAction, VaultTransaction, IX_PROPOSAL_APPROVE};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use solana_address::Address;
use solana_hash::Hash;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_transaction::Transaction;
use std::str::FromStr;
use std::time::{Duration, Instant};

pub const SQUADS: Address = Address::from_str_const("SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf");
pub const SYSTEM: Address = Address::from_str_const("11111111111111111111111111111111");
pub const IX_SYSVAR: Address = Address::from_str_const("Sysvar1nstructions1111111111111111111111111");
pub const LAMPORTS: u64 = 1_000_000_000;

pub const GENESIS_MAINNET: &str = "5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d";
pub const GENESIS_DEVNET: &str = "EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG";
pub const GENESIS_TESTNET: &str = "4uhcVJyU9pJkvQyS88uRDiswHXSCkY3zQawwpjk2NsNY";

pub fn anchor_disc(name: &str) -> [u8; 8] {
    let h = Sha256::digest(format!("global:{name}").as_bytes());
    h[..8].try_into().unwrap()
}

pub fn pda(seeds: &[&[u8]], program: &Address) -> Address {
    Address::find_program_address(seeds, program).0
}

pub fn sol(l: u64) -> String {
    format!("{:.6} SOL", l as f64 / LAMPORTS as f64)
}

/// "0.25" → lamports (at most 9 decimals)
pub fn parse_sol(s: &str) -> Result<u64, String> {
    let bad = || format!("SOL 값 오류: {s}");
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    if int.is_empty() && frac.is_empty() || frac.len() > 9 || !int.chars().chain(frac.chars()).all(|c| c.is_ascii_digit()) {
        return Err(bad());
    }
    let i: u64 = if int.is_empty() { 0 } else { int.parse().map_err(|_| bad())? };
    let f: u64 = if frac.is_empty() { 0 } else { format!("{frac:0<9}").parse().map_err(|_| bad())? };
    i.checked_mul(LAMPORTS).and_then(|v| v.checked_add(f)).ok_or_else(bad)
}

/// Solana CLI keypair file (JSON array of 64 bytes). The content is never printed.
pub fn read_keypair(path: &str) -> Result<Keypair, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("키 파일을 읽지 못했어요 ({path}): {e}"))?;
    let bytes: Vec<u8> = serde_json::from_str(text.trim()).map_err(|_| format!("키 파일 형식이 아니에요 ({path}): 64바이트 JSON 배열이어야 해요"))?;
    if bytes.len() != 64 {
        return Err(format!("키 파일 형식이 아니에요 ({path}): 64바이트 JSON 배열이어야 해요"));
    }
    Keypair::try_from(&bytes[..]).map_err(|_| format!("키 파일의 키가 올바르지 않아요 ({path})"))
}

// ---------------------------------------------------------------- outer multisig addresses

#[derive(Clone)]
pub struct Outer {
    pub ms: Address,
    pub vault: Address,
    pub guard: Address,
    pub guard_signer: Address,
    pub config: Address,
    /// execute-time book (layout 3, 12-12)
    pub book: Address,
}

impl Outer {
    pub fn from_create_key(create_key: &Address, guard: &Address) -> Self {
        Self::at(pda(&[b"multisig", b"multisig", create_key.as_ref()], &SQUADS), guard)
    }
    pub fn at(ms: Address, guard: &Address) -> Self {
        Outer {
            ms,
            vault: pda(&[b"multisig", ms.as_ref(), b"vault", &[0]], &SQUADS),
            guard: *guard,
            guard_signer: pda(&[b"signer", ms.as_ref()], guard),
            config: pda(&[b"guard", ms.as_ref()], guard),
            book: pda(&[b"book", ms.as_ref()], guard),
        }
    }
    pub fn vault_at(&self, index: u8) -> Address {
        pda(&[b"multisig", self.ms.as_ref(), b"vault", &[index]], &SQUADS)
    }
    pub fn tx(&self, i: u64) -> Address {
        pda(&[b"multisig", self.ms.as_ref(), b"transaction", &i.to_le_bytes()], &SQUADS)
    }
    pub fn proposal(&self, i: u64) -> Address {
        pda(&[b"multisig", self.ms.as_ref(), b"transaction", &i.to_le_bytes(), b"proposal"], &SQUADS)
    }
    pub fn record(&self, i: u64) -> Address {
        pda(&[b"review", self.config.as_ref(), &i.to_le_bytes()], &self.guard)
    }
    pub fn rotation_receipt(&self, i: u64) -> Address {
        pda(&[b"rotation", self.config.as_ref(), &i.to_le_bytes()], &self.guard)
    }
}

// ---------------------------------------------------------------- Squads instructions

/// Squads fee treasury from the global program config.
pub fn treasury(rpc: &Rpc) -> Result<Address, String> {
    let pc = pda(&[b"multisig", b"program_config"], &SQUADS);
    let a = rpc.account(&pc)?.ok_or("Squads 전역 설정 계정이 없어요. 이 클러스터에 Squads v4가 없어요")?;
    if a.data.len() < 80 {
        return Err("Squads 전역 설정 계정을 해석하지 못했어요".into());
    }
    Ok(Address::new_from_array(a.data[48..80].try_into().unwrap()))
}

/// Squads `multisig_create_v2`, autonomous (no config authority), no rent collector.
pub fn multisig_create_ix(creator: &Address, create_key: &Address, ms: &Address, treasury: &Address, threshold: u16, time_lock: u32, members: &[(Address, u8)]) -> Instruction {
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

/// Instructions signed by `vault` → Squads TransactionMessage bytes (no lookup tables).
pub fn compile_vault_message(vault: &Address, ixs: &[Instruction]) -> Vec<u8> {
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
    m.push(0);
    m
}

pub fn vault_tx_create_ix(o: &Outer, index: u64, vault_index: u8, creator: &Address, rent_payer: &Address, message: &[u8]) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("vault_transaction_create")).u8(vault_index).u8(0).vec_u8(message).u8(0);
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

/// Config actions the CLI can propose: member add/remove, threshold, time lock.
pub fn config_tx_create_ix(o: &Outer, index: u64, creator: &Address, rent_payer: &Address, actions: &[ConfigAction]) -> Result<Instruction, String> {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("config_transaction_create")).u32(actions.len() as u32);
    for a in actions {
        match a {
            ConfigAction::AddMember(m) => {
                w.u8(0).bytes(&m.key).u8(m.mask);
            }
            ConfigAction::RemoveMember(k) => {
                w.u8(1).bytes(k);
            }
            ConfigAction::ChangeThreshold(t) => {
                w.u8(2).u16(*t);
            }
            ConfigAction::SetTimeLock(t) => {
                w.u8(3).u32(*t);
            }
            _ => return Err("이 설정 변경은 CLI로 만들 수 없어요".into()),
        }
    }
    w.u8(0);
    Ok(Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new(o.ms, false),
            AccountMeta::new(o.tx(index), false),
            AccountMeta::new_readonly(*creator, true),
            AccountMeta::new(*rent_payer, true),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: w.0,
    })
}

pub fn proposal_create_ix(o: &Outer, index: u64, creator: &Address, rent_payer: &Address) -> Instruction {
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

pub fn approve_ix(o: &Outer, member: &Address, index: u64) -> Instruction {
    let mut data = IX_PROPOSAL_APPROVE.to_vec();
    data.push(0);
    Instruction {
        program_id: SQUADS,
        accounts: vec![AccountMeta::new_readonly(o.ms, false), AccountMeta::new(*member, true), AccountMeta::new(o.proposal(index), false)],
        data,
    }
}

pub fn transfer_ix(from: &Address, to: &Address, lamports: u64) -> Instruction {
    let mut data = 2u32.to_le_bytes().to_vec();
    data.extend_from_slice(&lamports.to_le_bytes());
    Instruction { program_id: SYSTEM, accounts: vec![AccountMeta::new(*from, true), AccountMeta::new(*to, false)], data }
}

/// Accounts Squads needs after the fixed ones at vault execute, in message key order.
/// `None` when the message uses address lookup tables (not handled by the CLI).
pub fn vault_execute_accounts(vt: &VaultTransaction) -> Option<Vec<AccountMeta>> {
    let m = &vt.message;
    if !m.address_table_lookups.is_empty() {
        return None;
    }
    let ns = m.num_signers as usize;
    let nws = m.num_writable_signers as usize;
    let nwn = m.num_writable_non_signers as usize;
    Some(
        m.account_keys
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let w = if i < ns { i < nws } else { i < ns + nwn };
                let a = Address::new_from_array(*k);
                if w { AccountMeta::new(a, false) } else { AccountMeta::new_readonly(a, false) }
            })
            .collect(),
    )
}

// ---------------------------------------------------------------- guard instructions

#[derive(Clone, Debug)]
pub struct PolicyArgs {
    /// M-AUTH response: 0 reject, 1 delay, 2 registered rotation only
    pub auth_response: u8,
    pub delay_secs: i64,
    pub exit_delay_secs: i64,
    pub proof_threshold: u64,
    pub cap_window_secs: i64,
    pub cap_lamports: u64,
    pub new_dest_cap_lamports: u64,
    /// F8 (12-12): per-token caps in the mint's own units, at most four
    pub token_caps: Vec<kova_rules::decide::TokenCap>,
    /// F8 option (off unless asked): a token outside `token_caps` always needs the proof
    pub unlisted_token_proof: bool,
}

impl PolicyArgs {
    /// All modules enforce (mode 2). The guard refuses values below its floors (BelowFloor)
    /// and auth_response outside 0..=2 (PolicyValueInvalid, 6019).
    pub fn to_rules(&self) -> kova_rules::decide::Policy {
        use kova_rules::decide::{AuthResponse, Mode, Policy};
        Policy {
            m_auth: Mode::Enforce,
            auth_response: AuthResponse::from_wire(self.auth_response),
            m_owner: Mode::Enforce,
            m_config: Mode::Enforce,
            m_proof: Mode::Enforce,
            m_cap: Mode::Enforce,
            m_token: Mode::Enforce,
            m_lookalike: Mode::Enforce,
            delay_secs: self.delay_secs,
            exit_delay_secs: self.exit_delay_secs,
            min_time_lock: 0,
            proof_threshold: self.proof_threshold,
            cap_window_secs: self.cap_window_secs,
            cap_lamports: self.cap_lamports,
            new_dest_cap_lamports: self.new_dest_cap_lamports,
            token_caps: self.token_caps.clone(),
            unlisted_token_proof: self.unlisted_token_proof,
        }
    }
}

/// `initialize` (layout 3): payer, customer (signs), multisig, config, guard signer, system,
/// book. No protocols. Data from the shared encoder (kova_rules::guard_ix).
pub fn guard_init_ix(o: &Outer, payer: &Address, customer: &Address, authority: &Address, attester: &Address, p: &PolicyArgs) -> Instruction {
    Instruction {
        program_id: o.guard,
        accounts: vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new_readonly(*customer, true),
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new(o.config, false),
            AccountMeta::new_readonly(o.guard_signer, false),
            AccountMeta::new_readonly(SYSTEM, false),
            AccountMeta::new(o.book, false),
        ],
        data: kova_rules::guard_ix::initialize_data(&p.to_rules(), &authority.to_bytes(), &attester.to_bytes(), &[]),
    }
}

pub fn review_ix(o: &Outer, payer: &Address, index: u64) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("review")).u64(index);
    Instruction {
        program_id: o.guard,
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

/// `execute` without an attester proof (layout 3): the record is written (block reason, F15),
/// the sender pays rent a config change needs (F16), the book holds the window log (F7).
pub fn execute_ix(o: &Outer, index: u64, pass: &[AccountMeta], payer: &Address) -> Instruction {
    let mut accounts = vec![
        AccountMeta::new(o.config, false),
        AccountMeta::new(o.ms, false),
        AccountMeta::new(o.proposal(index), false),
        AccountMeta::new_readonly(o.tx(index), false),
        AccountMeta::new(o.record(index), false),
        AccountMeta::new_readonly(o.guard_signer, false),
        AccountMeta::new_readonly(SQUADS, false),
        AccountMeta::new_readonly(IX_SYSVAR, false),
        AccountMeta::new(*payer, true),
        AccountMeta::new_readonly(SYSTEM, false),
        AccountMeta::new(o.book, false),
    ];
    accounts.extend_from_slice(pass);
    Instruction { program_id: o.guard, accounts, data: kova_rules::guard_ix::execute_data(index, None) }
}

/// An instruction as JSON, for a user to put into an inner multisig proposal.
pub fn ix_json(ix: &Instruction) -> Value {
    json!({
        "program_id": ix.program_id.to_string(),
        "accounts": ix.accounts.iter().map(|a| json!({"pubkey": a.pubkey.to_string(), "is_signer": a.is_signer, "is_writable": a.is_writable})).collect::<Vec<_>>(),
        "data_base64": B64.encode(&ix.data),
    })
}

// ---------------------------------------------------------------- cluster and sending

pub enum Cluster {
    Devnet,
    Testnet,
    Other,
}

impl Cluster {
    pub fn name(&self) -> &'static str {
        match self {
            Cluster::Devnet => "devnet",
            Cluster::Testnet => "testnet",
            Cluster::Other => "알 수 없는 클러스터(로컬 검증기 등)",
        }
    }
    pub fn explorer(&self, sig: &str) -> Option<String> {
        match self {
            Cluster::Devnet => Some(format!("https://explorer.solana.com/tx/{sig}?cluster=devnet")),
            Cluster::Testnet => Some(format!("https://explorer.solana.com/tx/{sig}?cluster=testnet")),
            Cluster::Other => None,
        }
    }
}

/// Signing commands refuse mainnet: checked by genesis hash, not by the URL text.
pub fn cluster_for_signing(rpc: &Rpc) -> Result<Cluster, String> {
    let g = rpc.call("getGenesisHash", json!([]))?;
    let g = g.as_str().ok_or("getGenesisHash 결과가 문자열이 아님")?;
    match g {
        GENESIS_MAINNET => Err("메인넷 RPC예요. 거래를 보내는 명령(install, propose, crank)은 지금 메인넷에서 쓰지 않아요(감사 전). devnet RPC를 지정하세요".into()),
        GENESIS_DEVNET => Ok(Cluster::Devnet),
        GENESIS_TESTNET => Ok(Cluster::Testnet),
        _ => Ok(Cluster::Other),
    }
}

pub struct Sent {
    pub sig: String,
    pub ok: bool,
    pub err: String,
    pub logs: Vec<String>,
    pub cu: u64,
    pub fee: u64,
    /// accounts that had 0 lamports before and some after: (address, lamports)
    pub created: Vec<(Address, u64)>,
}

impl Sent {
    pub fn blocked_reason(&self) -> Option<u8> {
        self.logs.iter().find_map(|l| l.split("kova: execute blocked, reason ").nth(1).and_then(|r| r.trim().parse().ok()))
    }
}

pub fn blockhash(rpc: &Rpc) -> Result<Hash, String> {
    let v = rpc.call("getLatestBlockhash", json!([{"commitment": "confirmed"}]))?;
    let s = v["value"]["blockhash"].as_str().ok_or("blockhash 없음")?;
    Hash::from_str(s).map_err(|e| format!("blockhash 해석 실패: {e}"))
}

/// Sign, send with preflight, wait for confirmation, read fee, CU and new accounts.
pub fn send(rpc: &Rpc, ixs: &[Instruction], payer: &Keypair, extra: &[&Keypair]) -> Result<Sent, String> {
    let bh = blockhash(rpc)?;
    let mut signers: Vec<&Keypair> = vec![payer];
    for k in extra {
        if k.pubkey() != payer.pubkey() {
            signers.push(k);
        }
    }
    let tx = Transaction::new(&signers, Message::new(ixs, Some(&payer.pubkey())), bh);
    let sig = tx.signatures[0].to_string();
    let raw = B64.encode(bincode::serialize(&tx).map_err(|e| format!("거래 직렬화 실패: {e}"))?);
    rpc.call("sendTransaction", json!([raw, {"encoding": "base64", "preflightCommitment": "confirmed", "maxRetries": 5}]))
        .map_err(|e| format!("거래 전송 실패: {e}"))?;
    let start = Instant::now();
    let wait = std::env::var("KOVA_CONFIRM_POLL_MS").ok().and_then(|s| s.parse().ok()).unwrap_or(1500u64);
    loop {
        std::thread::sleep(Duration::from_millis(wait));
        let v = rpc.call("getTransaction", json!([sig, {"encoding": "json", "commitment": "confirmed", "maxSupportedTransactionVersion": 0}]))?;
        if !v.is_null() {
            let meta = &v["meta"];
            let logs = meta["logMessages"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let keys: Vec<Address> = v["transaction"]["message"]["accountKeys"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_str().and_then(|s| Address::from_str(s).ok())).collect())
                .unwrap_or_default();
            let pre = meta["preBalances"].as_array().cloned().unwrap_or_default();
            let post = meta["postBalances"].as_array().cloned().unwrap_or_default();
            let created = keys
                .iter()
                .enumerate()
                .filter_map(|(i, k)| {
                    let (a, b) = (pre.get(i)?.as_u64()?, post.get(i)?.as_u64()?);
                    (a == 0 && b > 0).then_some((*k, b))
                })
                .collect();
            let ok = meta["err"].is_null();
            return Ok(Sent {
                sig,
                ok,
                err: if ok { String::new() } else { meta["err"].to_string() },
                logs,
                cu: meta["computeUnitsConsumed"].as_u64().unwrap_or(0),
                fee: meta["fee"].as_u64().unwrap_or(0),
                created,
            });
        }
        if start.elapsed() > Duration::from_secs(90) {
            return Err(format!("90초 안에 확인되지 않았어요 (서명 {sig})"));
        }
    }
}

/// One line per sent transaction: signature link, CU, fee and rent put into new accounts.
pub fn print_sent(label: &str, s: &Sent, cluster: &Cluster, not_rent: &[Address]) {
    let rent: u64 = s.created.iter().filter(|(k, _)| !not_rent.contains(k)).map(|(_, l)| l).sum();
    let state = if !s.ok {
        format!("실패 {}", s.err)
    } else if let Some(r) = s.blocked_reason() {
        format!("가드가 실행을 막음, 사유 {r} {}", kova_rules::guard_state::reason_name(r))
    } else {
        "성공".into()
    };
    println!("  {label}: {state}");
    println!("    거래 {}", cluster.explorer(&s.sig).unwrap_or_else(|| s.sig.clone()));
    println!("    CU {}, 수수료 {}, 새 계정 rent {}", s.cu, sol(s.fee), sol(rent));
    if !s.ok {
        for l in s.logs.iter().rev().take(4).rev() {
            println!("    {l}");
        }
    }
}

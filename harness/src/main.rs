//! KOVA harness — risk checks R1–R3 (docs/dev-spec-v0.2.md §6) on LiteSVM with the
//! real Squads v4 mainnet program binary and the KOVA guard SBF build.
//!
//! Usage: cargo run -p kova_harness -- <squads.so> <kova_guard.so>
//! Squads accounts are written directly (layout from docs/research/04) instead of going
//! through multisig_create_v2, which needs Squads' global program_config + fee treasury.

use kova_rules::borsh::Writer;
use kova_rules::squads::*;
use litesvm::LiteSVM;
use solana_account::Account;
use solana_address::Address;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_transaction::Transaction;

const SQUADS: Address = Address::from_str_const("SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf");
const GUARD: Address = Address::from_str_const("74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX");
const SYSTEM: Address = Address::from_str_const("11111111111111111111111111111111");
const STAKE: Address = Address::from_str_const("Stake11111111111111111111111111111111111111");
const IX_SYSVAR: Address = Address::from_str_const("Sysvar1nstructions1111111111111111111111111");
const SOL: u64 = 1_000_000_000;

fn anchor_disc(name: &str) -> [u8; 8] {
    let h = solana_sha256_hasher::hash(format!("global:{name}").as_bytes()).to_bytes();
    h[..8].try_into().unwrap()
}

fn pda(seeds: &[&[u8]], program: &Address) -> (Address, u8) {
    Address::find_program_address(seeds, program)
}

struct Outer {
    ms: Address,
    ms_bump: u8,
    create_key: Address,
    vault: Address,
    vault_bump: u8,
    guard_signer: Address,
    config: Address,
}

fn put(svm: &mut LiteSVM, key: Address, owner: Address, data: Vec<u8>, extra: usize) {
    let mut d = data;
    d.resize(d.len() + extra, 0);
    let lamports = svm.minimum_balance_for_rent_exemption(d.len());
    svm.set_account(key, Account { lamports, data: d, owner, executable: false, rent_epoch: 0 }).unwrap();
}

fn multisig_data(create_key: &Address, threshold: u16, time_lock: u32, tx_index: u64, bump: u8, mut members: Vec<(Address, u8)>) -> Vec<u8> {
    members.sort_by(|a, b| a.0.to_bytes().cmp(&b.0.to_bytes())); // Squads uses binary_search
    let mut w = Writer::default();
    w.bytes(&DISC_MULTISIG).bytes(&create_key.to_bytes()).bytes(&[0; 32]).u16(threshold).u32(time_lock).u64(tx_index).u64(0).u8(0).u8(bump);
    w.u32(members.len() as u32);
    for (k, m) in members {
        w.bytes(&k.to_bytes()).u8(m);
    }
    w.0
}

fn proposal_data(ms: &Address, index: u64, bump: u8) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&DISC_PROPOSAL).bytes(&ms.to_bytes()).u64(index).u8(1).i64(0).u8(bump).vec_keys(&[]).vec_keys(&[]).vec_keys(&[]);
    w.0
}

/// vault tx with one instruction; keys[0] = vault (writable signer)
fn vault_tx_data(ms: &Address, creator: &Address, index: u64, bump: u8, vault: Address, vault_bump: u8, program: Address, accts: &[(Address, bool)], data: &[u8]) -> Vec<u8> {
    // order: writable signers (vault), readonly signers, writable non-signers, readonly non-signers
    let mut ws = vec![];
    let mut ro = vec![];
    for (k, w) in accts {
        if *k == vault { continue } else if *w { ws.push(*k) } else { ro.push(*k) }
    }
    ro.push(program);
    // vault is the only signer (Squads signs it with invoke_signed)
    let mut keys = vec![vault];
    let wn: Vec<Address> = ws.into_iter().filter(|k| *k != vault).collect();
    keys.extend(wn.iter().copied());
    keys.extend(ro.iter().copied());
    let idx = |k: &Address| keys.iter().position(|x| x == k).unwrap() as u8;
    let mut w = Writer::default();
    w.bytes(&DISC_VAULT_TX).bytes(&ms.to_bytes()).bytes(&creator.to_bytes()).u64(index).u8(bump).u8(0).u8(vault_bump).vec_u8(&[]);
    w.u8(1).u8(1).u8(wn.len() as u8);
    w.vec_keys(&keys.iter().map(|k| k.to_bytes()).collect::<Vec<_>>());
    w.u32(1).u8(idx(&program));
    w.vec_u8(&accts.iter().map(|(k, _)| idx(k)).collect::<Vec<_>>());
    w.vec_u8(data);
    w.u32(0);
    w.0
}

fn setup_outer(svm: &mut LiteSVM, human: &Address, time_lock: u32) -> Outer {
    let create_key = Address::new_unique();
    let (ms, ms_bump) = pda(&[b"multisig", b"multisig", create_key.as_ref()], &SQUADS);
    let (vault, vault_bump) = pda(&[b"multisig", ms.as_ref(), b"vault", &[0]], &SQUADS);
    let (guard_signer, _) = pda(&[b"signer", ms.as_ref()], &GUARD);
    let (config, _) = pda(&[b"guard", ms.as_ref()], &GUARD);
    let data = multisig_data(&create_key, 2, time_lock, 0, ms_bump, vec![(*human, PERM_INITIATE | PERM_VOTE), (guard_signer, PERM_VOTE | PERM_EXECUTE)]);
    put(svm, ms, SQUADS, data, 32 * 4);
    // vault = system-owned, data-less PDA (airdrop faucet holds < 1M SOL, so set directly)
    svm.set_account(vault, Account { lamports: 2_000_000 * SOL, data: vec![], owner: SYSTEM, executable: false, rent_epoch: 0 }).unwrap();
    Outer { ms, ms_bump, create_key, vault, vault_bump, guard_signer, config }
}

fn policy_bytes(w: &mut Writer) {
    // PolicyData (demo): modes enforce, Reject, delay 60, exit 1 day, min_time_lock 0, proof 100 SOL, 1h window, cap 1,000 SOL, new-dest 50 SOL
    w.u8(2).u8(0).u8(2).u8(2).u8(2).u8(2).i64(60).i64(86_400).u32(0).u64(100 * SOL).i64(3600).u64(1000 * SOL).u64(50 * SOL).u8(2).u8(2); // + m_token, m_lookalike
}

fn send(svm: &mut LiteSVM, payer: &Keypair, ixs: &[Instruction], label: &str) -> Result<u64, String> {
    let tx = Transaction::new(&[payer], Message::new(ixs, Some(&payer.pubkey())), svm.latest_blockhash());
    let r = svm.send_transaction(tx);
    svm.expire_blockhash();
    match r {
        Ok(m) => {
            println!("  [ok]   {label}: {} CU", m.compute_units_consumed);
            for l in m.logs.iter().filter(|l| l.contains("kova:")) { println!("         {l}"); }
            Ok(m.compute_units_consumed)
        }
        Err(e) => {
            println!("  [fail] {label}: {:?}", e.err);
            for l in e.meta.logs.iter().rev().take(8).rev() {
                println!("         {l}");
            }
            Err(format!("{:?}", e.err))
        }
    }
}

/// `customer` signs (H1 fix 12-03): a Vote member of the outer multisig other than the guard.
fn init_ix(payer: &Address, customer: &Address, o: &Outer, policy_authority: &Address, attester: &Address) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("initialize"));
    policy_bytes(&mut w);
    w.bytes(&policy_authority.to_bytes()).bytes(&attester.to_bytes()).u32(0);
    Instruction {
        program_id: GUARD,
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

fn tx_keys(o: &Outer, index: u64) -> (Address, u8, Address, u8, Address) {
    let (tx, tb) = pda(&[b"multisig", o.ms.as_ref(), b"transaction", &index.to_le_bytes()], &SQUADS);
    let (pr, pb) = pda(&[b"multisig", o.ms.as_ref(), b"transaction", &index.to_le_bytes(), b"proposal"], &SQUADS);
    let (rec, _) = pda(&[b"review", o.config.as_ref(), &index.to_le_bytes()], &GUARD);
    (tx, tb, pr, pb, rec)
}

fn review_ix(payer: &Address, o: &Outer, index: u64) -> Instruction {
    let (tx, _, pr, _, rec) = tx_keys(o, index);
    let mut w = Writer::default();
    w.bytes(&anchor_disc("review")).u64(index);
    Instruction {
        program_id: GUARD,
        accounts: vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new(o.config, false),
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new(pr, false),
            AccountMeta::new_readonly(tx, false),
            AccountMeta::new(o.guard_signer, false),
            AccountMeta::new(rec, false),
            AccountMeta::new_readonly(SQUADS, false),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: w.0,
    }
}

fn human_vote_ix(human: &Address, o: &Outer, index: u64, approve: bool) -> Instruction {
    let (_, _, pr, _, _) = tx_keys(o, index);
    let mut data = if approve { IX_PROPOSAL_APPROVE } else { IX_PROPOSAL_REJECT }.to_vec();
    data.push(0);
    Instruction {
        program_id: SQUADS,
        accounts: vec![AccountMeta::new_readonly(o.ms, false), AccountMeta::new(*human, true), AccountMeta::new(pr, false)],
        data,
    }
}

fn execute_ix(o: &Outer, index: u64, passthrough: Vec<AccountMeta>) -> Instruction {
    let (tx, _, pr, _, rec) = tx_keys(o, index);
    let mut w = Writer::default();
    w.bytes(&anchor_disc("execute")).u64(index).u8(0); // proof: None
    let mut accounts = vec![
        AccountMeta::new(o.config, false),
        AccountMeta::new(o.ms, false),
        AccountMeta::new(pr, false),
        AccountMeta::new_readonly(tx, false),
        AccountMeta::new_readonly(rec, false),
        AccountMeta::new_readonly(o.guard_signer, false),
        AccountMeta::new_readonly(SQUADS, false),
        AccountMeta::new_readonly(IX_SYSVAR, false),
    ];
    accounts.extend(passthrough);
    Instruction { program_id: GUARD, accounts, data: w.0 }
}

fn proposal_status(svm: &LiteSVM, o: &Outer, index: u64) -> String {
    let (_, _, pr, _, _) = tx_keys(o, index);
    match svm.get_account(&pr).map(|a| Proposal::parse(&a.data)) {
        Some(Ok(p)) => format!("{:?}", p.status),
        other => format!("{other:?}"),
    }
}

fn add_vault_tx(svm: &mut LiteSVM, o: &Outer, human: &Address, index: u64, program: Address, accts: &[(Address, bool)], data: &[u8]) {
    let (tx, tb, pr, pb, _) = tx_keys(o, index);
    put(svm, tx, SQUADS, vault_tx_data(&o.ms, human, index, tb, o.vault, o.vault_bump, program, accts, data), 0);
    put(svm, pr, SQUADS, proposal_data(&o.ms, index, pb), 32 * 6 + 8);
    // bump multisig.transaction_index so the proposal is not "stale" and index is valid
    let mut ms = svm.get_account(&o.ms).unwrap();
    ms.data[8 + 32 + 32 + 2 + 4..8 + 32 + 32 + 2 + 4 + 8].copy_from_slice(&index.to_le_bytes());
    svm.set_account(o.ms, ms).unwrap();
}

/// Squads ConfigTransaction account (layout: docs/research/04, parsed by kova_rules::squads)
fn config_tx_data(ms: &Address, creator: &Address, index: u64, bump: u8, actions: &[ConfigAction]) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&DISC_CONFIG_TX).bytes(&ms.to_bytes()).bytes(&creator.to_bytes()).u64(index).u8(bump);
    w.u32(actions.len() as u32);
    for a in actions {
        match a {
            ConfigAction::AddMember(m) => { w.u8(0).bytes(&m.key).u8(m.mask); }
            ConfigAction::RemoveMember(k) => { w.u8(1).bytes(k); }
            ConfigAction::ChangeThreshold(t) => { w.u8(2).u16(*t); }
            ConfigAction::SetTimeLock(t) => { w.u8(3).u32(*t); }
            _ => unimplemented!("not needed by the harness"),
        }
    }
    w.0
}

fn add_config_tx(svm: &mut LiteSVM, o: &Outer, creator: &Address, index: u64, actions: &[ConfigAction]) {
    let (tx, tb, pr, pb, _) = tx_keys(o, index);
    put(svm, tx, SQUADS, config_tx_data(&o.ms, creator, index, tb, actions), 64);
    put(svm, pr, SQUADS, proposal_data(&o.ms, index, pb), 32 * 6 + 8);
    let mut ms = svm.get_account(&o.ms).unwrap();
    ms.data[8 + 32 + 32 + 2 + 4..8 + 32 + 32 + 2 + 4 + 8].copy_from_slice(&index.to_le_bytes());
    svm.set_account(o.ms, ms).unwrap();
}

/// `request_exit` / `cancel_exit` (12-03): signed by a customer member.
fn exit_auth_ix(name: &str, customer: &Address, o: &Outer) -> Instruction {
    Instruction {
        program_id: GUARD,
        accounts: vec![AccountMeta::new_readonly(*customer, true), AccountMeta::new(o.config, false), AccountMeta::new_readonly(o.ms, false)],
        data: anchor_disc(name).to_vec(),
    }
}

fn exit_ix(o: &Outer, index: u64) -> Instruction {
    let (tx, _, pr, _, _) = tx_keys(o, index);
    let mut w = Writer::default();
    w.bytes(&anchor_disc("exit")).u64(index);
    Instruction {
        program_id: GUARD,
        accounts: vec![
            AccountMeta::new(o.config, false),
            AccountMeta::new(o.ms, false),
            AccountMeta::new(pr, false),
            AccountMeta::new_readonly(tx, false),
            AccountMeta::new(o.guard_signer, false),
            AccountMeta::new_readonly(SQUADS, false),
        ],
        data: w.0,
    }
}

fn warp_secs(svm: &mut LiteSVM, secs: i64) {
    let mut c: solana_clock::Clock = svm.get_sysvar();
    c.unix_timestamp += secs;
    c.slot += (secs as u64) * 2;
    svm.set_sysvar(&c);
}

fn members_of(svm: &LiteSVM, ms: &Address) -> String {
    let m = Multisig::parse(&svm.get_account(ms).unwrap().data).unwrap();
    let list: Vec<String> = m.members.iter().map(|x| {
        let s = Address::new_from_array(x.key).to_string();
        format!("{}…(mask {})", &s[..4], x.mask)
    }).collect();
    format!("threshold {} / members [{}]", m.threshold, list.join(", "))
}

fn exit_scene(svm: &mut LiteSVM, payer: &Keypair, human: &Keypair, o: &Outer) {
    println!("== Exit: immutable guard + permissionless exit (policy exit_delay = 1 day) ==");
    println!("  before: {}", members_of(svm, &o.ms));
    let g = o.guard_signer.to_bytes();
    let h = human.pubkey().to_bytes();
    // bad shape: guard removed but nobody could execute afterwards (funds would stay locked)
    add_config_tx(svm, o, &human.pubkey(), 4, &[ConfigAction::RemoveMember(g)]);
    // good shape: guard out, customer back with full permissions, threshold 1
    add_config_tx(svm, o, &human.pubkey(), 5, &[
        ConfigAction::RemoveMember(g),
        ConfigAction::RemoveMember(h),
        ConfigAction::AddMember(Member { key: h, mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ]);
    send(svm, human, &[human_vote_ix(&human.pubkey(), o, 5, true)], "customer approves exit proposal #5").ok();
    send(svm, payer, &[exit_ix(o, 5)], "exit #5 without a request (expects ExitNotReady)").ok();
    send(svm, human, &[exit_auth_ix("request_exit", &human.pubkey(), o)], "customer request_exit (starts 1-day clock)").ok();
    send(svm, payer, &[exit_ix(o, 5)], "exit #5 right away (expects ExitNotReady)").ok();
    warp_secs(svm, 86_400 + 1);
    println!("  -- clock moved forward 1 day + 1s --");
    send(svm, payer, &[exit_ix(o, 4)], "exit #4 bad shape (expects ExitInvalid)").ok();
    send(svm, payer, &[exit_ix(o, 5)], "exit #5 by an unrelated payer (permissionless)").ok();
    println!("  proposal #5: {}", proposal_status(svm, o, 5));
    println!("  after:  {}", members_of(svm, &o.ms));
    // control is back: the customer alone creates, approves and executes a payment
    let dest = Address::new_unique();
    let mut t = Writer::default();
    t.u32(2).u64(SOL);
    add_vault_tx(svm, o, &human.pubkey(), 6, SYSTEM, &[(o.vault, true), (dest, true)], &t.0);
    send(svm, human, &[human_vote_ix(&human.pubkey(), o, 6, true)], "customer approves payment #6 (threshold 1)").ok();
    let (tx, _, pr, _, _) = tx_keys(o, 6);
    let direct = Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new(pr, false),
            AccountMeta::new_readonly(tx, false),
            AccountMeta::new_readonly(human.pubkey(), true),
            AccountMeta::new(o.vault, false),
            AccountMeta::new(dest, false),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: IX_VAULT_TX_EXECUTE.to_vec(),
    };
    send(svm, human, &[direct], "customer executes #6 directly (no guard needed now)").ok();
    println!("  dest balance after #6: {:?}", svm.get_balance(&dest));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let squads_so = args.get(1).cloned().unwrap_or_else(|| "fixtures/squads_v4.so".into());
    let guard_so = args.get(2).cloned().unwrap_or_else(|| "target/deploy/kova_guard.so".into());

    let mut svm = LiteSVM::new();
    svm.add_program_from_file(SQUADS, &squads_so).expect("load squads");
    svm.add_program_from_file(GUARD, &guard_so).expect("load guard");

    let payer = Keypair::new();
    let human = Keypair::new();
    let attester = Keypair::new();
    svm.airdrop(&payer.pubkey(), 100 * SOL).unwrap();
    svm.airdrop(&human.pubkey(), 10 * SOL).unwrap();

    let o = setup_outer(&mut svm, &human.pubkey(), 0);
    let _ = (o.ms_bump, o.create_key);
    println!("== R1 install + PDA vote/execute over CPI ==");
    send(&mut svm, &human, &[init_ix(&human.pubkey(), &human.pubkey(), &o, &human.pubkey(), &attester.pubkey())], "initialize (structure B invariants, customer signs and pays)").ok();

    // --- scene: normal payment 5 SOL → allowed and executed by the guard
    let dest = Address::new_unique();
    let mut t = Writer::default();
    t.u32(2).u64(5 * SOL);
    add_vault_tx(&mut svm, &o, &human.pubkey(), 1, SYSTEM, &[(o.vault, true), (dest, true)], &t.0);
    send(&mut svm, &human, &[human_vote_ix(&human.pubkey(), &o, 1, true)], "human approve #1").ok();
    let cu_review = send(&mut svm, &payer, &[review_ix(&payer.pubkey(), &o, 1)], "guard review #1 (CPI proposal_approve)");
    println!("  proposal #1: {}", proposal_status(&svm, &o, 1));
    let pass = vec![AccountMeta::new(o.vault, false), AccountMeta::new(dest, false), AccountMeta::new_readonly(SYSTEM, false)];
    let cu_exec = send(&mut svm, &payer, &[execute_ix(&o, 1, pass)], "guard execute #1 (CPI vault_transaction_execute)");
    println!("  proposal #1: {} / dest balance {:?}", proposal_status(&svm, &o, 1), svm.get_balance(&dest));

    // --- scene: Kiln-style hidden stake authorize → guard rejects; one reject = Rejected (2-of-2)
    println!("== Kiln-style: stake Authorize inside the proposal ==");
    let stake_acct = Address::new_unique();
    let mut t = Writer::default();
    t.u32(1).bytes(&Address::new_unique().to_bytes()).u32(1); // Authorize(new, Withdrawer)
    add_vault_tx(&mut svm, &o, &human.pubkey(), 2, STAKE, &[(o.vault, true), (stake_acct, true)], &t.0);
    send(&mut svm, &human, &[human_vote_ix(&human.pubkey(), &o, 2, true)], "human approve #2 (pre-signed in the real incident)").ok();
    send(&mut svm, &payer, &[review_ix(&payer.pubkey(), &o, 2)], "guard review #2 (CPI proposal_reject)").ok();
    println!("  proposal #2: {}", proposal_status(&svm, &o, 2));

    // --- scene: Binance-style big plain transfer, no attester proof → blocked at execute
    println!("== Binance-style: 965,455 SOL system.transfer, no proof ==");
    let thief = Address::new_unique();
    let mut t = Writer::default();
    t.u32(2).u64(965_455 * SOL);
    add_vault_tx(&mut svm, &o, &human.pubkey(), 3, SYSTEM, &[(o.vault, true), (thief, true)], &t.0);
    send(&mut svm, &human, &[human_vote_ix(&human.pubkey(), &o, 3, true)], "human approve #3").ok();
    send(&mut svm, &payer, &[review_ix(&payer.pubkey(), &o, 3)], "guard review #3 (content looks normal → approve)").ok();
    let pass = vec![AccountMeta::new(o.vault, false), AccountMeta::new(thief, false), AccountMeta::new_readonly(SYSTEM, false)];
    send(&mut svm, &payer, &[execute_ix(&o, 3, pass)], "guard execute #3 (expects block: ProofMissing)").ok();
    println!("  proposal #3: {} / thief balance {:?}", proposal_status(&svm, &o, 3), svm.get_balance(&thief));

    // --- bypass attempt: human executes directly (no Execute permission)
    println!("== bypass: human calls Squads vault_transaction_execute directly ==");
    let (tx, _, pr, _, _) = tx_keys(&o, 3);
    let direct = Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new(pr, false),
            AccountMeta::new_readonly(tx, false),
            AccountMeta::new_readonly(human.pubkey(), true),
            AccountMeta::new(o.vault, false),
            AccountMeta::new(thief, false),
            AccountMeta::new_readonly(SYSTEM, false),
        ],
        data: IX_VAULT_TX_EXECUTE.to_vec(),
    };
    send(&mut svm, &human, &[direct], "direct execute by human (expects Unauthorized)").ok();

    exit_scene(&mut svm, &payer, &human, &o);

    // --- R2: the customer's existing multisig (inner) is the outer member via its vault PDA.
    // Inner vault tx calls Squads proposal_approve on the OUTER proposal → Squads→Squads self-CPI.
    println!("== R2 nested: inner multisig vault votes on the outer proposal ==");
    let in_ck = Address::new_unique();
    let (in_ms, in_bump) = pda(&[b"multisig", b"multisig", in_ck.as_ref()], &SQUADS);
    let (in_vault, in_vbump) = pda(&[b"multisig", in_ms.as_ref(), b"vault", &[0]], &SQUADS);
    put(&mut svm, in_ms, SQUADS, multisig_data(&in_ck, 1, 0, 2, in_bump, vec![(human.pubkey(), PERM_INITIATE | PERM_VOTE | PERM_EXECUTE)]), 64);
    svm.set_account(in_vault, Account { lamports: 10 * SOL, data: vec![], owner: SYSTEM, executable: false, rent_epoch: 0 }).unwrap();
    let o2 = setup_outer(&mut svm, &in_vault, 0);
    // H1 fix (12-03): the customer member must sign initialize. Here it is the inner vault PDA,
    // so install runs as inner proposal #1 (Squads CPI into the guard); the inner vault also pays.
    send(&mut svm, &payer, &[init_ix(&payer.pubkey(), &payer.pubkey(), &o2, &in_vault, &attester.pubkey())], "initialize outer #2 signed by a non-member (expects NotCustomer 6014)").ok();
    {
        let (in_tx, in_tb) = pda(&[b"multisig", in_ms.as_ref(), b"transaction", &1u64.to_le_bytes()], &SQUADS);
        let (in_pr, in_pb) = pda(&[b"multisig", in_ms.as_ref(), b"transaction", &1u64.to_le_bytes(), b"proposal"], &SQUADS);
        let init = init_ix(&in_vault, &in_vault, &o2, &in_vault, &attester.pubkey());
        let accts: Vec<(Address, bool)> = init.accounts.iter().map(|m| (m.pubkey, m.is_writable)).collect();
        put(&mut svm, in_tx, SQUADS, vault_tx_data(&in_ms, &human.pubkey(), 1, in_tb, in_vault, in_vbump, GUARD, &accts, &init.data), 0);
        put(&mut svm, in_pr, SQUADS, proposal_data(&in_ms, 1, in_pb), 32 * 6 + 8);
        let in_vote = Instruction {
            program_id: SQUADS,
            accounts: vec![AccountMeta::new_readonly(in_ms, false), AccountMeta::new(human.pubkey(), true), AccountMeta::new(in_pr, false)],
            data: { let mut d = IX_PROPOSAL_APPROVE.to_vec(); d.push(0); d },
        };
        send(&mut svm, &human, &[in_vote], "human approves inner proposal #1 (install KOVA on outer #2)").ok();
        // message keys: inner vault (writable signer), writable non-signers, readonly (+ program)
        let in_exec = Instruction {
            program_id: SQUADS,
            accounts: vec![
                AccountMeta::new_readonly(in_ms, false),
                AccountMeta::new(in_pr, false),
                AccountMeta::new_readonly(in_tx, false),
                AccountMeta::new_readonly(human.pubkey(), true),
                AccountMeta::new(in_vault, false),
                AccountMeta::new(o2.config, false),
                AccountMeta::new_readonly(o2.ms, false),
                AccountMeta::new_readonly(o2.guard_signer, false),
                AccountMeta::new_readonly(SYSTEM, false),
                AccountMeta::new_readonly(GUARD, false),
            ],
            data: IX_VAULT_TX_EXECUTE.to_vec(),
        };
        send(&mut svm, &human, &[in_exec], "inner execute #1 → Squads CPI → KOVA initialize (customer = inner vault)").ok();
        println!("  outer #2 guard config exists: {}", svm.get_account(&o2.config).is_some_and(|a| a.owner == GUARD));
    }
    let dest2 = Address::new_unique();
    let mut t = Writer::default();
    t.u32(2).u64(3 * SOL);
    add_vault_tx(&mut svm, &o2, &in_vault, 1, SYSTEM, &[(o2.vault, true), (dest2, true)], &t.0);
    let (_, _, o2_pr, _, _) = tx_keys(&o2, 1);
    // inner vault tx #2: Squads.proposal_approve(outer ms, member = inner vault, outer proposal)
    let (in_tx, in_tb) = pda(&[b"multisig", in_ms.as_ref(), b"transaction", &2u64.to_le_bytes()], &SQUADS);
    let (in_pr, in_pb) = pda(&[b"multisig", in_ms.as_ref(), b"transaction", &2u64.to_le_bytes(), b"proposal"], &SQUADS);
    let mut vote = IX_PROPOSAL_APPROVE.to_vec();
    vote.push(0);
    put(&mut svm, in_tx, SQUADS, vault_tx_data(&in_ms, &human.pubkey(), 2, in_tb, in_vault, in_vbump, SQUADS, &[(o2.ms, false), (in_vault, true), (o2_pr, true)], &vote), 0);
    put(&mut svm, in_pr, SQUADS, proposal_data(&in_ms, 2, in_pb), 32 * 6 + 8);
    let in_vote = Instruction {
        program_id: SQUADS,
        accounts: vec![AccountMeta::new_readonly(in_ms, false), AccountMeta::new(human.pubkey(), true), AccountMeta::new(in_pr, false)],
        data: { let mut d = IX_PROPOSAL_APPROVE.to_vec(); d.push(0); d },
    };
    send(&mut svm, &human, &[in_vote], "human approves inner proposal (1-of-1 inner)").ok();
    let in_exec = Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new_readonly(in_ms, false),
            AccountMeta::new(in_pr, false),
            AccountMeta::new_readonly(in_tx, false),
            AccountMeta::new_readonly(human.pubkey(), true),
            // message keys order: vault, writable non-signers, readonly (+ program)
            AccountMeta::new(in_vault, false),
            AccountMeta::new(o2_pr, false),
            AccountMeta::new_readonly(o2.ms, false),
            AccountMeta::new_readonly(SQUADS, false),
        ],
        data: IX_VAULT_TX_EXECUTE.to_vec(),
    };
    send(&mut svm, &human, &[in_exec], "inner execute → Squads CPI proposal_approve on outer (R2)").ok();
    println!("  outer #2 proposal after inner vote: {}", proposal_status(&svm, &o2, 1));
    send(&mut svm, &payer, &[review_ix(&payer.pubkey(), &o2, 1)], "guard review outer #2").ok();
    let pass = vec![AccountMeta::new(o2.vault, false), AccountMeta::new(dest2, false), AccountMeta::new_readonly(SYSTEM, false)];
    send(&mut svm, &payer, &[execute_ix(&o2, 1, pass)], "guard execute outer #2").ok();
    println!("  outer #2: {} / dest balance {:?}", proposal_status(&svm, &o2, 1), svm.get_balance(&dest2));

    println!("== R3 compute units ==");
    println!("  review: {:?}  execute: {:?}", cu_review, cu_exec);
}

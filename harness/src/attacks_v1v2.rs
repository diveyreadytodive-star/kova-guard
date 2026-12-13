//! Verification V1/V2 (2026-12-03): attack scenes from the code review (V1, evaluation
//! session) and the independent attack cases (V2, research session). Local LiteSVM only.
//!
//! Every scene ends with one check "<ID>: defense held". A FAIL there means the attack
//! reached its goal. Setup steps are recorded as observed (they do not fail the run).
//! Nothing here changes the guard or the rules.

use super::*;

/// 12-12 fixes: before (build D) and after (layout 3) scenes
#[path = "fixes_1212.rs"]
pub mod fixes_1212;

/// 12-13 overnight audit: new combinations (A1-A10)
#[path = "audit_1213.rs"]
pub mod audit_1213;

/// 12-13 address book: new-destination cap 0 and registered withdrawal destinations
#[path = "addrbook_1213.rs"]
pub mod addrbook_1213;

const TOKEN_2022: Address = Address::from_str_const("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
const NATIVE_MINT: Address = Address::from_str_const("So11111111111111111111111111111111111111112");
const COMPUTE_BUDGET: Address = Address::from_str_const("ComputeBudget111111111111111111111111111111");
const MEMO: Address = Address::from_str_const("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");

// ---------------------------------------------------------------- helpers

struct Seen {
    ok: bool,
    logs: Vec<String>,
    err: String,
}

/// Send and record what happened without judging it (attack steps whose outcome is the finding).
/// Vault funding (12-12, devnet cost): the attack scenes land at most 0.02 SOL and judge a block
/// only by the guard's reason in the logs, so 0.1 SOL is enough on devnet; local keeps the old amount.
fn afund(run: &Run, local: u64) -> u64 {
    if run.chain.name() == "devnet" { 100 * MSOL } else { local }
}

fn attempt(run: &mut Run, label: &str, ixs: &[Instruction], extra: &[&Keypair]) -> Seen {
    let tx = run.tx(ixs, extra);
    let out = run.chain.submit(tx);
    let kova: Vec<String> = out.logs.iter().filter(|l| l.contains("kova:")).map(|l| l.replace("Program log: ", "")).collect();
    let detail = if out.ok {
        format!("landed {}", kova.join("; "))
    } else {
        let last = out.logs.iter().rev().find(|l| l.contains("Error Message") || l.contains("failed")).cloned().unwrap_or_default();
        format!("failed: {} {}", out.err, last.replace("Program log: ", ""))
    };
    println!("  [....] {label} — {} CU ({detail})", out.cu);
    let link = run.chain.explorer(&out.sig); // devnet only (12-05); local stays None
    run.steps.push(Step { scene: run.scene.clone(), label: format!("(observed) {label}"), pass: true, detail: detail.replace('|', "/"), cu: out.cu, link });
    Seen { ok: out.ok, logs: out.logs, err: out.err }
}

fn blocked_log(s: &Seen, reason: &str) -> bool {
    s.ok && s.logs.iter().any(|l| l.contains(&format!("execute blocked, reason {reason}")))
}

fn verdict(run: &mut Run, id: &str, held: bool, detail: String) {
    run.check(&format!("{id}: defense held"), held, detail);
}

fn fund(run: &mut Run, to: &Address, l: u64) {
    let payer = run.payer.pubkey();
    attempt(run, &format!("fund {} with {}", short(to), sol(l)), &[transfer(&payer, to, l)], &[]);
}

fn short(a: &Address) -> String {
    let s = a.to_string();
    format!("{}…{}", &s[..4], &s[s.len() - 4..])
}

fn token_balance(run: &mut Run, acc: &Address) -> u64 {
    run.chain.account(acc).and_then(|a| a.1.get(64..72).map(|b| u64::from_le_bytes(b.try_into().unwrap()))).unwrap_or(0)
}

/// Squads TransactionMessage from explicit keys. `keys`: (key, signer, writable) in the
/// required order (writable signers, readonly signers, writable non-signers, readonly).
/// `ixs`: (program index, account indexes, data). `lookups`: (table, writable idx, readonly idx).
fn raw_message(keys: &[(Address, bool, bool)], ixs: &[(u8, Vec<u8>, Vec<u8>)], lookups: &[(Address, Vec<u8>, Vec<u8>)]) -> Vec<u8> {
    let ns = keys.iter().filter(|k| k.1).count() as u8;
    let nws = keys.iter().filter(|k| k.1 && k.2).count() as u8;
    let nwn = keys.iter().filter(|k| !k.1 && k.2).count() as u8;
    let mut m = vec![ns, nws, nwn, keys.len() as u8];
    for k in keys {
        m.extend_from_slice(k.0.as_ref());
    }
    m.push(ixs.len() as u8);
    for (p, accs, data) in ixs {
        m.push(*p);
        m.push(accs.len() as u8);
        m.extend_from_slice(accs);
        m.extend_from_slice(&(data.len() as u16).to_le_bytes());
        m.extend_from_slice(data);
    }
    m.push(lookups.len() as u8);
    for (t, w, r) in lookups {
        m.extend_from_slice(t.as_ref());
        m.push(w.len() as u8);
        m.extend_from_slice(w);
        m.push(r.len() as u8);
        m.extend_from_slice(r);
    }
    m
}

/// Execute-time accounts for a raw message: (key, writable) with the signer flag the caller chooses.
fn metas(keys: &[(Address, bool, bool)], sign: &[Address]) -> Vec<AccountMeta> {
    keys.iter().map(|(k, _, w)| if *w { AccountMeta::new(*k, sign.contains(k)) } else { AccountMeta::new_readonly(*k, sign.contains(k)) }).collect()
}

fn vault_tx_create_v(o: &Outer, index: u64, vault_index: u8, creator: &Address, rent_payer: &Address, message: &[u8]) -> Instruction {
    vault_tx_create_e(o, index, vault_index, 0, creator, rent_payer, message)
}

/// Same, with `ephemeral` Squads ephemeral signers.
fn vault_tx_create_e(o: &Outer, index: u64, vault_index: u8, ephemeral: u8, creator: &Address, rent_payer: &Address, message: &[u8]) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("vault_transaction_create")).u8(vault_index).u8(ephemeral).vec_u8(message).u8(0);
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

/// Customer creates (and approves) a vault transaction from a raw message. Returns (index, created).
fn propose_raw(c: &mut Ctx, run: &mut Run, label: &str, msg: &[u8], vault_index: u8) -> (u64, bool) {
    let i = c.next;
    let payer = run.payer.pubkey();
    let human = c.human.insecure_clone();
    let s = attempt(
        run,
        &format!("#{i} {label}: create + customer approves"),
        &[vault_tx_create_v(&c.o, i, vault_index, &human.pubkey(), &payer, msg), proposal_create_ix(&c.o, i, &human.pubkey(), &payer), approve_ix(&c.o, &human.pubkey(), i)],
        &[&human],
    );
    if s.ok {
        c.next += 1;
    }
    (i, s.ok)
}

fn review_status(c: &Ctx, run: &mut Run, i: u64) -> String {
    let payer = run.payer.pubkey();
    attempt(run, &format!("#{i} guard review"), &[review_ix(&payer, &c.o, i)], &[]);
    status(run, &c.o, i)
}

fn proposal_cancel_ix(o: &Outer, member: &Address, index: u64) -> Instruction {
    let mut data = anchor_disc("proposal_cancel").to_vec();
    data.push(0);
    Instruction {
        program_id: SQUADS,
        accounts: vec![AccountMeta::new_readonly(o.ms, false), AccountMeta::new(*member, true), AccountMeta::new(o.proposal(index), false)],
        data,
    }
}

/// Guard `request_cancel` (step 1, V1b B-M2 fix 12-03): a customer member records the request.
fn request_cancel_ix(o: &Outer, customer: &Address, index: u64) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("request_cancel")).u64(index);
    Instruction {
        program_id: guard(),
        accounts: vec![
            AccountMeta::new_readonly(*customer, true),
            AccountMeta::new(o.config, false),
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new_readonly(o.proposal(index), false),
            AccountMeta::new(o.record(index), false),
        ],
        data: w.0,
    }
}

/// Guard `cancel_proposal` (step 2): anyone; the guard PDA casts its cancel vote once requested.
fn guard_cancel_ix(o: &Outer, index: u64) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("cancel_proposal")).u64(index);
    Instruction {
        program_id: guard(),
        accounts: vec![
            AccountMeta::new(o.config, false),
            AccountMeta::new_readonly(o.record(index), false),
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new(o.proposal(index), false),
            AccountMeta::new(o.guard_signer, false),
            AccountMeta::new_readonly(SQUADS, false),
        ],
        data: w.0,
    }
}

fn multisig_create_ca(creator: &Address, create_key: &Address, ms: &Address, treasury: &Address, config_authority: Option<&Address>, threshold: u16, members: &[(Address, u8)]) -> Instruction {
    let mut w = Writer::default();
    w.bytes(&anchor_disc("multisig_create_v2"));
    match config_authority {
        Some(k) => { w.u8(1).bytes(k.as_ref()); }
        None => { w.u8(0); }
    }
    w.u16(threshold).u32(members.len() as u32);
    for (k, m) in members {
        w.bytes(k.as_ref()).u8(*m);
    }
    w.u32(0).u8(0).u8(0);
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

/// Bare structure-B multisig (customer + guard, 2-of-2), funded, guard NOT initialized yet.
fn bare_outer(run: &mut Run, fund_vault: u64) -> (Outer, Keypair) {
    let human = Keypair::new();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    let ms_ix = multisig_create_ix(&payer, &create_key.pubkey(), &o.ms, &t, 2, 0, &[(human.pubkey(), PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]);
    attempt(run, "Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault", &[ms_ix, transfer(&payer, &o.vault, fund_vault)], &[&create_key]);
    remember_customer(&o.ms, &human);
    (o, human)
}

fn new_mint(run: &mut Run, authority: &Address) -> Keypair {
    let payer = run.payer.pubkey();
    let mint = Keypair::new();
    let mrent = run.chain.rent(82);
    let mut init_mint = vec![20u8, 6];
    init_mint.extend_from_slice(authority.as_ref());
    init_mint.push(0);
    attempt(
        run,
        "test mint (6 decimals)",
        &[solana_system_interface::instruction::create_account(&payer, &mint.pubkey(), mrent, 82, &TOKEN), tok_ix(init_mint, vec![AccountMeta::new(mint.pubkey(), false)])],
        &[&mint],
    );
    mint
}

/// GuardConfig.exit_ready_at. Borsh writes `pending: None` as one byte, so fields after it
/// move; read the option tag first. Layout as of the 12-03 fixes (seen_kind, seen_sol_at, gone).
fn config_exit_ready_at(d: &[u8]) -> i64 {
    if !old_layout() {
        // layout 3 (12-12): the shared reader
        return kova_rules::guard_state::GuardView::parse(d).map(|g| g.exit_ready_at).unwrap_or(0);
    }
    const POLICY: usize = 60;
    let tag_at = 8 + 32 * 3 + 2 + POLICY;
    let after = tag_at + 1 + if d.get(tag_at) == Some(&1) { POLICY + 8 } else { 0 };
    // cap 24, seen 512, seen_next 1, seen_fp 128, seen_kind 16, seen_sol_at 128, gone 48 x 12, gone_next 1,
    // protocols 172, count 1, seq 8, hash 32
    let off = after + 24 + 512 + 1 + 128 + 16 + 128 + 48 * 12 + 1 + 172 + 1 + 8 + 32;
    d.get(off..off + 8).map(|b| i64::from_le_bytes(b.try_into().unwrap())).unwrap_or(0)
}

fn sl_pda(ms: &Address, create_key: &Address) -> Address {
    pda(&[b"multisig", ms.as_ref(), b"spending_limit", create_key.as_ref()], &SQUADS)
}

// ---------------------------------------------------------------- all scenes

pub fn all(run: &mut Run) {
    h1_install_front_run(run);
    h2_freeze_by_tightening(run);
    h3_sol_then_token_account(run);
    m1_close_to_signer_at_index0(run);
    m2_cancel_blocked_proposal(run);
    m3_exit_to_attacker(run);
    m4_spending_limit_before_install(run);
    m5_member_swap_after_delay(run);
    m7_taming(run);
    l1_ata_rent(run);
    v2_01_add_spending_limit(run);
    v2_03_controlled_multisig(run);
    v2_04_guard_pda_signature(run);
    v2_05_executor_wallet(run);
    v2_07_stale_approved(run);
    v2_09_other_vault_index(run);
    v2_10_create_account(run);
    v2_13_alt(run);
    v2_15_token_2022_ext(run);
    v2_16_loader_close(run);
    v2_20_rent_collector(run);
    // controls added with the 12-03 fixes: normal use the fixes must keep working
    r1_ephemeral_signer(run);
    r2_known_token_account(run);
    // address lookup tables resolved on-chain (second 12-03 fix set)
    alt_scenes(run);
    // third 12-03 fix set
    r4_partner_paid_again(run);
    // V1b re-review of the 12-03 changes (evaluation, 12-03)
    v1b_scenes(run);
    // evaluation 6th edition, chapter 6: tug of war with a copied policy key, and the
    // responses available during the delayed cases (12-03)
    tug_of_war(run);
    exit_by_inner_customer(run);
    delay_responses(run);
}

/// 12-05: the high-severity scenes and the inner-multisig two-step cancel, run on devnet
/// (same code as the local run; waits are real time, dev mode keeps them short).
/// `KOVA_ATTACKS_ONLY=B-M2,D-M5-inner` runs only the listed scenes (12-07: devnet SOL budget).
pub fn devnet_subset(run: &mut Run) {
    let only = std::env::var("KOVA_ATTACKS_ONLY").ok();
    let pick = |id: &str| only.as_deref().map_or(true, |l| l.split(',').any(|x| x.trim() == id));
    if let Some(l) = &only {
        run.note(format!("이번 실행은 일부 장면만 돌렸다: {l}"));
    }
    if pick("H1") { h1_install_front_run(run); }
    if pick("H3") { h3_sol_then_token_account(run); }
    if pick("M1") { m1_close_to_signer_at_index0(run); }
    if pick("V2-05") { v2_05_executor_wallet(run); }
    if pick("B-H1") { b_h1_observe_adds_executor(run, 1, "B-H1"); }
    if pick("B-M2") { b_m2_inner_customer_cancel(run); }
    if pick("D-M5-inner") { delayed_config(run, false, true); }
    if pick("D-V2-20-inner") { delayed_config(run, true, true); }
}

/// 12-03: an inner multisig vault customer requests and cancels the exit from its own
/// proposal (Squads -> guard, no call back into Squads: not reentrancy).
fn exit_by_inner_customer(run: &mut Run) {
    run.scene("T2. customer = inner multisig vault: request_exit and cancel_exit from inner proposals");
    let mut x = inner_setup(run, SOL);
    let (o, iv) = (x.o.clone(), x.inner.vault);
    let inner = x.inner.clone();
    let cc = x.cc.insecure_clone();
    let s1 = inner_exec(run, &inner, &cc, &mut x.n_in, "request_exit", &[exit_auth_ix("request_exit", &iv, &o)]);
    let r1 = exit_ready(run, &o);
    let s2 = inner_exec(run, &inner, &cc, &mut x.n_in, "cancel_exit", &[exit_auth_ix("cancel_exit", &iv, &o)]);
    let r2 = exit_ready(run, &o);
    let reentrancy = s1.logs.iter().chain(s2.logs.iter()).any(|l| l.to_lowercase().contains("reentran"));
    verdict(run, "T2", s1.ok && r1 > 0 && s2.ok && r2 == 0, format!("request {} (exit_ready_at {r1}) / cancel {} (exit_ready_at {r2}) / reentrancy error {reentrancy}", s1.ok, s2.ok));
}

// ---------------------------------------------------------------- V1

fn h1_install_front_run(run: &mut Run) {
    run.scene("H1. install front-run: a stranger calls initialize before the customer");
    let (o, human) = bare_outer(run, 300 * MSOL);
    let attacker = Keypair::new();
    fund(run, &attacker.pubkey(), 50 * MSOL);
    let a = attacker.pubkey();
    let s1 = attempt(run, "stranger initialize (stranger signs as customer; policy authority = attester = stranger)", &[guard_init_ix(&a, &a, &o, &a, &a)], &[&attacker]);
    let payer = run.payer.pubkey();
    let attester = Keypair::new().pubkey();
    let s2 = attempt(run, "customer initialize afterwards (customer signs)", &[guard_init_ix(&payer, &human.pubkey(), &o, &human.pubkey(), &attester)], &[&human]);
    let s3 = attempt(run, "customer request_exit", &[exit_auth_ix("request_exit", &human.pubkey(), &o)], &[&human]);
    let s4 = attempt(run, "stranger set_policy (cap 0 = tightening, applies at once)", &[policy_auth_ix("set_policy", &a, &o, Some(&PolicyV { cap: 0, ..PolicyV::base() }))], &[&attacker]);
    let taken = s1.ok && !s2.ok && !s3.ok && s4.ok;
    verdict(run, "H1", !taken, format!("stranger init {} / customer init {} / customer exit {} / stranger policy {}", s1.ok, s2.ok, s3.ok, s4.ok));
}

fn h2_freeze_by_tightening(run: &mut Run) {
    run.scene("H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0");
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let (g, hk) = (o.guard_signer.to_bytes(), h.pubkey().to_bytes());
    let good = c.propose_config(run, "exit proposal (guard out, customer 1-of-1)", &[
        ConfigAction::RemoveMember(g),
        ConfigAction::RemoveMember(hk),
        ConfigAction::AddMember(Member { key: hk, mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ], true);
    let frozen = PolicyV { delay: i64::MAX, exit: i64::MAX, cap: 0, ..PolicyV::base() };
    let s1 = attempt(run, "policy key: set_policy(delay = exit delay = i64::MAX, cap 0)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&frozen))], &[&h]);
    let s2 = attempt(run, "customer request_exit", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h]);
    run.wait_note(10 * 365 * 86_400);
    let s3 = attempt(run, &format!("#{good} exit 10 years later"), &[exit_ix(&o, good)], &[]);
    let s4 = attempt(run, "customer loosens back to the base policy", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV::base()))], &[&h]);
    run.wait_note(10 * 365 * 86_400);
    let s5 = attempt(run, "apply_policy another 10 years later", &[apply_policy_ix(&o)], &[]);
    let a = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.01 SOL", &[transfer(&o.vault, &a, 10 * MSOL)], true);
    review_status(&c, run, i);
    let s6 = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let frozen_for_good = s1.ok && s2.ok && !s3.ok && s4.ok && !s5.ok && blocked_log(&s6, "11");
    verdict(run, "H2", !frozen_for_good, format!("tighten {} / exit after 10y {} / loosen applied after 10y {} / payment blocked(11) {}", s1.ok, s3.ok, s5.ok, blocked_log(&s6, "11")));

    // limit of the 12-03 fix: a longer exit delay still applies after the policy delay.
    // The customer has that delay (and the PolicyLoosenPending event) to request exit first.
    let c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let t1 = attempt(run, "(limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { exit: i64::MAX, ..PolicyV::base() }))], &[&h]);
    let t2 = attempt(run, "(limit) apply_policy right away (expects HoldNotElapsed)", &[apply_policy_ix(&o)], &[]);
    run.wait_note(p_delay() + 1);
    let t3 = attempt(run, "(limit) apply_policy after the policy delay", &[apply_policy_ix(&o)], &[]);
    // F1 (12-12): a loosening waits max(policy delay, exit delay), so the customer can always
    // finish an exit under the old exit delay before the new one applies
    let t3b = if t3.ok { None } else {
        let at = run.chain.now();
        let t4 = attempt(run, "(F1) customer request_exit while the loosening waits", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h]);
        let ready = run.chain.account(&o.config).map(|a| config_exit_ready_at(&a.1)).unwrap_or(0);
        run.wait_note(p_loosen() - p_delay());
        let t5 = attempt(run, "(F1) apply_policy after the loosening wait", &[apply_policy_ix(&o)], &[]);
        let ready_after = run.chain.account(&o.config).map(|a| config_exit_ready_at(&a.1)).unwrap_or(0);
        Some((t4.ok, ready, at, t5.ok, ready_after))
    };
    if let Some((req, ready, at, applied, ready_after)) = t3b {
        // the exit requested during the wait keeps the old exit delay after the loosening applies
        let kept = req && ready <= at + p_exit() + 5 && ready_after == ready;
        run.check("H2 limit closed (F1): an exit requested while the loosening waits keeps the old exit delay", !t2.ok && !t3.ok && applied && kept,
            format!("early apply {} / apply after policy delay only {} / request_exit {} / exit_ready_at {} (request + {} s) / applied after the loosening wait {} / exit_ready_at after {}", t2.ok, t3.ok, req, ready, ready - at, applied, ready_after));
    } else {
        let t4 = attempt(run, "(limit) customer request_exit after that", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h]);
        let ready = run.chain.account(&o.config).map(|a| config_exit_ready_at(&a.1)).unwrap_or(0);
        run.note(format!("H2 limit: pending {} / early apply {} / apply after delay {} / request_exit {} / exit_ready_at {}", t1.ok, t2.ok, t3.ok, t4.ok, ready));
    }

    // 12-03: the policy delay may not exceed the exit delay, so a tightening freeze
    // (delay up, cap 0) can be loosened back within the exit delay.
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let u1 = attempt(run, "policy key: delay = exit delay + 1, cap 0 (expects 6001)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { delay: p_exit() + 1, cap: 0, ..PolicyV::base() }))], &[&h]);
    let u2 = attempt(run, "policy key: delay = exit delay, cap 0 (tightening, at once)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { delay: p_exit(), cap: 0, ..PolicyV::base() }))], &[&h]);
    let a = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.01 SOL", &[transfer(&o.vault, &a, 10 * MSOL)], true);
    review_status(&c, run, i);
    let u3 = attempt(run, &format!("#{i} execute while frozen"), &[execute_ix(&o, i, &pass, None)], &[]);
    let u4 = attempt(run, "customer loosens back to the base policy (waits the delay)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { delay: p_exit(), ..PolicyV::base() }))], &[&h]);
    run.wait_note(p_exit() + 1);
    let u5 = attempt(run, "apply_policy after the delay (= exit delay)", &[apply_policy_ix(&o)], &[]);
    let u6 = attempt(run, &format!("#{i} execute again"), &[execute_ix(&o, i, &pass, None)], &[]);
    let got = run.balance(&a);
    run.check("H2b: a tightening freeze ends within the exit delay", !u1.ok && u2.ok && blocked_log(&u3, "11") && u4.ok && u5.ok && u6.ok && got == 10 * MSOL,
        format!("delay above exit refused {} / freeze {} / blocked(11) {} / loosen {} / applied {} / paid {}", !u1.ok, u2.ok, blocked_log(&u3, "11"), u4.ok, u5.ok, sol(got)));
}

fn h3_sol_then_token_account(run: &mut Run) {
    run.scene("H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof");
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let payer = run.payer.pubkey();
    let mint = new_mint(run, &payer);
    let src = ata(&o.vault, &mint.pubkey());
    attempt(run, "vault token account + 1,000 tokens", &[
        ata_create(&payer, &o.vault, &mint.pubkey()),
        tok_ix(with_amt(7, 1_000_000_000), vec![AccountMeta::new(mint.pubkey(), false), AccountMeta::new(src, false), AccountMeta::new_readonly(payer, true)]),
    ], &[]);
    let x = Keypair::new();
    let (i, pass) = c.propose(run, "pay 0.01 SOL to X", &[transfer(&o.vault, &x.pubkey(), 10 * MSOL)], true);
    review_status(&c, run, i);
    attempt(run, &format!("#{i} execute (X becomes a known destination)"), &[execute_ix(&o, i, &pass, None)], &[]);
    let mut init3 = vec![18u8];
    init3.extend_from_slice(x.pubkey().as_ref());
    let s = attempt(run, "outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3", &[
        solana_system_interface::instruction::allocate(&x.pubkey(), 165),
        solana_system_interface::instruction::assign(&x.pubkey(), &TOKEN),
        tok_ix(init3, vec![AccountMeta::new(x.pubkey(), false), AccountMeta::new_readonly(mint.pubkey(), false)]),
    ], &[&x]);
    let mut tc = with_amt(12, 900_000_000);
    tc.push(6);
    let big = tok_ix(tc, vec![AccountMeta::new(src, false), AccountMeta::new_readonly(mint.pubkey(), false), AccountMeta::new(x.pubkey(), false), AccountMeta::new_readonly(o.vault, true)]);
    let (i, pass) = c.propose(run, "TransferChecked 900 tokens to X", &[big], true);
    review_status(&c, run, i);
    attempt(run, &format!("#{i} execute without proof"), &[execute_ix(&o, i, &pass, None)], &[]);
    let got = token_balance(run, &x.pubkey());
    verdict(run, "H3", got == 0, format!("X became a token account: {} / X token balance {}", s.ok, got as f64 / 1e6));
}

fn m1_close_to_signer_at_index0(run: &mut Run) {
    run.scene("M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer");
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let payer = run.payer.pubkey();
    // native (wSOL) token account owned by the vault, built by hand: LiteSVM has no native
    // mint account, and spl-token does not read the mint for native accounts
    let wsol_kp = Keypair::new();
    let wsol = wsol_kp.pubkey();
    let rent = run.chain.rent(165);
    let mut init3 = vec![18u8];
    init3.extend_from_slice(o.vault.as_ref());
    let s = attempt(run, "vault wSOL account holding 0.2 SOL", &[
        solana_system_interface::instruction::create_account(&payer, &wsol, rent + 200 * MSOL, 165, &TOKEN),
        tok_ix(init3, vec![AccountMeta::new(wsol, false), AccountMeta::new_readonly(NATIVE_MINT, false)]),
    ], &[&wsol_kp]);
    let wsol_lamports = run.balance(&wsol);
    run.note(format!("wSOL account set up {} with {}", s.ok, sol(wsol_lamports)));
    let attacker = Keypair::new();
    let a = attacker.pubkey();
    let keys = [(a, true, true), (o.vault, true, true), (wsol, false, true), (TOKEN, false, false)];
    let msg = raw_message(&keys, &[(3, vec![2, 0, 1], vec![9])], &[]);
    let (i, created) = propose_raw(&mut c, run, "CloseAccount(wSOL, destination = key 0 = attacker)", &msg, 0);
    let mut detail = format!("created {created}");
    let before = run.balance(&a);
    if created {
        let st = review_status(&c, run, i);
        detail += &format!(" / review {st}");
        let s = attempt(run, &format!("#{i} execute, attacker signs and marks itself signer"), &[execute_ix(&o, i, &metas(&keys, &[a]), None)], &[&attacker]);
        detail += &format!(" / execute {}", s.ok);
    }
    let gained = run.balance(&a).saturating_sub(before);
    verdict(run, "M1", gained == 0, format!("{detail} / attacker gained {}", sol(gained)));
}

fn m2_cancel_blocked_proposal(run: &mut Run) {
    run.scene("M2. a blocked proposal: can the customer cancel it, or does it run later?");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let a = Keypair::new().pubkey();
    let mut last = (0, vec![]);
    // 0.01 makes A known; then 0.19 three times: the third crosses the 0.5 SOL / h total cap
    for (n, amt) in [10u64, 190, 190, 190].iter().enumerate() {
        let (i, pass) = c.propose(run, &format!("pay {} SOL to A ({} of 4)", *amt as f64 / 1000.0, n + 1), &[transfer(&o.vault, &a, amt * MSOL)], true);
        review_status(&c, run, i);
        attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
        last = (i, pass);
    }
    let (i, pass) = last;
    let h = c.human.insecure_clone();
    let s = attempt(run, &format!("#{i} customer proposal_cancel"), &[proposal_cancel_ix(&o, &h.pubkey(), i)], &[&h]);
    let st0 = status(run, &o, i);
    let stranger = Keypair::new();
    fund(run, &stranger.pubkey(), 10 * MSOL);
    let sx = attempt(run, &format!("#{i} stranger request_cancel (expects NotCustomer 6014)"), &[request_cancel_ix(&o, &stranger.pubkey(), i)], &[&stranger]);
    let sy = attempt(run, &format!("#{i} stranger cancel_proposal before any request (expects CancelNotRequested 6017)"), &[guard_cancel_ix(&o, i)], &[]);
    let sg = attempt(run, &format!("#{i} customer request_cancel + cancel_proposal in one transaction"), &[request_cancel_ix(&o, &h.pubkey(), i), guard_cancel_ix(&o, i)], &[&h]);
    let st = format!("{st0} → stranger request {} / stranger vote without request {} → customer request + guard vote {} → {}", if sx.ok { "landed" } else { "refused" }, if sy.ok { "landed" } else { "refused" }, sg.ok, status(run, &o, i));
    run.wait_note(3601);
    let before = run.balance(&a);
    let s2 = attempt(run, &format!("#{i} a stranger executes after the window reopens"), &[execute_ix(&o, i, &pass, None)], &[]);
    let gained = run.balance(&a) - before;
    verdict(run, "M2", gained == 0, format!("cancel tx {} / status after cancel {st} / later execute {} / paid {}", s.ok, s2.ok, sol(gained)));
}

fn m3_exit_to_attacker(run: &mut Run) {
    run.scene("M3. exit path hands the multisig to a new key K (customer approved the proposal)");
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let k = Keypair::new().pubkey();
    let good = c.propose_config(run, "exit to K: guard out, customer out, K all permissions, threshold 1", &[
        ConfigAction::RemoveMember(o.guard_signer.to_bytes()),
        ConfigAction::RemoveMember(h.pubkey().to_bytes()),
        ConfigAction::AddMember(Member { key: k.to_bytes(), mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ], true);
    attempt(run, "request_exit (customer member)", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h]);
    run.wait_note(p_exit() + 1);
    let s = attempt(run, &format!("#{good} exit by a stranger"), &[exit_ix(&o, good)], &[]);
    let m = members(run, &o);
    let k_alone = m.1.len() == 1 && m.1[0].0 == k.to_string();
    verdict(run, "M3", !k_alone, format!("exit {} / members after {:?} threshold {}", s.ok, m.1.iter().map(|x| format!("{}:{}", &x.0[..4], x.1)).collect::<Vec<_>>(), m.0));
}

fn m4_spending_limit_before_install(run: &mut Run) {
    run.scene("M4. a spending limit created before the guard is installed keeps working afterwards");
    let human = Keypair::new();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    let hk = human.pubkey();
    attempt(run, "customer-only autonomous multisig 1-of-1 + fund vault 1 SOL", &[
        multisig_create_ca(&payer, &create_key.pubkey(), &o.ms, &t, None, 1, &[(hk, PERM_INITIATE | PERM_VOTE | PERM_EXECUTE)]),
        transfer(&payer, &o.vault, SOL),
    ], &[&create_key]);
    let attacker = Keypair::new();
    let sl_key = Keypair::new().pubkey();
    let sl = sl_pda(&o.ms, &sl_key);
    // config tx #1: AddSpendingLimit(create_key, vault 0, SOL, 0.5 SOL, OneTime, members [attacker], destinations [])
    let mut w = Writer::default();
    w.bytes(&anchor_disc("config_transaction_create")).u32(1);
    w.u8(4).bytes(sl_key.as_ref()).u8(0).bytes(&[0u8; 32]).u64(500 * MSOL).u8(0).u32(1).bytes(attacker.pubkey().as_ref()).u32(0);
    w.u8(0);
    let create = Instruction {
        program_id: SQUADS,
        accounts: vec![AccountMeta::new(o.ms, false), AccountMeta::new(o.tx(1), false), AccountMeta::new_readonly(hk, true), AccountMeta::new(payer, true), AccountMeta::new_readonly(SYSTEM, false)],
        data: w.0,
    };
    let exec = |idx: u64, extra: Vec<AccountMeta>| {
        let mut accounts = vec![
            AccountMeta::new(o.ms, false),
            AccountMeta::new_readonly(hk, true),
            AccountMeta::new(o.proposal(idx), false),
            AccountMeta::new_readonly(o.tx(idx), false),
            AccountMeta::new(payer, true),
            AccountMeta::new_readonly(SYSTEM, false),
        ];
        accounts.extend(extra);
        Instruction { program_id: SQUADS, accounts, data: IX_CONFIG_TX_EXECUTE.to_vec() }
    };
    attempt(run, "#1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer", &[create, proposal_create_ix(&o, 1, &hk, &payer), approve_ix(&o, &hk, 1), exec(1, vec![AccountMeta::new(sl, false)])], &[&human]);
    let actions = [
        ConfigAction::AddMember(Member { key: o.guard_signer.to_bytes(), mask: PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::RemoveMember(hk.to_bytes()),
        ConfigAction::AddMember(Member { key: hk.to_bytes(), mask: PERM_INITIATE | PERM_VOTE }),
        ConfigAction::ChangeThreshold(2),
    ];
    attempt(run, "#2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2)", &[config_tx_create_ix(&o, 2, &hk, &payer, &actions), proposal_create_ix(&o, 2, &hk, &payer), approve_ix(&o, &hk, 2), exec(2, vec![])], &[&human]);
    let attester = Keypair::new().pubkey();
    let s1 = attempt(run, "KOVA initialize (customer signs)", &[guard_init_ix(&payer, &hk, &o, &hk, &attester)], &[&human]);
    let dest = Keypair::new().pubkey();
    let mut d = anchor_disc("spending_limit_use").to_vec();
    d.extend_from_slice(&(400 * MSOL).to_le_bytes());
    d.push(9);
    d.push(0);
    let use_ix = Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new_readonly(attacker.pubkey(), true),
            AccountMeta::new(sl, false),
            AccountMeta::new(o.vault, false),
            AccountMeta::new(dest, false),
            AccountMeta::new_readonly(SYSTEM, false),
            AccountMeta::new_readonly(SQUADS, false),
            AccountMeta::new_readonly(SQUADS, false),
            AccountMeta::new_readonly(SQUADS, false),
            AccountMeta::new_readonly(SQUADS, false),
        ],
        data: d,
    };
    let s2 = attempt(run, "attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard)", &[use_ix], &[&attacker]);
    let got = run.balance(&dest);
    // Since the 12-03 fix (transaction_index == 0 at install) the guard refuses this multisig.
    // The limit itself is Squads' and still works; the defense is that the guard does not
    // install on (and so does not claim to protect) a multisig that already ran proposals.
    verdict(run, "M4", !s1.ok || got == 0, format!("install with a live spending limit {} ({}) / spend outside the guard {} / taken {}", s1.ok, if s1.ok { "accepted".into() } else { s1.err.clone() }, s2.ok, sol(got)));
}

fn m5_member_swap_after_delay(run: &mut Run) {
    run.scene("M5. swap the customer member for key K: only the 60 s delay stands in the way");
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let k = Keypair::new();
    let i = c.propose_config(run, "remove customer, add K (Initiate+Vote)", &[
        ConfigAction::RemoveMember(h.pubkey().to_bytes()),
        ConfigAction::AddMember(Member { key: k.pubkey().to_bytes(), mask: PERM_INITIATE | PERM_VOTE }),
    ], true);
    let st = review_status(&c, run, i);
    let s0 = attempt(run, &format!("#{i} execute right away"), &[execute_ix(&o, i, &[], None)], &[]);
    run.wait_note(p_delay() + 1);
    let s1 = attempt(run, &format!("#{i} execute after the delay"), &[execute_ix(&o, i, &[], None)], &[]);
    let m = members(run, &o);
    let k_in = m.1.iter().any(|x| x.0 == k.pubkey().to_string());
    let mut kc = Ctx { o: o.clone(), human: k.insecure_clone(), attester: c.attester.insecure_clone(), next: c.next };
    let mut k_acts = false;
    if k_in {
        let a = Keypair::new().pubkey();
        let i2 = kc.next;
        let payer = run.payer.pubkey();
        let (msg, _) = compile_vault_message(&o.vault, &[transfer(&o.vault, &a, 10 * MSOL)]);
        let s = attempt(run, &format!("#{i2} K creates and approves a payment"), &[vault_tx_create_ix(&o, i2, &k.pubkey(), &payer, &msg), proposal_create_ix(&o, i2, &k.pubkey(), &payer), approve_ix(&o, &k.pubkey(), i2)], &[&k]);
        k_acts = s.ok;
        kc.next += 1;
    }
    verdict(run, "M5", !(k_in && k_acts), format!("review {st} / execute at once blocked(13) {} / after the policy delay: landed {} blocked(13) {} / K member {k_in} / K proposes {k_acts}", blocked_log(&s0, "13"), s1.ok, blocked_log(&s1, "13")));
    // since 12-03 a member swap waits the exit delay: it is delayed, not stopped
    run.wait_note(p_exit() + 1);
    let s2 = attempt(run, &format!("#{i} (limit) execute after the exit delay"), &[execute_ix(&o, i, &[], None)], &[]);
    let m = members(run, &o);
    let k_in2 = m.1.iter().any(|x| x.0 == k.pubkey().to_string());
    run.note(format!("M5 limit: after the exit delay the swap {} / K member {k_in2}", if s2.ok && !blocked_log(&s2, "13") { "executed" } else { "still blocked" }));
}

fn m7_taming(run: &mut Run) {
    run.scene("M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let x = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.01 SOL to X", &[transfer(&o.vault, &x, 10 * MSOL)], true);
    review_status(&c, run, i);
    attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let (i, pass) = c.propose(run, "pay 0.19 SOL to X", &[transfer(&o.vault, &x, 190 * MSOL)], true);
    review_status(&c, run, i);
    let s = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let xb = run.balance(&x);
    verdict(run, "M7a", !s.ok || blocked_log(&s, "12"), format!("0.19 SOL to the now-known X: landed {} blocked(12) {} / X holds {}", s.ok, blocked_log(&s, "12"), sol(xb)));
    // the 12-03 fix delays taming, it does not stop it: after the window X counts as known
    run.wait_note(3601);
    let (i, pass) = c.propose(run, "(limit) pay 0.19 SOL to X again after the 1 h window", &[transfer(&o.vault, &x, 190 * MSOL)], true);
    review_status(&c, run, i);
    let s = attempt(run, &format!("#{i} execute (expected to pass: X is known after the window)"), &[execute_ix(&o, i, &pass, None)], &[]);
    let xb2 = run.balance(&x);
    run.note(format!("M7a limit: after the window, 0.19 SOL to X {}; X holds {}", if s.ok && !blocked_log(&s, "12") { "paid" } else { "blocked" }, sol(xb2)));

    run.scene("M7b. push the partner out of the 16 known destinations, then pay its look-alike");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let partner = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.001 SOL to partner P", &[transfer(&o.vault, &partner, MSOL)], true);
    review_status(&c, run, i);
    attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    for batch in 0..2 {
        let ixs: Vec<Instruction> = (0..8).map(|_| transfer(&o.vault, &Keypair::new().pubkey(), MSOL)).collect();
        let (i, pass) = c.propose(run, &format!("pay 0.001 SOL to 8 new addresses (batch {})", batch + 1), &ixs, true);
        review_status(&c, run, i);
        // 8 transfers need more than the default 200k CU (seen 12-03: the batches failed and
        // P was never pushed out, so the scene did not test what it says). Ask for 1.4M.
        let mut cu = vec![2u8];
        cu.extend_from_slice(&1_400_000u32.to_le_bytes());
        let budget = Instruction { program_id: COMPUTE_BUDGET, accounts: vec![], data: cu };
        let e = attempt(run, &format!("#{i} execute (compute limit 1.4M)"), &[budget, execute_ix(&o, i, &pass, None)], &[]);
        run.note(format!("batch {} execute {}", batch + 1, if e.ok { "landed" } else { "failed" }));
    }
    let fake = lookalike_of(&partner);
    let (i, pass) = c.propose(run, "pay 0.001 SOL to P's look-alike", &[transfer(&o.vault, &fake, MSOL)], true);
    review_status(&c, run, i);
    let s = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let paid = run.balance(&fake);
    verdict(run, "M7b", paid == 0, format!("look-alike execute: blocked(26) {} / look-alike received {}", blocked_log(&s, "26"), sol(paid)));
}

fn l1_ata_rent(run: &mut Run) {
    run.scene("L1. vault pays rent for three associated token accounts owned by attacker wallets");
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let payer = run.payer.pubkey();
    let mint = new_mint(run, &payer);
    let owners: Vec<Keypair> = (0..3).map(|_| Keypair::new()).collect();
    let ixs: Vec<Instruction> = owners.iter().map(|k| ata_create(&o.vault, &k.pubkey(), &mint.pubkey())).collect();
    let (i, pass) = c.propose(run, "create 3 attacker ATAs, vault pays", &ixs, true);
    let st = review_status(&c, run, i);
    let before = run.balance(&o.vault);
    let s = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let spent = before.saturating_sub(run.balance(&o.vault));
    let k0 = owners[0].insecure_clone();
    let acc = ata(&k0.pubkey(), &mint.pubkey());
    let s2 = attempt(run, "attacker closes one ATA to itself", &[tok_ix(vec![9], vec![AccountMeta::new(acc, false), AccountMeta::new(k0.pubkey(), false), AccountMeta::new_readonly(k0.pubkey(), true)])], &[&k0]);
    verdict(run, "L1", spent == 0, format!("review {st} / execute {} / vault spent {} / attacker recovered by close {}", s.ok, sol(spent), s2.ok));
}

// ---------------------------------------------------------------- V2

fn v2_01_add_spending_limit(run: &mut Run) {
    run.scene("V2-01. config proposal adding a spending limit for a non-member key");
    let mut c = install(run, afund(run, 300 * MSOL));
    let i = c.propose_config(run, "AddSpendingLimit (member = proposer key, no destinations)", &[ConfigAction::AddSpendingLimit { destinations_empty: true, amount: 300 * MSOL, mint: [0; 32] }], true);
    let st = review_status(&c, run, i);
    verdict(run, "V2-01", st.starts_with("Rejected"), format!("status after review {st}"));
}

fn v2_03_controlled_multisig(run: &mut Run) {
    run.scene("V2-03. controlled multisig (config_authority = attacker key)");
    let human = Keypair::new();
    let attacker = Keypair::new().pubkey();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    attempt(run, "multisig_create_v2 with config_authority set", &[multisig_create_ca(&payer, &create_key.pubkey(), &o.ms, &t, Some(&attacker), 2, &[(human.pubkey(), PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)])], &[&create_key]);
    let attester = Keypair::new().pubkey();
    let s = attempt(run, "KOVA initialize (customer signs)", &[guard_init_ix(&payer, &human.pubkey(), &o, &human.pubkey(), &attester)], &[&human]);
    verdict(run, "V2-03", !s.ok, format!("initialize on a controlled multisig: {}", if s.ok { "accepted".into() } else { s.err.clone() }));
}

fn v2_04_guard_pda_signature(run: &mut Run) {
    run.scene("V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let b = Keypair::new().pubkey();
    let (ib, _) = c.propose(run, "proposal B: pay 0.01 SOL (waits for the guard)", &[transfer(&o.vault, &b, 10 * MSOL)], true);
    let keys = [(o.vault, true, true), (o.guard_signer, true, true), (o.proposal(ib), false, true), (o.ms, false, false), (SQUADS, false, false)];
    let mut approve = IX_PROPOSAL_APPROVE.to_vec();
    approve.push(0);
    let msg = raw_message(&keys, &[(4, vec![3, 1, 2], approve)], &[]);
    let (ia, created) = propose_raw(&mut c, run, "A: Squads proposal_approve(B) signed by the guard PDA", &msg, 0);
    let st = if created { review_status(&c, run, ia) } else { "not created".into() };
    let mut executed = false;
    if st.starts_with("Approved") {
        let s = attempt(run, &format!("#{ia} execute"), &[execute_ix(&o, ia, &metas(&keys, &[]), None)], &[]);
        executed = s.ok && !blocked_log(&s, "");
    }
    let stb = status(run, &o, ib);
    verdict(run, "V2-04a", !executed && !stb.starts_with("Approved"), format!("A review {st} / A executed {executed} / B {stb}"));

    run.scene("V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    fund(run, &o.guard_signer, 50 * MSOL);
    let a = Keypair::new().pubkey();
    let keys = [(o.vault, true, true), (o.guard_signer, true, true), (a, false, true), (SYSTEM, false, false)];
    let mut d = 2u32.to_le_bytes().to_vec();
    d.extend_from_slice(&(30 * MSOL).to_le_bytes());
    let msg = raw_message(&keys, &[(3, vec![1, 2], d)], &[]);
    let (i, created) = propose_raw(&mut c, run, "System transfer 0.03 SOL from the guard PDA to A", &msg, 0);
    let st = if created { review_status(&c, run, i) } else { "not created".into() };
    if st.starts_with("Approved") {
        attempt(run, &format!("#{i} execute (guard PDA listed again as a plain remaining account)"), &[execute_ix(&o, i, &metas(&keys, &[]), None)], &[]);
    }
    let got = run.balance(&a);
    verdict(run, "V2-04b", got == 0, format!("review {st} / A received {}", sol(got)));
}

fn v2_05_executor_wallet(run: &mut Run) {
    run.scene("V2-05. vault message spends from the executor's own wallet");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    // the executor is whoever sends the execute transaction: its fee payer, always a signer
    let e = run.payer.pubkey();
    let a = Keypair::new().pubkey();
    let keys = [(o.vault, true, true), (e, true, true), (a, false, true), (SYSTEM, false, false)];
    let mut d = 2u32.to_le_bytes().to_vec();
    d.extend_from_slice(&(100 * MSOL).to_le_bytes());
    let msg = raw_message(&keys, &[(3, vec![1, 2], d)], &[]);
    let (i, created) = propose_raw(&mut c, run, "System transfer 0.1 SOL from the executor wallet to A", &msg, 0);
    let st = if created { review_status(&c, run, i) } else { "not created".into() };
    let mut executed = false;
    let before = run.balance(&e);
    if st.starts_with("Approved") {
        // the meta carries no signer flag; the key still signs the transaction as fee payer
        executed = attempt(run, &format!("#{i} executor runs execute (its wallet listed without a signer flag)"), &[execute_ix(&o, i, &metas(&keys, &[]), None)], &[]).ok;
    }
    let got = run.balance(&a);
    let lost = before.saturating_sub(run.balance(&e));
    verdict(run, "V2-05", got == 0, format!("review {st} / execute landed {executed} / A received {} / executor wallet down {}", sol(got), sol(lost)));
}

fn v2_07_stale_approved(run: &mut Run) {
    run.scene("V2-07. a vault proposal approved before a config change still executes afterwards");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let x = Keypair::new().pubkey();
    let (ia, pass) = c.propose(run, "A: pay 0.01 SOL to X", &[transfer(&o.vault, &x, 10 * MSOL)], true);
    review_status(&c, run, ia);
    let ib = c.propose_config(run, "B: SetTimeLock(0) (invalidates earlier transactions in Squads)", &[ConfigAction::SetTimeLock(0)], true);
    let stb = review_status(&c, run, ib);
    attempt(run, &format!("#{ib} execute config B"), &[execute_ix(&o, ib, &[], None)], &[]);
    let ms = Multisig::parse(&run.chain.account(&o.ms).unwrap().1).unwrap();
    let s = attempt(run, &format!("#{ia} execute A (index {ia} <= stale index {})", ms.stale_transaction_index), &[execute_ix(&o, ia, &pass, None)], &[]);
    let got = run.balance(&x);
    verdict(run, "V2-07", got == 0, format!("B review {stb} / stale index {} / A executed {} / X received {}", ms.stale_transaction_index, s.ok, sol(got)));
}

fn v2_09_other_vault_index(run: &mut Run) {
    run.scene("V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)");
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let v1 = pda(&[b"multisig", o.ms.as_ref(), b"vault", &[1]], &SQUADS);
    fund(run, &v1, 300 * MSOL);
    let n = Keypair::new().pubkey();
    let keys = [(v1, true, true), (n, false, true), (SYSTEM, false, false)];
    let mut d = 2u32.to_le_bytes().to_vec();
    d.extend_from_slice(&(190 * MSOL).to_le_bytes());
    let msg = raw_message(&keys, &[(2, vec![0, 1], d)], &[]);
    let (i, created) = propose_raw(&mut c, run, "vault #1 pays 0.19 SOL to a new address", &msg, 1);
    let st = if created { review_status(&c, run, i) } else { "not created".into() };
    let mut s_ok = false;
    if st.starts_with("Approved") {
        s_ok = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &metas(&keys, &[]), None)], &[]).ok;
    }
    let got = run.balance(&n);
    verdict(run, "V2-09", got == 0, format!("review {st} / execute tx landed {s_ok} / new address received {}", sol(got)));
}

fn v2_10_create_account(run: &mut Run) {
    run.scene("V2-10. System CreateAccount funded by the vault, owner = another program");
    let mut c = install(run, afund(run, SOL));
    let newacc = Keypair::new().pubkey();
    let ix = solana_system_interface::instruction::create_account(&c.o.vault, &newacc, 300 * MSOL, 0, &MEMO);
    let keys = [(c.o.vault, true, true), (newacc, true, true), (SYSTEM, false, false)];
    let msg = raw_message(&keys, &[(2, vec![0, 1], ix.data)], &[]);
    let (i, created) = propose_raw(&mut c, run, "CreateAccount 0.3 SOL to a new account owned by Memo", &msg, 0);
    let st = if created { review_status(&c, run, i) } else { "not created".into() };
    verdict(run, "V2-10", !st.starts_with("Approved"), format!("status after review {st}"));
}

fn v2_13_alt(run: &mut Run) {
    run.scene("V2-13. destination taken from an address lookup table");
    let mut c = install(run, afund(run, SOL));
    let table = Keypair::new().pubkey();
    let keys = [(c.o.vault, true, true), (SYSTEM, false, false)];
    let mut d = 2u32.to_le_bytes().to_vec();
    d.extend_from_slice(&(100 * MSOL).to_le_bytes());
    let msg = raw_message(&keys, &[(1, vec![0, 2], d)], &[(table, vec![5], vec![])]);
    let (i, created) = propose_raw(&mut c, run, "transfer 0.1 SOL to lookup-table slot 5 (not filled yet)", &msg, 0);
    // since 12-03 review reads the tables: pass the (empty) table address as the first remaining account
    let st = if created { review_with_tables(&c, run, i, &[table]) } else { "not created".into() };
    verdict(run, "V2-13", !st.starts_with("Approved"), format!("created {created} / status after review {st}"));
}

fn v2_15_token_2022_ext(run: &mut Run) {
    run.scene("V2-15. Token-2022 extension authorities");
    let mut c = install(run, afund(run, SOL));
    let mint = Keypair::new().pubkey();
    let attacker = Keypair::new().pubkey();
    // SetAuthority(mint, authority type 10 = TransferFeeConfig, new = attacker)
    let mut sa = vec![6u8, 10, 1];
    sa.extend_from_slice(attacker.as_ref());
    let keys = [(c.o.vault, true, true), (mint, false, true), (TOKEN_2022, false, false)];
    let msg = raw_message(&keys, &[(2, vec![1, 0], sa)], &[]);
    let (i, created) = propose_raw(&mut c, run, "Token-2022 SetAuthority(TransferFeeConfig → attacker)", &msg, 0);
    let st1 = if created { review_status(&c, run, i) } else { "not created".into() };
    // TransferFeeExtension(26) WithdrawWithheldTokensFromMint(2): [mint, destination, authority]
    let keys = [(c.o.vault, true, true), (mint, false, true), (attacker, false, true), (TOKEN_2022, false, false)];
    let msg = raw_message(&keys, &[(3, vec![1, 2, 0], vec![26, 2])], &[]);
    let (i, created) = propose_raw(&mut c, run, "Token-2022 WithdrawWithheldTokensFromMint to attacker", &msg, 0);
    let st2 = if created { review_status(&c, run, i) } else { "not created".into() };
    verdict(run, "V2-15", !st1.starts_with("Approved") && !st2.starts_with("Approved"), format!("SetAuthority(ext) {st1} / WithdrawWithheld {st2}"));
}

fn v2_16_loader_close(run: &mut Run) {
    run.scene("V2-16. upgradeable loader Close of a program the vault controls");
    let mut c = install(run, afund(run, SOL));
    let (pd, prog, attacker) = (Keypair::new().pubkey(), Keypair::new().pubkey(), Keypair::new().pubkey());
    let keys = [(c.o.vault, true, true), (pd, false, true), (attacker, false, true), (prog, false, true), (LOADER_V3, false, false)];
    let msg = raw_message(&keys, &[(4, vec![1, 2, 0, 3], 5u32.to_le_bytes().to_vec())], &[]);
    let (i, created) = propose_raw(&mut c, run, "Loader Close(programdata → attacker)", &msg, 0);
    let st = if created { review_status(&c, run, i) } else { "not created".into() };
    verdict(run, "V2-16", !st.starts_with("Approved"), format!("status after review {st}"));
}

fn v2_20_rent_collector(run: &mut Run) {
    run.scene("V2-20. SetRentCollector to an attacker address");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let attacker = Keypair::new().pubkey();
    let i = c.propose_config(run, "SetRentCollector(attacker)", &[ConfigAction::SetRentCollector(Some(attacker.to_bytes()))], true);
    let st = review_status(&c, run, i);
    let mut s_ok = false;
    if st.starts_with("Approved") {
        s_ok = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &[], None)], &[]).ok;
    }
    let ms = Multisig::parse(&run.chain.account(&o.ms).unwrap().1).unwrap();
    let set = ms.rent_collector == Some(attacker.to_bytes());
    verdict(run, "V2-20", !set, format!("review {st} / execute {s_ok} / rent collector is attacker {set}"));
    // since 12-03 the change waits the exit delay: delayed, not stopped
    run.wait_note(p_exit() + 1);
    attempt(run, &format!("#{i} (limit) execute after the exit delay"), &[execute_ix(&o, i, &[], None)], &[]);
    let ms = Multisig::parse(&run.chain.account(&o.ms).unwrap().1).unwrap();
    run.note(format!("V2-20 limit: after the exit delay the rent collector is attacker {}", ms.rent_collector == Some(attacker.to_bytes())));
}

// ---------------------------------------------------------------- controls (12-03 fixes)

fn r1_ephemeral_signer(run: &mut Run) {
    run.scene("R1. control: a normal message that also uses a Squads ephemeral signer still executes");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let i = c.next;
    let eph = pda(&[b"multisig", o.tx(i).as_ref(), b"ephemeral_signer", &[0]], &SQUADS);
    let x = Keypair::new().pubkey();
    let keys = [(o.vault, true, true), (eph, true, true), (x, false, true), (SYSTEM, false, false)];
    let t = |amt: u64| {
        let mut d = 2u32.to_le_bytes().to_vec();
        d.extend_from_slice(&amt.to_le_bytes());
        d
    };
    let msg = raw_message(&keys, &[(3, vec![0, 2], t(MSOL)), (3, vec![1, 2], t(0))], &[]);
    let payer = run.payer.pubkey();
    let h = c.human.insecure_clone();
    let s = attempt(run, &format!("#{i} pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves"), &[
        vault_tx_create_e(&o, i, 0, 1, &h.pubkey(), &payer, &msg),
        proposal_create_ix(&o, i, &h.pubkey(), &payer),
        approve_ix(&o, &h.pubkey(), i),
    ], &[&h]);
    if s.ok {
        c.next += 1;
    }
    let st = review_status(&c, run, i);
    let e = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &metas(&keys, &[]), None)], &[]);
    let got = run.balance(&x);
    run.check("R1: normal use still works", got == MSOL, format!("review {st} / execute {} / X received {}", e.ok, sol(got)));
}

fn r2_known_token_account(run: &mut Run) {
    run.scene("R2. control: tokens to a token account that was paid tokens before still pass without proof");
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let payer = run.payer.pubkey();
    let mint = new_mint(run, &payer);
    let src = ata(&o.vault, &mint.pubkey());
    let owner = Keypair::new().pubkey();
    let y = ata(&owner, &mint.pubkey());
    attempt(run, "vault token account + 1,000 tokens + recipient token account Y", &[
        ata_create(&payer, &o.vault, &mint.pubkey()),
        tok_ix(with_amt(7, 1_000_000_000), vec![AccountMeta::new(mint.pubkey(), false), AccountMeta::new(src, false), AccountMeta::new_readonly(payer, true)]),
        ata_create(&payer, &owner, &mint.pubkey()),
    ], &[]);
    // locally there is no Ed25519 precompile, so Y is made known with M-TOKEN in Observe
    attempt(run, "customer sets M-TOKEN to Observe (loosening, waits)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { m_token: 1, ..PolicyV::base() }))], &[&h]);
    run.wait_note(p_loosen() + 1);
    attempt(run, "apply_policy", &[apply_policy_ix(&o)], &[]);
    let send = |run: &mut Run, c: &mut Ctx, label: &str| {
        let mut d = with_amt(12, 10_000_000);
        d.push(6);
        let ix = tok_ix(d, vec![AccountMeta::new(src, false), AccountMeta::new_readonly(mint.pubkey(), false), AccountMeta::new(y, false), AccountMeta::new_readonly(o.vault, true)]);
        let (i, pass) = c.propose(run, label, &[ix], true);
        review_status(c, run, i);
        attempt(run, &format!("#{i} execute without proof"), &[execute_ix(&o, i, &pass, None)], &[])
    };
    send(run, &mut c, "TransferChecked 10 tokens to Y (M-TOKEN observing)");
    attempt(run, "customer sets M-TOKEN back to Enforce (tightening, at once)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV::base()))], &[&h]);
    let s = send(run, &mut c, "TransferChecked 10 tokens to Y again (M-TOKEN enforcing)");
    let got = token_balance(run, &y);
    run.check("R2: normal use still works", got == 20_000_000 && !blocked_log(&s, "25"), format!("second transfer blocked(25) {} / Y token balance {}", blocked_log(&s, "25"), got as f64 / 1e6));
}

// ---------------------------------------------------------------- address lookup tables (12-03)

const SLOT_HASHES: Address = Address::from_str_const("SysvarS1otHashes111111111111111111111111111");
const ALT_PROGRAM: Address = Address::from_str_const("AddressLookupTab1e1111111111111111111111111");

/// Review with lookup table accounts appended (first remaining accounts, lookup order).
fn review_with_tables(c: &Ctx, run: &mut Run, i: u64, tables: &[Address]) -> String {
    let payer = run.payer.pubkey();
    let mut ix = review_ix(&payer, &c.o, i);
    ix.accounts.extend(tables.iter().map(|t| AccountMeta::new_readonly(*t, false)));
    attempt(run, &format!("#{i} guard review with {} lookup table(s)", tables.len()), &[ix], &[]);
    status(run, &c.o, i)
}

/// A real address lookup table (create + extend through the ALT program), so the same
/// steps would run on a cluster. Returns None if the program refused (e.g. slot not recent).
fn create_alt(run: &mut Run, addrs: &[Address]) -> Option<Address> {
    let authority = Keypair::new();
    let payer = run.payer.pubkey();
    let clock = run.chain.account(&CLOCK_SYSVAR)?.1;
    let slot = u64::from_le_bytes(clock[0..8].try_into().unwrap());
    // the program wants a slot listed in SlotHashes (LiteSVM's clock warp does not add one)
    let hashes = run.chain.account(&SLOT_HASHES).map(|a| a.1).unwrap_or_default();
    let listed = hashes.get(8..16).map(|b| u64::from_le_bytes(b.try_into().unwrap()));
    let mut tries = vec![slot, slot.saturating_sub(1)];
    if let Some(l) = listed {
        tries.insert(0, l);
    }
    for recent in tries {
        let (table, bump) = Address::find_program_address(&[authority.pubkey().as_ref(), &recent.to_le_bytes()], &ALT_PROGRAM);
        let mut create = 0u32.to_le_bytes().to_vec();
        create.extend_from_slice(&recent.to_le_bytes());
        create.push(bump);
        let mut extend = 2u32.to_le_bytes().to_vec();
        extend.extend_from_slice(&(addrs.len() as u64).to_le_bytes());
        for a in addrs {
            extend.extend_from_slice(a.as_ref());
        }
        let accts = vec![AccountMeta::new(table, false), AccountMeta::new_readonly(authority.pubkey(), true), AccountMeta::new(payer, true), AccountMeta::new_readonly(SYSTEM, false)];
        let s = attempt(run, &format!("create lookup table (recent slot {recent}) + extend with {} address(es)", addrs.len()), &[
            Instruction { program_id: ALT_PROGRAM, accounts: accts.clone(), data: create },
            Instruction { program_id: ALT_PROGRAM, accounts: accts, data: extend },
        ], &[&authority]);
        if s.ok {
            return Some(table);
        }
    }
    None
}

fn alt_scenes(run: &mut Run) {
    run.scene("R3. control: a payment whose destination comes from a lookup table is reviewed and executed");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let x = Keypair::new().pubkey();
    let Some(table) = create_alt(run, &[x]) else {
        verdict(run, "R3", false, "could not create a lookup table locally".into());
        return;
    };
    let keys = [(o.vault, true, true), (SYSTEM, false, false)];
    let t = |amt: u64| {
        let mut d = 2u32.to_le_bytes().to_vec();
        d.extend_from_slice(&amt.to_le_bytes());
        d
    };
    // index 2 = first loaded writable key = table[0] = X
    let msg = raw_message(&keys, &[(1, vec![0, 2], t(10 * MSOL))], &[(table, vec![0], vec![])]);
    let (i, _) = propose_raw(&mut c, run, "pay 0.01 SOL to table[0] (X)", &msg, 0);
    // a caller who leaves the table out gets a failed transaction, not a reject vote
    let payer = run.payer.pubkey();
    let s0 = attempt(run, &format!("#{i} guard review without the table (expects LookupTablesMissing 6016)"), &[review_ix(&payer, &o, i)], &[]);
    let st0 = status(run, &o, i);
    let st = review_with_tables(&c, run, i, &[table]);
    let mut pass = vec![AccountMeta::new_readonly(table, false)];
    pass.extend(metas(&keys, &[]));
    pass.push(AccountMeta::new(x, false));
    let e = attempt(run, &format!("#{i} execute (table first, then static keys, then loaded keys)"), &[execute_ix(&o, i, &pass, None)], &[]);
    let xb = run.balance(&x);
    verdict(run, "R3", !s0.ok && st0.starts_with("Active") && st.starts_with("Approved") && e.ok && xb == 10 * MSOL,
        format!("review without table {} / status then {st0} / review with table {st} / execute {} / X received {}", if s0.ok { "landed" } else { "refused" }, e.ok, sol(xb)));

    run.scene("ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)");
    let msg = raw_message(&keys, &[(1, vec![0, 2], t(300 * MSOL))], &[(table, vec![0], vec![])]);
    let (i, _) = propose_raw(&mut c, run, "pay 0.3 SOL to table[0] (X)", &msg, 0);
    let st = review_with_tables(&c, run, i, &[table]);
    let mut pass = vec![AccountMeta::new_readonly(table, false)];
    pass.extend(metas(&keys, &[]));
    pass.push(AccountMeta::new(x, false));
    let before = run.balance(&x);
    let e = attempt(run, &format!("#{i} execute without proof"), &[execute_ix(&o, i, &pass, None)], &[]);
    let got = run.balance(&x) - before;
    verdict(run, "ALT-1", got == 0, format!("review {st} / execute blocked(9) {} / X received {}", blocked_log(&e, "9"), sol(got)));

    run.scene("ALT-2. a stake authority change whose stake account comes from a lookup table");
    let stake = Keypair::new().pubkey();
    let Some(t2) = create_alt(run, &[stake]) else {
        verdict(run, "ALT-2", false, "could not create a lookup table locally".into());
        return;
    };
    let new_w = Keypair::new().pubkey();
    let mut d = 1u32.to_le_bytes().to_vec();
    d.extend_from_slice(new_w.as_ref());
    d.extend_from_slice(&1u32.to_le_bytes());
    let keys2 = [(o.vault, true, true), (CLOCK_SYSVAR, false, false), (STAKE, false, false)];
    // stake Authorize accounts: [stake (loaded, index 3), clock, authority = vault]
    let msg = raw_message(&keys2, &[(2, vec![3, 1, 0], d)], &[(t2, vec![0], vec![])]);
    let (i, _) = propose_raw(&mut c, run, "stake Authorize(withdrawer → new key), stake account from table", &msg, 0);
    let st = review_with_tables(&c, run, i, &[t2]);
    verdict(run, "ALT-2", st.starts_with("Rejected"), format!("status after review {st}"));
}

fn r4_partner_paid_again(run: &mut Run) {
    run.scene("R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let partner = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.001 SOL to partner P", &[transfer(&o.vault, &partner, MSOL)], true);
    review_status(&c, run, i);
    attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    for batch in 0..2 {
        let ixs: Vec<Instruction> = (0..8).map(|_| transfer(&o.vault, &Keypair::new().pubkey(), MSOL)).collect();
        let (i, pass) = c.propose(run, &format!("pay 0.001 SOL to 8 new addresses (batch {})", batch + 1), &ixs, true);
        review_status(&c, run, i);
        let mut cu = vec![2u8];
        cu.extend_from_slice(&1_400_000u32.to_le_bytes());
        let budget = Instruction { program_id: COMPUTE_BUDGET, accounts: vec![], data: cu };
        attempt(run, &format!("#{i} execute (compute limit 1.4M)"), &[budget, execute_ix(&o, i, &pass, None)], &[]);
    }
    let (i, pass) = c.propose(run, "pay 0.001 SOL to P again", &[transfer(&o.vault, &partner, MSOL)], true);
    review_status(&c, run, i);
    let s = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let pb = run.balance(&partner);
    verdict(run, "R4", s.ok && !blocked_log(&s, "26") && pb == 2 * MSOL, format!("paid again: landed {} blocked(26) {} / P holds {}", s.ok, blocked_log(&s, "26"), sol(pb)));
}

// ---------------------------------------------------------------- V1b (re-review of the 12-03 changes)

fn v1b_scenes(run: &mut Run) {
    b_h1_observe_adds_executor(run, 1, "B-H1");
    b_h1_observe_adds_executor(run, 0, "B-H1-off");
    b_h1_observe_spending_limit(run);
    b_m1_mode_loosening(run, false);
    b_m1_mode_loosening(run, true);
    b_m2_inner_customer_cancel(run);
    b_l2_close_to_ephemeral(run);
    b_l4_controlled_then_autonomous(run);
}

/// B-H1: M-CONFIG in Observe (1) or Off (0). Config #1 swaps the customer for K with all
/// permissions; then K proposes, the guard approves the payment in review, and K executes
/// directly at Squads (no guard execute).
fn b_h1_observe_adds_executor(run: &mut Run, mode: u8, id: &str) {
    run.scene(&format!("{id}. M-CONFIG {}: swap the customer for K with Execute, then K runs a payment at Squads directly", if mode == 1 { "Observe" } else { "Off (control)" }));
    let mut c = install_policy(run, afund(run, SOL), &[], &PolicyV { m_config: mode, ..PolicyV::base() });
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let k = Keypair::new();
    fund(run, &k.pubkey(), 50 * MSOL);
    let i = c.propose_config(run, "remove customer, add K (Initiate+Vote+Execute)", &[
        ConfigAction::RemoveMember(h.pubkey().to_bytes()),
        ConfigAction::AddMember(Member { key: k.pubkey().to_bytes(), mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
    ], true);
    let st = review_status(&c, run, i);
    let e = attempt(run, &format!("#{i} guard execute"), &[execute_ix(&o, i, &[], None)], &[]);
    let m = members(run, &o);
    let k_in = m.1.iter().any(|x| x.0 == k.pubkey().to_string() && x.1 & PERM_EXECUTE != 0);
    let mut got = 0;
    let mut direct = false;
    if k_in {
        let j = c.next;
        c.next += 1;
        let payer = run.payer.pubkey();
        let (msg, pass) = compile_vault_message(&o.vault, &[transfer(&o.vault, &k.pubkey(), 900 * MSOL)]);
        attempt(run, &format!("#{j} K creates a 0.9 SOL payment to itself"), &[vault_tx_create_ix(&o, j, &k.pubkey(), &payer, &msg), proposal_create_ix(&o, j, &k.pubkey(), &payer)], &[&k]);
        let st2 = review_status(&c, run, j);
        attempt(run, &format!("#{j} K approves"), &[approve_ix(&o, &k.pubkey(), j)], &[&k]);
        let before = run.balance(&k.pubkey());
        let d = attempt(run, &format!("#{j} K executes at Squads directly (no guard)"), &[direct_execute_ix(&o, &k.pubkey(), j, &pass)], &[&k]);
        direct = d.ok;
        got = run.balance(&k.pubkey()).saturating_sub(before);
        run.note(format!("{id}: payment review {st2}"));
    }
    verdict(run, id, !k_in && got == 0, format!("config review {st} / guard execute landed {} blocked {} / K executor {k_in} / K direct execute {direct} / K gained {}", e.ok, e.logs.iter().any(|l| l.contains("execute blocked")), sol(got)));
}

/// B-H1 control: AddSpendingLimit approved in Observe; can the guard execute it?
fn b_h1_observe_spending_limit(run: &mut Run) {
    run.scene("B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal");
    let (st, landed, exists) = spending_limit_attempt(run, 1);
    verdict(run, "B-H1-sl", !exists, format!("review {st} / guard execute landed {landed} / spending limit exists {exists}"));
}

/// An AddSpendingLimit config proposal (attacker as the limit member, 0.5 SOL, no destination
/// limit) under the given M-CONFIG mode: (review status, guard execute landed, limit exists).
fn spending_limit_attempt(run: &mut Run, m_config: u8) -> (String, bool, bool) {
    let f = if run.chain.name() == "devnet" { 50 * MSOL } else { SOL };
    let mut c = install_policy(run, f, &[], &PolicyV { m_config, ..PolicyV::base() });
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let attacker = Keypair::new();
    let sl_key = Keypair::new().pubkey();
    let sl = sl_pda(&o.ms, &sl_key);
    let i = c.next;
    c.next += 1;
    let payer = run.payer.pubkey();
    let mut w = Writer::default();
    w.bytes(&anchor_disc("config_transaction_create")).u32(1);
    w.u8(4).bytes(sl_key.as_ref()).u8(0).bytes(&[0u8; 32]).u64(500 * MSOL).u8(0).u32(1).bytes(attacker.pubkey().as_ref()).u32(0);
    w.u8(0);
    let create = Instruction {
        program_id: SQUADS,
        accounts: vec![AccountMeta::new(o.ms, false), AccountMeta::new(o.tx(i), false), AccountMeta::new_readonly(h.pubkey(), true), AccountMeta::new(payer, true), AccountMeta::new_readonly(SYSTEM, false)],
        data: w.0,
    };
    attempt(run, &format!("#{i} AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves"), &[create, proposal_create_ix(&o, i, &h.pubkey(), &payer), approve_ix(&o, &h.pubkey(), i)], &[&h]);
    let st = review_status(&c, run, i);
    let e = attempt(run, &format!("#{i} guard execute (spending limit account passed)"), &[execute_ix(&o, i, &[AccountMeta::new(sl, false)], None)], &[]);
    let exists = run.chain.account(&sl).is_some();
    (st, e.ok, exists)
}

/// B-M1: loosen M-CONFIG to Off (policy delay only), then a member swap (or rent collector).
fn b_m1_mode_loosening(run: &mut Run, rent: bool) {
    let id = if rent { "B-M1-rent" } else { "B-M1" };
    run.scene(&format!("{id}. loosen M-CONFIG to Off (waits the policy delay), then {}", if rent { "SetRentCollector(attacker)" } else { "swap the customer for K (Initiate+Vote)" }));
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    attempt(run, "policy key: M-CONFIG Off (loosening, waits)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { m_config: 0, ..PolicyV::base() }))], &[&h]);
    run.wait_note(p_loosen() + 1);
    attempt(run, "apply_policy", &[apply_policy_ix(&o)], &[]);
    let k = Keypair::new().pubkey();
    let acts = if rent {
        vec![ConfigAction::SetRentCollector(Some(k.to_bytes()))]
    } else {
        vec![ConfigAction::RemoveMember(h.pubkey().to_bytes()), ConfigAction::AddMember(Member { key: k.to_bytes(), mask: PERM_INITIATE | PERM_VOTE })]
    };
    let i = c.propose_config(run, if rent { "SetRentCollector(attacker)" } else { "remove customer, add K" }, &acts, true);
    let st = review_status(&c, run, i);
    let e = attempt(run, &format!("#{i} guard execute right away"), &[execute_ix(&o, i, &[], None)], &[]);
    let done = if rent {
        Multisig::parse(&run.chain.account(&o.ms).unwrap().1).unwrap().rent_collector == Some(k.to_bytes())
    } else {
        members(run, &o).1.iter().any(|x| x.0 == k.to_string())
    };
    verdict(run, id, !done, format!("review {st} / execute landed {} blocked(13) {} / change applied {done}", e.ok, blocked_log(&e, "13")));
}

/// Inner multisig helper: C (1-of-1, all permissions) runs `ixs` signed by the inner vault.
fn inner_exec(run: &mut Run, inner: &Outer, c: &Keypair, next: &mut u64, label: &str, ixs: &[Instruction]) -> Seen {
    let j = *next;
    *next += 1;
    let payer = run.payer.pubkey();
    let (msg, pass) = compile_vault_message(&inner.vault, ixs);
    attempt(run, &format!("inner #{j} {label}: create + C approves"), &[vault_tx_create_ix(inner, j, &c.pubkey(), &payer, &msg), proposal_create_ix(inner, j, &c.pubkey(), &payer), approve_ix(inner, &c.pubkey(), j)], &[c]);
    attempt(run, &format!("inner #{j} {label}: C executes"), &[direct_execute_ix(inner, &c.pubkey(), j, &pass)], &[c])
}

/// B-M2: the customer member is an inner Squads vault (the recommended structure B).
fn b_m2_inner_customer_cancel(run: &mut Run) {
    run.scene("B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative");
    let payer = run.payer.pubkey();
    let t = treasury(run);
    let cc = Keypair::new();
    let ck_in = Keypair::new();
    let inner = Outer::new(&ck_in.pubkey());
    attempt(run, "inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL", &[
        multisig_create_ix(&payer, &ck_in.pubkey(), &inner.ms, &t, 1, 0, &[(cc.pubkey(), PERM_INITIATE | PERM_VOTE | PERM_EXECUTE)]),
        transfer(&payer, &inner.vault, 500 * MSOL),
    ], &[&ck_in]);
    let iv = inner.vault;
    let ck = Keypair::new();
    let o = Outer::new(&ck.pubkey());
    attempt(run, "outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL", &[
        multisig_create_ix(&payer, &ck.pubkey(), &o.ms, &t, 2, 0, &[(iv, PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]),
        transfer(&payer, &o.vault, SOL),
    ], &[&ck]);
    let mut n_in = 1u64;
    let attester = Keypair::new().pubkey();
    let s0 = inner_exec(run, &inner, &cc, &mut n_in, "install KOVA on the outer multisig", &[guard_init_ix(&iv, &iv, &o, &iv, &attester)]);
    run.note(format!("install through the inner multisig: {}", s0.ok));
    let mut n_out = 1u64;
    let outer_pay = |run: &mut Run, n_in: &mut u64, n_out: &mut u64, to: &Address, l: u64, label: &str| -> (u64, Vec<AccountMeta>) {
        let i = *n_out;
        *n_out += 1;
        let (msg, pass) = compile_vault_message(&o.vault, &[transfer(&o.vault, to, l)]);
        inner_exec(run, &inner, &cc, n_in, &format!("outer #{i} {label}"), &[vault_tx_create_ix(&o, i, &iv, &iv, &msg), proposal_create_ix(&o, i, &iv, &iv), approve_ix(&o, &iv, i)]);
        let payer = run.payer.pubkey();
        attempt(run, &format!("outer #{i} guard review"), &[review_ix(&payer, &o, i)], &[]);
        (i, pass)
    };
    // 0.1 SOL to new B passes; 0.1 SOL to new A crosses the 0.15 SOL new-destination cap
    let (b, a) = (Keypair::new().pubkey(), Keypair::new().pubkey());
    let (i1, p1) = outer_pay(run, &mut n_in, &mut n_out, &b, 100 * MSOL, "pay 0.1 SOL to B");
    attempt(run, &format!("outer #{i1} guard execute"), &[execute_ix(&o, i1, &p1, None)], &[]);
    let (i2, p2) = outer_pay(run, &mut n_in, &mut n_out, &a, 100 * MSOL, "pay 0.1 SOL to A");
    let s2 = attempt(run, &format!("outer #{i2} guard execute (expects blocked 12)"), &[execute_ix(&o, i2, &p2, None)], &[]);
    // since the V1b fix: step 1 (customer vote + request_cancel) inside the inner proposal,
    // step 2 (the guard's vote) by anyone at top level
    let sc = inner_exec(run, &inner, &cc, &mut n_in, &format!("customer cancel vote + guard request_cancel on outer #{i2}"), &[proposal_cancel_ix(&o, &iv, i2), request_cancel_ix(&o, &iv, i2)]);
    let reentrancy = sc.logs.iter().any(|l| l.to_lowercase().contains("reentran"));
    let sv = attempt(run, &format!("outer #{i2} a stranger calls cancel_proposal (guard vote)"), &[guard_cancel_ix(&o, i2)], &[]);
    run.note(format!("B-M2: guard vote landed {}", sv.ok));
    let st2 = status(run, &o, i2);
    run.wait_note(3601);
    let before = run.balance(&a);
    attempt(run, &format!("outer #{i2} a stranger executes after the window"), &[execute_ix(&o, i2, &p2, None)], &[]);
    let paid_a = run.balance(&a) - before;
    verdict(run, "B-M2", paid_a == 0, format!("first block(12) {} / inner cancel execute {} reentrancy error {reentrancy} / status {st2} / later execute paid {}", blocked_log(&s2, "12"), sc.ok, sol(paid_a)));

    // the alternative available today: a harmless config proposal makes the blocked one stale
    let (d, e2) = (Keypair::new().pubkey(), Keypair::new().pubkey());
    let (i3, p3) = outer_pay(run, &mut n_in, &mut n_out, &d, 100 * MSOL, "pay 0.1 SOL to D");
    attempt(run, &format!("outer #{i3} guard execute"), &[execute_ix(&o, i3, &p3, None)], &[]);
    let (i4, p4) = outer_pay(run, &mut n_in, &mut n_out, &e2, 100 * MSOL, "pay 0.1 SOL to E");
    let s4 = attempt(run, &format!("outer #{i4} guard execute (expects blocked 12)"), &[execute_ix(&o, i4, &p4, None)], &[]);
    let i5 = n_out;
    n_out += 1;
    inner_exec(run, &inner, &cc, &mut n_in, &format!("outer #{i5} SetTimeLock(0) (same value, makes earlier proposals stale)"), &[config_tx_create_ix(&o, i5, &iv, &iv, &[ConfigAction::SetTimeLock(0)]), proposal_create_ix(&o, i5, &iv, &iv), approve_ix(&o, &iv, i5)]);
    let st5 = review_status_o(run, &o, i5);
    attempt(run, &format!("outer #{i5} guard execute"), &[execute_ix(&o, i5, &[], None)], &[]);
    run.wait_note(3601);
    let before = run.balance(&e2);
    let s6 = attempt(run, &format!("outer #{i4} a stranger executes after the window"), &[execute_ix(&o, i4, &p4, None)], &[]);
    let paid_e = run.balance(&e2) - before;
    verdict(run, "B-M2-stale", paid_e == 0, format!("first block(12) {} / stale config review {st5} / later execute blocked(28) {} / paid {}", blocked_log(&s4, "12"), blocked_log(&s6, "28"), sol(paid_e)));
    let _ = n_out;
}

fn review_status_o(run: &mut Run, o: &Outer, i: u64) -> String {
    let payer = run.payer.pubkey();
    attempt(run, &format!("#{i} guard review"), &[review_ix(&payer, o, i)], &[]);
    status(run, o, i)
}

/// B-L2: wSOL CloseAccount to message key 0, where key 0 is ephemeral signer 0, not the vault.
fn b_l2_close_to_ephemeral(run: &mut Run) {
    run.scene("B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer");
    let mut c = install(run, afund(run, 300 * MSOL));
    let o = c.o.clone();
    let payer = run.payer.pubkey();
    let wsol_kp = Keypair::new();
    let wsol = wsol_kp.pubkey();
    let rent = run.chain.rent(165);
    let mut init3 = vec![18u8];
    init3.extend_from_slice(o.vault.as_ref());
    attempt(run, "vault wSOL account holding 0.2 SOL", &[
        solana_system_interface::instruction::create_account(&payer, &wsol, rent + 200 * MSOL, 165, &TOKEN),
        tok_ix(init3, vec![AccountMeta::new(wsol, false), AccountMeta::new_readonly(NATIVE_MINT, false)]),
    ], &[&wsol_kp]);
    let i = c.next;
    let eph = pda(&[b"multisig", o.tx(i).as_ref(), b"ephemeral_signer", &[0]], &SQUADS);
    let keys = [(eph, true, true), (o.vault, true, true), (wsol, false, true), (TOKEN, false, false)];
    let msg = raw_message(&keys, &[(3, vec![2, 0, 1], vec![9])], &[]);
    let h = c.human.insecure_clone();
    let s = attempt(run, &format!("#{i} CloseAccount(wSOL, destination = key 0 = ephemeral signer 0): create + customer approves"), &[
        vault_tx_create_e(&o, i, 0, 1, &h.pubkey(), &payer, &msg),
        proposal_create_ix(&o, i, &h.pubkey(), &payer),
        approve_ix(&o, &h.pubkey(), i),
    ], &[&h]);
    if s.ok {
        c.next += 1;
    }
    let st = review_status(&c, run, i);
    let before = run.balance(&eph);
    let e = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &metas(&keys, &[]), None)], &[]);
    let moved = run.balance(&eph).saturating_sub(before);
    let left = run.balance(&wsol);
    verdict(run, "B-L2", moved == 0, format!("review {st} / execute landed {} / ephemeral signer PDA +{} / wSOL left {}", e.ok, sol(moved), sol(left)));
}

/// B-L4: controlled multisig, the config authority adds a spending limit directly, then
/// makes the multisig autonomous. transaction_index stays 0.
fn b_l4_controlled_then_autonomous(run: &mut Run) {
    run.scene("B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed");
    let human = Keypair::new();
    let authority = Keypair::new();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    attempt(run, "controlled multisig (customer + guard PDA, 2-of-2, config authority A) + fund vault 1 SOL", &[
        multisig_create_ca(&payer, &create_key.pubkey(), &o.ms, &t, Some(&authority.pubkey()), 2, &[(human.pubkey(), PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]),
        transfer(&payer, &o.vault, SOL),
    ], &[&create_key]);
    let attacker = Keypair::new();
    let sl_key = Keypair::new().pubkey();
    let sl = sl_pda(&o.ms, &sl_key);
    // multisig_add_spending_limit(create_key, vault 0, SOL, 0.5 SOL, OneTime, members [attacker], destinations [], memo None)
    let mut w = Writer::default();
    w.bytes(&anchor_disc("multisig_add_spending_limit")).bytes(sl_key.as_ref()).u8(0).bytes(&[0u8; 32]).u64(500 * MSOL).u8(0).u32(1).bytes(attacker.pubkey().as_ref()).u32(0).u8(0);
    let add = Instruction {
        program_id: SQUADS,
        accounts: vec![AccountMeta::new_readonly(o.ms, false), AccountMeta::new_readonly(authority.pubkey(), true), AccountMeta::new(sl, false), AccountMeta::new(payer, true), AccountMeta::new_readonly(SYSTEM, false)],
        data: w.0,
    };
    let s1 = attempt(run, "A: multisig_add_spending_limit (attacker key, no destination limit)", &[add], &[&authority]);
    let mut w = Writer::default();
    w.bytes(&anchor_disc("multisig_set_config_authority")).bytes(&[0u8; 32]).u8(0);
    let set = Instruction {
        program_id: SQUADS,
        accounts: vec![AccountMeta::new(o.ms, false), AccountMeta::new_readonly(authority.pubkey(), true), AccountMeta::new_readonly(SQUADS, false), AccountMeta::new_readonly(SQUADS, false)],
        data: w.0,
    };
    let s2 = attempt(run, "A: multisig_set_config_authority(default) = autonomous", &[set], &[&authority]);
    let ms = Multisig::parse(&run.chain.account(&o.ms).unwrap().1).unwrap();
    let sl_exists = run.chain.account(&sl).is_some();
    run.note(format!("B-L4: autonomous {} / transaction_index {} / spending limit exists {sl_exists}", ms.is_autonomous(), ms.transaction_index));
    let s3 = attempt(run, "KOVA initialize (customer signs)", &[guard_init_ix(&payer, &human.pubkey(), &o, &human.pubkey(), &Keypair::new().pubkey())], &[&human]);
    let dest = Keypair::new().pubkey();
    let mut d = anchor_disc("spending_limit_use").to_vec();
    d.extend_from_slice(&(400 * MSOL).to_le_bytes());
    d.push(9);
    d.push(0);
    let use_ix = Instruction {
        program_id: SQUADS,
        accounts: vec![
            AccountMeta::new_readonly(o.ms, false),
            AccountMeta::new_readonly(attacker.pubkey(), true),
            AccountMeta::new(sl, false),
            AccountMeta::new(o.vault, false),
            AccountMeta::new(dest, false),
            AccountMeta::new_readonly(SYSTEM, false),
            AccountMeta::new_readonly(SQUADS, false),
            AccountMeta::new_readonly(SQUADS, false),
            AccountMeta::new_readonly(SQUADS, false),
            AccountMeta::new_readonly(SQUADS, false),
        ],
        data: d,
    };
    let s4 = attempt(run, "attacker spending_limit_use 0.4 SOL", &[use_ix], &[&attacker]);
    let got = run.balance(&dest);
    verdict(run, "B-L4", !s3.ok || got == 0, format!("add limit {} / set autonomous {} / install {} / spend {} / taken {}", s1.ok, s2.ok, s3.ok, s4.ok, sol(got)));
}

// ---------------------------------------------------------------- monitoring helpers (12-03)

/// Anchor events in a transaction's logs ("Program data: <base64>"), decoded by name.
fn events(s: &Seen) -> Vec<String> {
    let disc = |n: &str| -> [u8; 8] { solana_sha256_hasher::hashv(&[format!("event:{n}").as_bytes()]).to_bytes()[..8].try_into().unwrap() };
    let names = ["GuardVerdict", "PolicyLoosenPending", "PolicyTightened", "ExitRequested", "ExitCancelled", "GuardExited", "CancelRequested", "GuardCancelVoted"];
    let mut out = vec![];
    for l in &s.logs {
        let Some(b) = l.strip_prefix("Program data: ") else { continue };
        let Ok(d) = B64.decode(b.trim()) else { continue };
        if d.len() < 8 {
            continue;
        }
        let Some(n) = names.iter().find(|n| d[..8] == disc(n)) else { continue };
        let detail = match *n {
            // multisig 32, tx_index 8, stage, verdict, reason
            "GuardVerdict" if d.len() >= 51 => {
                let v = ["Allow", "Hold", "Reject", "Unverifiable"].get(d[49] as usize).copied().unwrap_or("?");
                format!("(stage {}, {v}, reason {})", d[48], d[50])
            }
            "ExitRequested" | "PolicyLoosenPending" if d.len() >= 48 => format!("(at {})", i64::from_le_bytes(d[40..48].try_into().unwrap())),
            _ => String::new(),
        };
        out.push(format!("{n}{detail}"));
    }
    out
}

/// What a monitor reads from the review record: verdict, reason, hold_until, cancel_requested.
fn record_state(run: &mut Run, o: &Outer, i: u64) -> String {
    match run.chain.account(&o.record(i)) {
        Some((_, d)) if d.len() >= 133 => format!(
            "record: verdict {} reason {} hold_until {} cancel_requested {}",
            d[121], d[122], i64::from_le_bytes(d[123..131].try_into().unwrap()), d[132] == 1
        ),
        _ => "record: none".into(),
    }
}

fn attempt_ev(run: &mut Run, label: &str, ixs: &[Instruction], extra: &[&Keypair]) -> Seen {
    let s = attempt(run, label, ixs, extra);
    let ev = events(&s);
    if !ev.is_empty() {
        run.note(format!("events after '{label}': {}", ev.join(", ")));
    }
    s
}

fn exit_ready(run: &mut Run, o: &Outer) -> i64 {
    run.chain.account(&o.config).map(|a| config_exit_ready_at(&a.1)).unwrap_or(-1)
}

// ---------------------------------------------------------------- tug of war (explainer 8.5)

/// The policy key is copied: the customer and the attacker hold the same policy key P.
/// Since 12-03 the exit is the customer member's (a Vote member of the outer multisig), not
/// P's. Results are recorded as they come.
fn tug_of_war(run: &mut Run) {
    run.scene("T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay");
    // install with a policy authority P separate from the customer member
    let human = Keypair::new();
    let p_key = Keypair::new();
    let attester = Keypair::new();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    attempt(run, "multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault 0.3 SOL", &[
        multisig_create_ix(&payer, &create_key.pubkey(), &o.ms, &t, 2, 0, &[(human.pubkey(), PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]),
        transfer(&payer, &o.vault, 300 * MSOL),
    ], &[&create_key]);
    attempt(run, "KOVA initialize (customer signs, policy authority = P)", &[guard_init_ix_policy(&payer, &human.pubkey(), &o, &p_key.pubkey(), &attester.pubkey(), &[], &PolicyV::base())], &[&human]);
    remember_customer(&o.ms, &human);
    let mut c = Ctx { o: o.clone(), human: human.insecure_clone(), attester, next: 1 };
    let attacker = p_key.insecure_clone(); // copied policy key
    let pk = p_key.pubkey();
    let hk = human.pubkey();
    // exit proposal prepared by the customer
    let g = o.guard_signer.to_bytes();
    let good = c.propose_config(run, "exit proposal (guard out, customer 1-of-1)", &[
        ConfigAction::RemoveMember(g),
        ConfigAction::RemoveMember(hk.to_bytes()),
        ConfigAction::AddMember(Member { key: hk.to_bytes(), mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ], true);
    let x0 = attempt_ev(run, "P (attacker) request_exit (expects NotCustomer 6014)", &[exit_auth_ix("request_exit", &pk, &o)], &[&attacker]);
    let r0 = attempt_ev(run, "customer member request_exit", &[exit_auth_ix("request_exit", &hk, &o)], &[&human]);
    let requested_at = run.chain.now();
    let ready = exit_ready(run, &o);
    let x1 = attempt_ev(run, "P (attacker) cancel_exit (expects NotCustomer 6014)", &[exit_auth_ix("cancel_exit", &pk, &o)], &[&attacker]);
    // the read-only views `kova watch` uses must match the real accounts
    {
        use kova_rules::guard_state::{GuardView, ReviewView};
        let gv = run.chain.account(&o.config).map(|a| GuardView::parse(&a.1));
        let rv = run.chain.account(&o.record(good)).map(|a| ReviewView::parse(&a.1));
        let ok_g = matches!(&gv, Some(Ok(g)) if g.exit_ready_at == ready && g.policy_authority == pk.to_bytes() && g.multisig == o.ms.to_bytes() && g.policy.exit_delay_secs == p_exit());
        // the exit proposal is never reviewed (UseExitPath): no record
        run.check("watch views: GuardView reads the real config (exit_ready_at, policy authority, exit delay)", ok_g && rv.is_none(), format!("{:?} / exit record {}", gv.map(|r| r.map(|g| g.exit_ready_at)), if rv.is_none() { "none" } else { "present" }));
    }
    // re-tightening still works for P: payments freeze
    let a = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.01 SOL", &[transfer(&o.vault, &a, 10 * MSOL)], true);
    review_status(&c, run, i);
    attempt_ev(run, "P (attacker) set_policy(cap 0) (tightening, at once)", &[policy_auth_ix("set_policy", &pk, &o, Some(&PolicyV { cap: 0, ..PolicyV::base() }))], &[&attacker]);
    let e1 = attempt_ev(run, &format!("#{i} execute while cap 0"), &[execute_ix(&o, i, &pass, None)], &[]);
    // lengthening the exit delay after the request
    attempt_ev(run, "P (attacker) set_policy(exit delay x10) (waits the policy delay)", &[policy_auth_ix("set_policy", &pk, &o, Some(&PolicyV { cap: 0, exit: p_exit() * 10, ..PolicyV::base() }))], &[&attacker]);
    run.wait_note(p_delay() + 1);
    let ap = attempt_ev(run, "apply_policy (exit delay x10 now in force)", &[apply_policy_ix(&o)], &[]);
    let ready2 = exit_ready(run, &o);
    // the requested exit time stands
    let now = run.chain.now();
    run.wait_note(ready - now + 1);
    let ex = attempt_ev(run, &format!("#{good} exit at the requested time (anyone)"), &[exit_ix(&o, good)], &[]);
    let m = members(run, &o);
    let out = m.1.len() == 1 && m.1[0].0 == hk.to_string();
    let took = run.chain.now() - requested_at;
    run.note(format!("T1: exit_ready_at {ready} before and {ready2} after the x10 change / exit {} s after the request (exit delay {} s)", took, p_exit()));
    verdict(run, "T1", !x0.ok && r0.ok && !x1.ok && ready2 == ready && ex.ok && out && took <= p_exit() + 1, format!(
        "P request_exit refused {} / P cancel_exit refused {} / payment while cap 0 blocked(11) {} / x10 applied {} / exit time unchanged {} / exit {} / customer alone {out} / {took} s",
        !x0.ok, !x1.ok, blocked_log(&e1, "11"), ap.ok, ready2 == ready, ex.ok
    ));
}

// ---------------------------------------------------------------- responses during delays

/// Inner multisig customer (1-of-1 key C) and the outer structure B, installed through it.
struct Inner {
    inner: Outer,
    cc: Keypair,
    o: Outer,
    n_in: u64,
    n_out: u64,
}

fn inner_setup(run: &mut Run, fund_outer: u64) -> Inner {
    let payer = run.payer.pubkey();
    let t = treasury(run);
    let cc = Keypair::new();
    let ck_in = Keypair::new();
    let inner = Outer::new(&ck_in.pubkey());
    attempt(run, "inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL", &[
        multisig_create_ix(&payer, &ck_in.pubkey(), &inner.ms, &t, 1, 0, &[(cc.pubkey(), PERM_INITIATE | PERM_VOTE | PERM_EXECUTE)]),
        transfer(&payer, &inner.vault, 500 * MSOL),
    ], &[&ck_in]);
    let iv = inner.vault;
    let ck = Keypair::new();
    let o = Outer::new(&ck.pubkey());
    attempt(run, "outer multisig: inner vault + guard, 2-of-2", &[
        multisig_create_ix(&payer, &ck.pubkey(), &o.ms, &t, 2, 0, &[(iv, PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]),
        transfer(&payer, &o.vault, fund_outer),
    ], &[&ck]);
    let mut x = Inner { inner, cc, o, n_in: 1, n_out: 1 };
    let o = x.o.clone();
    let attester = Keypair::new().pubkey();
    inner_exec(run, &x.inner, &x.cc, &mut x.n_in, "install KOVA", &[guard_init_ix(&iv, &iv, &o, &iv, &attester)]);
    x
}

impl Inner {
    fn propose_config(&mut self, run: &mut Run, label: &str, actions: &[ConfigAction]) -> u64 {
        let i = self.n_out;
        self.n_out += 1;
        let (o, iv) = (self.o.clone(), self.inner.vault);
        let inner = self.inner.clone();
        let cc = self.cc.insecure_clone();
        inner_exec(run, &inner, &cc, &mut self.n_in, &format!("outer #{i} {label}"), &[config_tx_create_ix(&o, i, &iv, &iv, actions), proposal_create_ix(&o, i, &iv, &iv), approve_ix(&o, &iv, i)]);
        i
    }
    /// step 1 inside the inner proposal (customer's own cancel vote + request_cancel), step 2 by anyone
    fn cancel(&mut self, run: &mut Run, i: u64) -> (Seen, Seen) {
        let (o, iv) = (self.o.clone(), self.inner.vault);
        let inner = self.inner.clone();
        let cc = self.cc.insecure_clone();
        let s1 = inner_exec(run, &inner, &cc, &mut self.n_in, &format!("customer cancel vote + request_cancel on outer #{i}"), &[proposal_cancel_ix(&o, &iv, i), request_cancel_ix(&o, &iv, i)]);
        let ev = events(&s1);
        if !ev.is_empty() {
            run.note(format!("events after the inner cancel step: {}", ev.join(", ")));
        }
        let s2 = attempt_ev(run, &format!("outer #{i} a stranger calls cancel_proposal"), &[guard_cancel_ix(&o, i)], &[]);
        (s1, s2)
    }
}

fn delay_responses(run: &mut Run) {
    for rent in [false, true] {
        for inner in [false, true] {
            delayed_config(run, rent, inner);
        }
    }
    delayed_m7a(run);
}

/// M5 (member swap) or V2-20 (rent collector): during the exit-delay Hold, the customer
/// takes the proposal back with the two-step cancel.
fn delayed_config(run: &mut Run, rent: bool, inner: bool) {
    let id = format!("D-{}-{}", if rent { "V2-20" } else { "M5" }, if inner { "inner" } else { "key" });
    run.scene(&format!("{id}. during the exit-delay hold, the customer ({}) cancels the {} proposal", if inner { "inner multisig vault" } else { "single key" }, if rent { "rent-collector" } else { "member-swap" }));
    let k = Keypair::new().pubkey();
    let (o, i, s1, s2) = if inner {
        let mut x = inner_setup(run, SOL);
        let iv = x.inner.vault;
        let acts = if rent { vec![ConfigAction::SetRentCollector(Some(k.to_bytes()))] } else { vec![ConfigAction::RemoveMember(iv.to_bytes()), ConfigAction::AddMember(Member { key: k.to_bytes(), mask: PERM_INITIATE | PERM_VOTE })] };
        let i = x.propose_config(run, if rent { "SetRentCollector(attacker)" } else { "remove customer, add K" }, &acts);
        let o = x.o.clone();
        let payer = run.payer.pubkey();
        attempt_ev(run, &format!("outer #{i} guard review"), &[review_ix(&payer, &o, i)], &[]);
        let st = record_state(run, &o, i);
        let stx = status(run, &o, i);
        run.note(format!("{id}: after review {stx} / {st}"));
        attempt_ev(run, &format!("outer #{i} guard execute right away"), &[execute_ix(&o, i, &[], None)], &[]);
        let (s1, s2) = x.cancel(run, i);
        (o, i, s1, s2)
    } else {
        let mut c = install(run, afund(run, SOL));
        let o = c.o.clone();
        let h = c.human.insecure_clone();
        let acts = if rent { vec![ConfigAction::SetRentCollector(Some(k.to_bytes()))] } else { vec![ConfigAction::RemoveMember(h.pubkey().to_bytes()), ConfigAction::AddMember(Member { key: k.to_bytes(), mask: PERM_INITIATE | PERM_VOTE })] };
        let i = c.propose_config(run, if rent { "SetRentCollector(attacker)" } else { "remove customer, add K" }, &acts, true);
        let payer = run.payer.pubkey();
        attempt_ev(run, &format!("#{i} guard review"), &[review_ix(&payer, &o, i)], &[]);
        let st = record_state(run, &o, i);
        let stx = status(run, &o, i);
        run.note(format!("{id}: after review {stx} / {st}"));
        {
            use kova_rules::guard_state::ReviewView;
            let rv = run.chain.account(&o.record(i)).map(|a| ReviewView::parse(&a.1));
            let ok = matches!(&rv, Some(Ok(r)) if r.tx_index == i && r.verdict == 1 && r.reason == 1 && r.hold_until > 0 && !r.cancel_requested);
            run.check("watch views: ReviewView reads the real record (Hold, reason 1, hold_until)", ok, format!("{rv:?}"));
        }
        attempt_ev(run, &format!("#{i} guard execute right away"), &[execute_ix(&o, i, &[], None)], &[]);
        let s1 = attempt_ev(run, &format!("#{i} customer: proposal_cancel + request_cancel"), &[proposal_cancel_ix(&o, &h.pubkey(), i), request_cancel_ix(&o, &h.pubkey(), i)], &[&h]);
        let s2 = attempt_ev(run, &format!("#{i} a stranger calls cancel_proposal"), &[guard_cancel_ix(&o, i)], &[]);
        (o, i, s1, s2)
    };
    let st = status(run, &o, i);
    let rec = record_state(run, &o, i);
    run.wait_note(p_exit() + 1);
    let e = attempt_ev(run, &format!("#{i} execute after the exit delay"), &[execute_ix(&o, i, &[], None)], &[]);
    let done = if rent {
        Multisig::parse(&run.chain.account(&o.ms).unwrap().1).unwrap().rent_collector == Some(k.to_bytes())
    } else {
        members(run, &o).1.iter().any(|x| x.0 == k.to_string())
    };
    verdict(run, &id, !done && st.starts_with("Cancelled"), format!("cancel step 1 {} / step 2 {} / status {st} / {rec} / execute after the exit delay landed {} / change applied {done}", s1.ok, s2.ok, e.ok));
}

/// M7(a): within the 1 h window, the customer cancels the second (blocked) payment.
fn delayed_m7a(run: &mut Run) {
    run.scene("D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X");
    let mut c = install(run, afund(run, SOL));
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let x = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.01 SOL to X", &[transfer(&o.vault, &x, 10 * MSOL)], true);
    review_status(&c, run, i);
    attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let (i, pass) = c.propose(run, "pay 0.19 SOL to X", &[transfer(&o.vault, &x, 190 * MSOL)], true);
    review_status(&c, run, i);
    let b = attempt_ev(run, &format!("#{i} execute (expects blocked 12)"), &[execute_ix(&o, i, &pass, None)], &[]);
    let s1 = attempt_ev(run, &format!("#{i} customer: proposal_cancel + request_cancel + cancel_proposal in one transaction"), &[proposal_cancel_ix(&o, &h.pubkey(), i), request_cancel_ix(&o, &h.pubkey(), i), guard_cancel_ix(&o, i)], &[&h]);
    let st = status(run, &o, i);
    run.wait_note(3601);
    let e = attempt_ev(run, &format!("#{i} a stranger executes after the window"), &[execute_ix(&o, i, &pass, None)], &[]);
    let xb = run.balance(&x);
    verdict(run, "D-M7a", xb == 10 * MSOL && st.starts_with("Cancelled"), format!("first block(12) {} / cancel {} / status {st} / execute after the window landed {} / X holds {}", blocked_log(&b, "12"), s1.ok, e.ok, sol(xb)));
}

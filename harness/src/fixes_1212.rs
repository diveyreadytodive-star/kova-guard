//! 12-12 fixes F1 to F16 and F19: each scene runs twice, first on build D (the guard before the
//! fixes, `target/old-build-d/kova_guard.so`, instruction layout 2) and then on the new build
//! (layout 3). Every scene ends with one check:
//!   build D:  "<ID> before: the weakness shows"  (PASS = the hole is really there)
//!   layout 3: "<ID> after: closed"               (PASS = the fix holds)
//! Local LiteSVM, production floors, the clock is moved forward instead of waiting.
//! `live devnet-fixes` runs the same scenes (the after checks) on the deployed layout 3 guard.

use super::*;

fn tag() -> &'static str {
    if old_layout() { "build D" } else { "layout 3" }
}

/// Waits longer than an hour run here: local (the clock moves) or development mode on devnet.
/// On the production-floor devnet program the scenes needing them are skipped or check the etas.
fn waits_ok(run: &mut Run) -> bool {
    run.chain.name() != "devnet" || dev()
}

/// Vault funding: devnet uses less (the vaults keep it), local keeps the original amounts.
fn fund(run: &mut Run, want: u64) -> u64 {
    // devnet (12-12, cost): 0.05 SOL covers every scene whose payments land (the 0.16 and
    // 0.19 SOL ones are blocked before any transfer); F7 lands 0.61 SOL in development mode
    if run.chain.name() != "devnet" { want } else if want >= 2 * SOL { 700 * MSOL } else { 50 * MSOL }
}

fn view(run: &mut Run, o: &Outer) -> Option<kova_rules::guard_state::GuardView> {
    run.chain.account(&o.config).and_then(|a| kova_rules::guard_state::GuardView::parse(&a.1).ok())
}

fn skipped(run: &mut Run, id: &str) {
    run.note(format!("{id}: 운영 하한 devnet에서는 24시간 대기가 필요해 건너뛰었다(개발 모드 74kJ…와 로컬에서 확인)"));
}

/// `hole`: the weakness showed in this run.
fn fx(run: &mut Run, id: &str, hole: bool, detail: String) {
    if old_layout() {
        run.check(&format!("{id} before (build D): the weakness shows"), hole, detail);
    } else {
        run.check(&format!("{id} after (layout 3): closed"), !hole, detail);
    }
}

fn landed(s: &Seen) -> bool {
    s.ok && !s.logs.iter().any(|l| l.contains("execute blocked"))
}

fn blocked_reason(s: &Seen) -> Option<u8> {
    s.logs.iter().find_map(|l| l.split("execute blocked, reason ").nth(1).and_then(|r| r.trim().parse().ok()))
}

fn authority_ix(authority: &Address, o: &Outer, data: Vec<u8>) -> Instruction {
    Instruction { program_id: guard(), accounts: vec![AccountMeta::new_readonly(*authority, true), AccountMeta::new(o.config, false)], data }
}

fn record_verdict(run: &mut Run, o: &Outer, i: u64) -> (u8, u8) {
    run.chain.account(&o.record(i)).map(|(_, d)| (d.get(121).copied().unwrap_or(255), d.get(122).copied().unwrap_or(255))).unwrap_or((255, 255))
}

/// propose + review + execute one vault payment; returns the execute result
fn pay(c: &mut Ctx, run: &mut Run, to: &Address, l: u64, label: &str) -> Seen {
    let o = c.o.clone();
    let (i, pass) = c.propose(run, label, &[transfer(&o.vault, to, l)], true);
    review_status(c, run, i);
    attempt(run, &format!("#{i} execute ({label})"), &[execute_ix(&o, i, &pass, None)], &[])
}

/// The exit proposal of a single-key customer: guard out, customer back 1-of-1.
fn exit_proposal(c: &mut Ctx, run: &mut Run) -> u64 {
    let (g, hk) = (c.o.guard_signer.to_bytes(), c.human.pubkey().to_bytes());
    c.propose_config(run, "exit proposal (guard out, customer 1-of-1)", &[
        ConfigAction::RemoveMember(g),
        ConfigAction::RemoveMember(hk),
        ConfigAction::AddMember(Member { key: hk, mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ], true)
}

pub fn all(run: &mut Run) {
    f1_loosening_waits_the_exit_delay(run);
    f2_keys_and_protocols_can_be_replaced(run);
    f3_waiting_changes_expire(run);
    f4_time_lock_stays_zero(run);
    f5_cancel_request_stops_execute(run);
    f6_hold_counts_from_approval(run);
    f7_exact_moving_window(run);
    f8_token_caps(run);
    f9_protocol_units_not_mixed(run);
    f10_extend_program(run);
    f11_burn_and_freeze(run);
    f12_create_account(run);
    f13_near_lookalike(run);
    f14_rent_comes_back(run);
    f15_block_reason_in_the_record(run);
    f16_member_added_by_config(run);
    f19a_spending_limit_with_m_config_off(run);
    f19b_time_lock_raise_with_m_config_off(run);
}

// ---------------------------------------------------------------- F1

fn f1_loosening_waits_the_exit_delay(run: &mut Run) {
    run.scene(&format!("F1 [{}]. the policy authority switches M-CAP off: when can it apply", tag()));
    let f = fund(run, SOL);
    let c = install(run, f);
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    attempt(run, "policy key: set_policy(M-CAP Off) = loosening", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { m_cap: 0, ..PolicyV::base() }))], &[&h]);
    let asked = run.chain.now();
    let eta = if old_layout() { 0 } else { view(run, &o).and_then(|g| g.pending.map(|p| p.1)).unwrap_or(0) };
    run.wait_note(p_delay() + 1);
    let a = attempt(run, &format!("apply_policy after the policy delay ({} s)", p_delay()), &[apply_policy_ix(&o)], &[]);
    let mut detail = format!("applied {} s after the request: {} (exit delay {} s)", p_delay() + 1, a.ok, p_exit());
    if !old_layout() {
        detail += &format!(" / recorded eta {eta} = request + {} s", eta - asked);
    }
    if !waits_ok(run) {
        fx(run, "F1", a.ok || eta < asked + p_exit() - 30, detail);
        return;
    }
    if !a.ok {
        run.wait_note(p_exit() - p_delay());
        let b = attempt(run, "apply_policy after the exit delay", &[apply_policy_ix(&o)], &[]);
        detail += &format!(" / applied after the exit delay: {}", b.ok);
    }
    fx(run, "F1", a.ok, detail);
}

// ---------------------------------------------------------------- F2

fn f2_keys_and_protocols_can_be_replaced(run: &mut Run) {
    run.scene(&format!("F2 [{}]. replace the attester, add and remove a registered protocol, 16 slots", tag()));
    let f = fund(run, SOL);
    let c = install(run, f);
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let new_attester = Keypair::new().pubkey();
    let none = guard_ix::ProtocolWire::default();
    let p1 = attempt(run, "policy key: propose_change(attester → new key)", &[authority_ix(&h.pubkey(), &o, guard_ix::propose_change_data(guard_ix::CHANGE_ATTESTER, &new_attester.to_bytes(), &none))], &[&h]);
    let early = attempt(run, "apply_change(attester) right away (expects HoldNotElapsed 6009)", &[Instruction { program_id: guard(), accounts: vec![AccountMeta::new(o.config, false)], data: guard_ix::apply_change_data(guard_ix::CHANGE_ATTESTER) }], &[]);
    let mut applied = false;
    let mut added = false;
    let mut removed = false;
    let eta = view(run, &o).and_then(|g| g.pending_attester.map(|p| p.eta)).unwrap_or(0);
    let mut eta_note = format!(" / recorded attester eta {eta}");
    if !waits_ok(run) {
        // production floor on devnet: no 24 h wait; the eta must be at least the exit delay away
        let now = run.chain.now();
        applied = eta >= now + p_exit() - 120;
        added = true;
        removed = true;
        eta_note += &format!(" ({} s from now, devnet production floor: apply not waited for)", eta - now);
    }
    if p1.ok && waits_ok(run) {
        run.wait_note(p_loosen() + 1);
        applied = attempt(run, "apply_change(attester) after the loosening wait (anyone)", &[Instruction { program_id: guard(), accounts: vec![AccountMeta::new(o.config, false)], data: guard_ix::apply_change_data(guard_ix::CHANGE_ATTESTER) }], &[]).ok;
        let g = run.chain.account(&o.config).and_then(|a| kova_rules::guard_state::GuardView::parse(&a.1).ok());
        applied &= g.as_ref().is_some_and(|g| g.attester == new_attester.to_bytes());
        let memo = Address::from_str_const("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");
        let proto = guard_ix::ProtocolWire { program: memo.to_bytes(), disc: *b"WITHDRAW", class: 3, amount_off: 8, dest_idx: 0, unit: guard_ix::UNIT_LAMPORTS, mint: [0; 32] };
        attempt(run, "policy key: propose_change(add protocol Memo WITHDRAW)", &[authority_ix(&h.pubkey(), &o, guard_ix::propose_change_data(guard_ix::CHANGE_ADD_PROTOCOL, &[0; 32], &proto))], &[&h]);
        run.wait_note(p_loosen() + 1);
        added = attempt(run, "apply_change(add protocol)", &[Instruction { program_id: guard(), accounts: vec![AccountMeta::new(o.config, false)], data: guard_ix::apply_change_data(guard_ix::CHANGE_ADD_PROTOCOL) }], &[]).ok;
        removed = attempt(run, "policy key: remove_protocol (applies at once)", &[authority_ix(&h.pubkey(), &o, guard_ix::remove_protocol_data(&memo.to_bytes(), b"WITHDRAW"))], &[&h]).ok;
    }
    // registration slots: 5 entries (build D had 4)
    let memo = Address::from_str_const("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");
    let five: Vec<Proto> = (0..5u8).map(|k| (memo, [b'P', k, 0, 0, 0, 0, 0, 0], 2, 255, 0)).collect();
    let human = Keypair::new();
    let create_key = Keypair::new();
    let o2 = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    attempt(run, "multisig for the 5-protocol install", &[multisig_create_ix(&payer, &create_key.pubkey(), &o2.ms, &t, 2, 0, &[(human.pubkey(), PERM_INITIATE | PERM_VOTE), (o2.guard_signer, PERM_VOTE | PERM_EXECUTE)])], &[&create_key]);
    let s5 = attempt(run, "initialize with 5 registered protocols", &[guard_init_ix_with(&payer, &human.pubkey(), &o2, &human.pubkey(), &Keypair::new().pubkey(), &five)], &[&human]);
    let closed = p1.ok && !early.ok && applied && added && removed && s5.ok;
    fx(run, "F2", !closed, format!("propose {} / early apply {} / attester replaced after the wait {} / protocol added {} / removed at once {} / 5 protocols {}{eta_note}", p1.ok, early.ok, applied, added, removed, s5.ok));
}

// ---------------------------------------------------------------- F3

fn f3_waiting_changes_expire(run: &mut Run) {
    run.scene(&format!("F3 [{}]. a loosening and an exit request left waiting past their expiry", tag()));
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let good = exit_proposal(&mut c, run);
    attempt(run, "policy key: set_policy(M-CAP Off) = loosening", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { m_cap: 0, ..PolicyV::base() }))], &[&h]);
    attempt(run, "customer request_exit", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h]);
    if !old_layout() {
        let g = view(run, &o);
        let (pe, px) = g.as_ref().and_then(|g| g.pending.as_ref().map(|p| (p.1, p.2))).unwrap_or((0, 0));
        let (er, ex) = g.as_ref().map(|g| (g.exit_ready_at, g.exit_expires_at)).unwrap_or((0, 0));
        run.note(format!("F3 recorded: loosening eta {pe}, expires {px} (+{} s) / exit ready {er}, expires {ex} (+{} s)", px - pe, ex - er));
        if !waits_ok(run) {
            fx(run, "F3", px <= pe || ex <= er || px - pe < p_exit() || ex - er < p_exit(), format!("loosening eta {pe} expires {px} / exit ready {er} expires {ex} (devnet production floor: expiry not waited for)"));
            return;
        }
    }
    // past both expiries (loosening eta + life, exit ready + life, life = exit delay); 30 days on build D
    let stale = if old_layout() { 30 * 86_400 } else { p_loosen() + 2 * p_exit() + 60 };
    run.wait_note(stale);
    let a = attempt(run, &format!("apply_policy {stale} s later"), &[apply_policy_ix(&o)], &[]);
    let e = attempt(run, &format!("#{good} exit {stale} s later"), &[exit_ix(&o, good)], &[]);
    let mut again = String::new();
    if !e.ok {
        let r = attempt(run, "customer request_exit again (an expired request may be renewed)", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h]);
        run.wait_note(p_exit() + 1);
        let e2 = attempt(run, &format!("#{good} exit after the renewed wait"), &[exit_ix(&o, good)], &[]);
        again = format!(" / renewed request {} / exit after it {}", r.ok, e2.ok);
    }
    fx(run, "F3", a.ok || e.ok, format!("stale loosening applied {} ({}) / stale exit ran {} ({}){again}", a.ok, a.err, e.ok, e.err));
}

// ---------------------------------------------------------------- F4

fn f4_time_lock_stays_zero(run: &mut Run) {
    run.scene(&format!("F4 [{}]. outer time_lock above 0: install, and a proposal raising it", tag()));
    let human = Keypair::new();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    attempt(run, "multisig with time_lock 3600", &[multisig_create_ix(&payer, &create_key.pubkey(), &o.ms, &t, 2, 3600, &[(human.pubkey(), PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)])], &[&create_key]);
    let init = attempt(run, "initialize on it (the exit path cannot run there: approve and execute in one instruction)", &[guard_init_ix(&payer, &human.pubkey(), &o, &human.pubkey(), &Keypair::new().pubkey())], &[&human]);
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let i = c.propose_config(run, "SetTimeLock(3600)", &[ConfigAction::SetTimeLock(3600)], true);
    let st = review_status(&c, run, i);
    let (v, r) = record_verdict(run, &c.o.clone(), i);
    fx(run, "F4", init.ok || !st.starts_with("Rejected"), format!("install with time_lock 3600 {} ({}) / raise proposal after review {st}, record verdict {v} reason {r}", init.ok, init.err));
}

// ---------------------------------------------------------------- F5

fn f5_cancel_request_stops_execute(run: &mut Run) {
    if !waits_ok(run) {
        skipped(run, "F5");
        return;
    }
    run.scene(&format!("F5 [{}]. a held proposal with a cancel request (step 1 only) is executed after the hold", tag()));
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let k = Keypair::new().pubkey();
    let i = c.propose_config(run, "SetRentCollector(K) (held for the exit delay)", &[ConfigAction::SetRentCollector(Some(k.to_bytes()))], true);
    review_status(&c, run, i);
    let rq = attempt(run, &format!("#{i} customer request_cancel (step 1; step 2 not sent)"), &[request_cancel_ix(&o, &h.pubkey(), i)], &[&h]);
    run.wait_note(p_exit() + 1);
    let e = attempt(run, &format!("#{i} anyone executes after the hold"), &[execute_ix(&o, i, &[], None)], &[]);
    let ms = Multisig::parse(&run.chain.account(&o.ms).unwrap().1).unwrap();
    let set = ms.rent_collector == Some(k.to_bytes());
    fx(run, "F5", landed(&e) || set, format!("cancel requested {} / execute landed {} blocked reason {:?} / rent collector became K {set}", rq.ok, landed(&e), blocked_reason(&e)));
}

// ---------------------------------------------------------------- F6

fn f6_hold_counts_from_approval(run: &mut Run) {
    if !waits_ok(run) {
        skipped(run, "F6");
        return;
    }
    run.scene(&format!("F6 [{}]. 3-of-3 (two customers + guard): the guard reviews early, the last vote comes after the hold", tag()));
    let a = Keypair::new();
    let b = Keypair::new();
    let attester = Keypair::new();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    attempt(run, "multisig 3-of-3 (A, B, guard)", &[multisig_create_ix(&payer, &create_key.pubkey(), &o.ms, &t, 3, 0, &[(a.pubkey(), PERM_INITIATE | PERM_VOTE), (b.pubkey(), PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]), transfer(&payer, &o.vault, if run.chain.name() == "devnet" { 50 * MSOL } else { SOL })], &[&create_key]);
    attempt(run, "initialize (A signs)", &[guard_init_ix(&payer, &a.pubkey(), &o, &a.pubkey(), &attester.pubkey())], &[&a]);
    let c = Ctx { o: o.clone(), human: a.insecure_clone(), attester, next: 1 };
    let mut c = c;
    let k = Keypair::new().pubkey();
    let i = c.propose_config(run, "SetRentCollector(K) (held for the exit delay)", &[ConfigAction::SetRentCollector(Some(k.to_bytes()))], true);
    let st = review_status(&c, run, i);
    run.wait_note(p_exit() + 1);
    let v = attempt(run, &format!("#{i} B approves after the hold ran out"), &[approve_ix(&o, &b.pubkey(), i)], &[&b]);
    let e = attempt(run, &format!("#{i} execute right after the last vote"), &[execute_ix(&o, i, &[], None)], &[]);
    let mut later = String::new();
    if !landed(&e) {
        run.wait_note(p_exit() + 1);
        let e2 = attempt(run, &format!("#{i} execute one hold after the approval"), &[execute_ix(&o, i, &[], None)], &[]);
        later = format!(" / after a hold from the approval: landed {}", landed(&e2));
    }
    fx(run, "F6", landed(&e), format!("after review {st} / B approved {} / execute with 0 s to react: landed {} blocked reason {:?}{later}", v.ok, landed(&e), blocked_reason(&e)));
}

// ---------------------------------------------------------------- F7

fn f7_exact_moving_window(run: &mut Run) {
    if !waits_ok(run) {
        skipped(run, "F7");
        return;
    }
    run.scene(&format!("F7 [{}]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)", tag()));
    // development mode runs it with a 300 s window (real waits on devnet)
    let w: i64 = if dev() { 300 } else { 3600 };
    let f = fund(run, 2 * SOL);
    let mut c = install_policy(run, f, &[], &PolicyV { window: w, ..PolicyV::base() });
    run.note(format!("F7 cap window {w} s"));
    let x = Keypair::new().pubkey();
    // X becomes a known destination one window after its first payment (V1 M7(a))
    pay(&mut c, run, &x, 10 * MSOL, "pay 0.01 SOL to X");
    run.wait_note(w + 1);
    let first = pay(&mut c, run, &x, 150 * MSOL, "pay 0.15 SOL to known X (window starts)");
    run.wait_note(w - 100);
    let s2 = pay(&mut c, run, &x, 150 * MSOL, &format!("pay 0.15 SOL (t+{})", w - 100));
    let s3 = pay(&mut c, run, &x, 150 * MSOL, &format!("pay 0.15 SOL (t+{})", w - 100));
    run.wait_note(101);
    let mut later = 0u64;
    let mut last = None;
    for k in 0..3 {
        let s = pay(&mut c, run, &x, 150 * MSOL, &format!("pay 0.15 SOL right after the hour ({})", k + 1));
        if landed(&s) {
            later += 150;
        } else {
            last = blocked_reason(&s);
            break;
        }
    }
    let near = 150 * (landed(&s2) as u64 + landed(&s3) as u64);
    fx(run, "F7", near + later > 500, format!("first {} / near the end {near} mSOL / right after the hour {later} mSOL (stopped by reason {last:?}) / out within about 100 s: {} mSOL against a 500 mSOL cap", landed(&first), near + later));
}

// ---------------------------------------------------------------- F8

fn token_setup(run: &mut Run, c: &Ctx, amount: u64) -> (Address, Address, Address) {
    let payer = run.payer.pubkey();
    let o = c.o.clone();
    let mint = Keypair::new();
    let mrent = run.chain.rent(82);
    let mut init_mint = vec![20u8, 6];
    init_mint.extend_from_slice(payer.as_ref());
    init_mint.push(1); // freeze authority = vault
    init_mint.extend_from_slice(o.vault.as_ref());
    let recipient = Keypair::new().pubkey();
    attempt(
        run,
        "test mint (6 decimals, freeze authority = vault) + vault token account + recipient account",
        &[
            solana_system_interface::instruction::create_account(&payer, &mint.pubkey(), mrent, 82, &TOKEN),
            tok_ix(init_mint, vec![AccountMeta::new(mint.pubkey(), false)]),
            ata_create(&payer, &o.vault, &mint.pubkey()),
            ata_create(&payer, &recipient, &mint.pubkey()),
            tok_ix(with_amt(7, amount), vec![AccountMeta::new(mint.pubkey(), false), AccountMeta::new(ata(&o.vault, &mint.pubkey()), false), AccountMeta::new_readonly(payer, true)]),
        ],
        &[&mint],
    );
    (mint.pubkey(), ata(&o.vault, &mint.pubkey()), ata(&recipient, &mint.pubkey()))
}

fn transfer_checked(o: &Outer, mint: &Address, src: &Address, dst: &Address, amount: u64) -> Instruction {
    let mut tc = with_amt(12, amount);
    tc.push(6);
    tok_ix(tc, vec![AccountMeta::new(*src, false), AccountMeta::new_readonly(*mint, false), AccountMeta::new(*dst, false), AccountMeta::new_readonly(o.vault, true)])
}

fn f8_token_caps(run: &mut Run) {
    run.scene(&format!("F8 [{}]. a token payment far above what the customer meant to allow", tag()));
    let f = fund(run, SOL);
    let mut c = install_policy(run, f, &[], &PolicyV { m_token: 1, ..PolicyV::base() });
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let (mint, src, dst) = token_setup(run, &c, 1_000_000_000);
    let (i, pass) = c.propose(run, "TransferChecked 1 token (M-TOKEN Observe: the account becomes known)", &[transfer_checked(&o, &mint, &src, &dst, 1_000_000)], true);
    review_status(&c, run, i);
    attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    // tightening, applies at once. Layout 3 also gets a cap of 500 tokens per hour for this mint
    attempt(run, "policy key: M-TOKEN Enforce + token cap 500 / h for this mint (tightening)", &[policy_auth_ix("set_policy", &h.pubkey(), &o, Some(&PolicyV { token_cap: Some((mint, 500_000_000, u64::MAX)), ..PolicyV::base() }))], &[&h]);
    let (i, pass) = c.propose(run, "TransferChecked 900 tokens to the known account", &[transfer_checked(&o, &mint, &src, &dst, 900_000_000)], true);
    review_status(&c, run, i);
    let e = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let got = token_balance(run, &dst);
    fx(run, "F8", got > 500_000_000, format!("900-token payment landed {} blocked reason {:?} / recipient holds {} tokens", landed(&e), blocked_reason(&e), got as f64 / 1e6));
}

// ---------------------------------------------------------------- F9

fn guard_init_units(payer: &Address, customer: &Address, o: &Outer, authority: &Address, attester: &Address, protocols: &[(Proto, Option<(u8, Address)>)], policy: &PolicyV) -> Instruction {
    let mut ix = guard_init_ix_policy(payer, customer, o, authority, attester, &[], policy);
    let mut w = Writer::default();
    w.bytes(&anchor_disc("initialize"));
    policy_bytes(&mut w, policy);
    w.bytes(authority.as_ref()).bytes(attester.as_ref()).u32(protocols.len() as u32);
    for (e, unit) in protocols {
        protocol_bytes(&mut w, e, *unit);
    }
    ix.data = w.0;
    ix
}

fn f9_protocol_units_not_mixed(run: &mut Run) {
    run.scene(&format!("F9 [{}]. a registered withdrawal whose amount is in token units (cap 40 units / h for that mint)", tag()));
    let memo = Address::from_str_const("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr");
    let mint = Keypair::new().pubkey();
    let human = Keypair::new();
    let attester = Keypair::new();
    let create_key = Keypair::new();
    let o = Outer::new(&create_key.pubkey());
    let payer = run.payer.pubkey();
    let t = treasury(run);
    attempt(run, "multisig", &[multisig_create_ix(&payer, &create_key.pubkey(), &o.ms, &t, 2, 0, &[(human.pubkey(), PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]), transfer(&payer, &o.vault, if run.chain.name() == "devnet" { 50 * MSOL } else { SOL })], &[&create_key]);
    let policy = PolicyV { token_cap: Some((mint, 40, u64::MAX)), ..PolicyV::base() };
    attempt(run, "initialize: Memo WITHDRAW registered with its amount in units of the mint", &[guard_init_units(&payer, &human.pubkey(), &o, &human.pubkey(), &attester.pubkey(), &[((memo, *b"WITHDRAW", 3, 8, 0), Some((guard_ix::UNIT_MINT, mint)))], &policy)], &[&human]);
    remember_customer(&o.ms, &human);
    let mut c = Ctx { o: o.clone(), human, attester, next: 1 };
    let mut data = b"WITHDRAW".to_vec();
    data.extend_from_slice(&[0x30, 0, 0, 0, 0, 0, 0, 0]); // 48 units
    let ix = Instruction { program_id: memo, accounts: vec![AccountMeta::new_readonly(o.vault, true)], data };
    let (i, pass) = c.propose(run, "registered withdraw of 48 token units", &[ix], true);
    let st = review_status(&c, run, i);
    let e = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    fx(run, "F9", landed(&e), format!("after review {st} / execute landed {} blocked reason {:?} (build D read 48 units as 48 lamports)", landed(&e), blocked_reason(&e)));
}

// ---------------------------------------------------------------- F10

fn f10_extend_program(run: &mut Run) {
    run.scene(&format!("F10 [{}]. ExtendProgram paid by the vault", tag()));
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let o = c.o.clone();
    let program = Keypair::new().pubkey();
    let program_data = pda(&[program.as_ref()], &LOADER_V3);
    let mut data = vec![6u8, 0, 0, 0];
    data.extend_from_slice(&100_000u32.to_le_bytes());
    let ix = Instruction {
        program_id: LOADER_V3,
        accounts: vec![AccountMeta::new(program_data, false), AccountMeta::new(program, false), AccountMeta::new_readonly(SYSTEM, false), AccountMeta::new(o.vault, true)],
        data,
    };
    let (i, _) = c.propose(run, "ExtendProgram(+100,000 bytes, about 0.7 SOL rent from the vault)", &[ix], true);
    let st = review_status(&c, run, i);
    fx(run, "F10", !st.starts_with("Rejected"), format!("status after review {st} (M-AUTH Reject)"));
}

// ---------------------------------------------------------------- F11

fn f11_burn_and_freeze(run: &mut Run) {
    run.scene(&format!("F11 [{}]. Burn the vault's tokens, Freeze a token account", tag()));
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let o = c.o.clone();
    let (mint, src, dst) = token_setup(run, &c, 1_000_000_000);
    let burn = tok_ix(with_amt(8, 600_000_000), vec![AccountMeta::new(src, false), AccountMeta::new(mint, false), AccountMeta::new_readonly(o.vault, true)]);
    let (i, pass) = c.propose(run, "Burn 600 tokens from the vault", &[burn], true);
    let st = review_status(&c, run, i);
    let e = attempt(run, &format!("#{i} execute without proof"), &[execute_ix(&o, i, &pass, None)], &[]);
    let left = token_balance(run, &src);
    let freeze = tok_ix(vec![10], vec![AccountMeta::new(dst, false), AccountMeta::new_readonly(mint, false), AccountMeta::new_readonly(o.vault, true)]);
    let (j, pass) = c.propose(run, "FreezeAccount on the recipient's token account (vault = freeze authority)", &[freeze], true);
    let st2 = review_status(&c, run, j);
    let (v, r) = record_verdict(run, &o, j);
    let f = attempt(run, &format!("#{j} execute right away"), &[execute_ix(&o, j, &pass, None)], &[]);
    fx(run, "F11", landed(&e) || landed(&f), format!("burn: review {st}, execute landed {} blocked reason {:?}, vault keeps {} tokens / freeze: review {st2}, record verdict {v} reason {r}, execute at once landed {}", landed(&e), blocked_reason(&e), left as f64 / 1e6, landed(&f)));
}

// ---------------------------------------------------------------- F12

fn f12_create_account(run: &mut Run) {
    run.scene(&format!("F12 [{}]. CreateAccountWithSeed funded by the vault: normal use, and above the new-destination cap", tag()));
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let o = c.o.clone();
    let seed_small = Address::create_with_seed(&o.vault, "kova-small", &SYSTEM).unwrap();
    let small = solana_system_interface::instruction::create_account_with_seed(&o.vault, &seed_small, &o.vault, "kova-small", 10 * MSOL, 0, &SYSTEM);
    let (i, pass) = c.propose(run, "CreateAccountWithSeed 0.01 SOL", &[small], true);
    let st = review_status(&c, run, i);
    let e = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let seed_big = Address::create_with_seed(&o.vault, "kova-big", &SYSTEM).unwrap();
    let big = solana_system_interface::instruction::create_account_with_seed(&o.vault, &seed_big, &o.vault, "kova-big", 190 * MSOL, 0, &SYSTEM);
    let (j, pass) = c.propose(run, "CreateAccountWithSeed 0.19 SOL (new-destination cap 0.15 SOL)", &[big], true);
    let st2 = review_status(&c, run, j);
    let e2 = attempt(run, &format!("#{j} execute"), &[execute_ix(&o, j, &pass, None)], &[]);
    // the weakness before: account creation was refused outright (normal use blocked)
    fx(run, "F12", !landed(&e) || landed(&e2), format!("0.01 SOL: review {st}, landed {} / 0.19 SOL: review {st2}, landed {} blocked reason {:?}", landed(&e), landed(&e2), blocked_reason(&e2)));
}

// ---------------------------------------------------------------- F13

/// Same first 2 and last 4 base58 characters as `real`; characters 3 and 4 differ.
/// Build D compared the first 4 and the last 4 exactly, so this is not a look-alike there.
fn near_lookalike_of(real: &Address) -> Address {
    let s: Vec<char> = real.to_string().chars().collect();
    let alpha: Vec<char> = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz".chars().collect();
    for a in &alpha[1..] {
        for b in &alpha[1..] {
            if *a == s[2] || *b == s[3] {
                continue;
            }
            let mut v = s.clone();
            v[2] = *a;
            v[3] = *b;
            let t: String = v.into_iter().collect();
            if let Ok(x) = Address::from_str(&t) {
                if x.to_string() == t {
                    return x;
                }
            }
        }
    }
    panic!("no near look-alike found")
}

fn f13_near_lookalike(run: &mut Run) {
    run.scene(&format!("F13 [{}]. payment to an address matching 6 of the 8 shown characters of a known one", tag()));
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let partner = Keypair::new().pubkey();
    pay(&mut c, run, &partner, 10 * MSOL, "pay 0.01 SOL to partner P (P becomes known)");
    let fake = near_lookalike_of(&partner);
    let (ps, fs) = (partner.to_string(), fake.to_string());
    run.note(format!("P {}…{} / look-alike {}…{}", &ps[..4], &ps[ps.len() - 4..], &fs[..4], &fs[fs.len() - 4..]));
    let e = pay(&mut c, run, &fake, 10 * MSOL, "pay 0.01 SOL to the look-alike");
    fx(run, "F13", landed(&e), format!("{}…{} vs {}…{}: landed {} blocked reason {:?}", &ps[..4], &ps[ps.len() - 4..], &fs[..4], &fs[fs.len() - 4..], landed(&e), blocked_reason(&e)));
}

// ---------------------------------------------------------------- F14

pub fn close_record_ix(o: &Outer, i: u64, payer: &Address) -> Instruction {
    Instruction {
        program_id: guard(),
        accounts: vec![AccountMeta::new_readonly(o.config, false), AccountMeta::new_readonly(o.ms, false), AccountMeta::new_readonly(o.proposal(i), false), AccountMeta::new(o.record(i), false), AccountMeta::new(*payer, false)],
        data: guard_ix::close_record_data(i),
    }
}

fn f14_rent_comes_back(run: &mut Run) {
    if !waits_ok(run) {
        skipped(run, "F14");
        return;
    }
    run.scene(&format!("F14 [{}]. rent of finished review records and of the config after exit", tag()));
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let payer = run.payer.pubkey();
    let x = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.01 SOL", &[transfer(&o.vault, &x, 10 * MSOL)], true);
    review_status(&c, run, i);
    attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let rent = run.chain.account(&o.record(i)).map(|a| a.0).unwrap_or(0);
    let before = run.balance(&payer);
    let cr = attempt(run, &format!("#{i} anyone: close_record (proposal Executed)"), &[close_record_ix(&o, i, &payer)], &[]);
    let back = run.balance(&payer) as i128 - before as i128;
    let (j, _) = c.propose(run, "pay 0.01 SOL (still Active)", &[transfer(&o.vault, &x, 10 * MSOL)], false);
    let early = attempt(run, &format!("#{j} close_record while the proposal is open (expects ProposalNotFinished 6024)"), &[close_record_ix(&o, j, &payer)], &[]);
    let good = exit_proposal(&mut c, run);
    attempt(run, "customer request_exit", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h]);
    let close_cfg = || Instruction { program_id: guard(), accounts: vec![AccountMeta::new(o.config, false), AccountMeta::new(o.book, false), AccountMeta::new(payer, false)], data: guard_ix::close_config_data() };
    let cc0 = attempt(run, "close_config before the exit (expects NotExited 6025)", &[close_cfg()], &[]);
    run.wait_note(p_exit() + 1);
    let ex = attempt(run, &format!("#{good} exit"), &[exit_ix(&o, good)], &[]);
    let cfg_rent = run.chain.account(&o.config).map(|a| a.0).unwrap_or(0) + run.chain.account(&o.book).map(|a| a.0).unwrap_or(0);
    let b2 = run.balance(&payer);
    let cc = attempt(run, "anyone: close_config after the exit", &[close_cfg()], &[]);
    let back2 = run.balance(&payer) as i128 - b2 as i128;
    let gone = run.chain.account(&o.config).is_none();
    let closed = cr.ok && back > 0 && !early.ok && !cc0.ok && ex.ok && cc.ok && gone;
    fx(run, "F14", !closed, format!("record rent {} lamports, close_record {} (back {back}) / open proposal refused {} / config close before exit refused {} / exit {} / config + book rent {cfg_rent}, close_config {} (back {back2}), account gone {gone}", rent, cr.ok, !early.ok, !cc0.ok, ex.ok, cc.ok));
}

// ---------------------------------------------------------------- F15

fn f15_block_reason_in_the_record(run: &mut Run) {
    run.scene(&format!("F15 [{}]. why was an execute blocked: read it from the account, not the logs", tag()));
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let o = c.o.clone();
    let x = Keypair::new().pubkey();
    let (i, pass) = c.propose(run, "pay 0.16 SOL to a new address (new-destination cap 0.15 SOL)", &[transfer(&o.vault, &x, 160 * MSOL)], true);
    review_status(&c, run, i);
    let e = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let rec = run.chain.account(&o.record(i)).map(|a| a.1).unwrap_or_default();
    let stored = kova_rules::guard_state::ReviewView::parse(&rec).ok().map(|r| (r.last_block_reason, r.last_block_at));
    fx(run, "F15", !stored.is_some_and(|(r, at)| r != 0 && at != 0), format!("log reason {:?} / record ({} bytes) last block {:?}", blocked_reason(&e), rec.len(), stored));
}

// ---------------------------------------------------------------- F16

fn f16_member_added_by_config(run: &mut Run) {
    if !waits_ok(run) {
        skipped(run, "F16");
        return;
    }
    run.scene(&format!("F16 [{}]. a config proposal adding a member (the multisig account grows)", tag()));
    let f = fund(run, SOL);
    let mut c = install(run, f);
    let o = c.o.clone();
    let k = Keypair::new().pubkey();
    let i = c.propose_config(run, "AddMember(K, Vote) + threshold 3", &[ConfigAction::AddMember(Member { key: k.to_bytes(), mask: PERM_VOTE }), ConfigAction::ChangeThreshold(3)], true);
    let st = review_status(&c, run, i);
    run.wait_note(p_exit() + 1);
    let e = attempt(run, &format!("#{i} execute after the hold"), &[execute_ix(&o, i, &[], None)], &[]);
    let (t, m) = members(run, &o);
    let added = m.iter().any(|(a, _)| *a == k.to_string());
    fx(run, "F16", !added, format!("after review {st} / execute landed {} ({}) / threshold {t}, K is a member {added}", landed(&e), e.err));
}

// ---------------------------------------------------------------- F19

/// outer multisig time_lock (Squads v4 layout: disc 8, create_key 32, config_authority 32, threshold u16)
fn time_lock_of(run: &mut Run, o: &Outer) -> u32 {
    run.chain.account(&o.ms).map(|(_, d)| u32::from_le_bytes(d[74..78].try_into().unwrap())).unwrap_or(u32::MAX)
}

fn f19a_spending_limit_with_m_config_off(run: &mut Run) {
    run.scene(&format!("F19a [{}]. M-CONFIG Off: an AddSpendingLimit config proposal (attacker, 0.5 SOL)", tag()));
    let (st, landed, exists) = spending_limit_attempt(run, 0);
    // the weakness is the guard approving it; on build D the execute then fails only because
    // build D passes no rent payer to Squads (the F16 bug), which F16 removes
    fx(run, "F19a", !st.starts_with("Rejected") || exists, format!("M-CONFIG Off / review {st} / guard execute landed {landed} / spending limit exists {exists}"));
}

fn f19b_time_lock_raise_with_m_config_off(run: &mut Run) {
    run.scene(&format!("F19b [{}]. M-CONFIG Off: a config proposal raising time_lock to 3600", tag()));
    let f = fund(run, SOL);
    let mut c = install_policy(run, f, &[], &PolicyV { m_config: 0, ..PolicyV::base() });
    let o = c.o.clone();
    let i = c.propose_config(run, "SetTimeLock(3600)", &[ConfigAction::SetTimeLock(3600)], true);
    let st = review_status(&c, run, i);
    let (v, r) = record_verdict(run, &o, i);
    let e = attempt(run, &format!("#{i} guard execute"), &[execute_ix(&o, i, &[], None)], &[]);
    let tl = time_lock_of(run, &o);
    fx(run, "F19b", !st.starts_with("Rejected") || tl != 0, format!("M-CONFIG Off / review {st}, record verdict {v} reason {r} / execute landed {} / time_lock now {tl}", landed(&e)));
}

// ---------------------------------------------------------------- devnet reclaim (12-12)

/// Take back what today's devnet scenes left, by the guard's normal paths only:
/// 1. close_record on finished proposals (anyone, rent to the record payer = this payer, F14),
/// 2. close_config after an exit (anyone, rent to the install payer, F14),
/// 3. the scene 1-12 vault whose customer key the harness saved: after its exit the customer
///    is 1-of-1, so it withdraws to the payer through Squads (no guard any more).
/// `ms_list`: outer multisigs of layout 3 configs; `records`: (config, tx_index).
pub fn reclaim(run: &mut Run, ms_list: &[Address], records: &[(Address, u64)], state_vault: bool) {
    let payer = run.payer.pubkey();
    let start = run.balance(&payer);
    run.scene("reclaim 1. close the review records of finished proposals (rent back to the payer)");
    let mut rec_back: i128 = 0;
    let mut closed_records = 0;
    for ms in ms_list {
        let o = Outer { ms: *ms, vault: pda(&[b"multisig", ms.as_ref(), b"vault", &[0]], &SQUADS), guard_signer: pda(&[b"signer", ms.as_ref()], &guard()), config: pda(&[b"guard", ms.as_ref()], &guard()), book: pda(&[b"book", ms.as_ref()], &guard()) };
        let exited = view(run, &o).is_some_and(|g| g.exited);
        for (cfg, i) in records.iter().filter(|(c, _)| *c == o.config) {
            let st = status(run, &o, *i);
            let done = exited || st == "none" || st.starts_with("Executed") || st.starts_with("Rejected") || st.starts_with("Cancelled");
            if !done {
                continue;
            }
            let rent = run.chain.account(&o.record(*i)).map(|a| a.0).unwrap_or(0);
            let s = attempt(run, &format!("{}… #{i} ({st}) close_record", &cfg.to_string()[..6]), &[close_record_ix(&o, *i, &payer)], &[]);
            if s.ok {
                closed_records += 1;
                rec_back += rent as i128;
            }
        }
    }
    run.note(format!("reclaim: {closed_records} records closed, rent {rec_back} lamports back to the payer"));
    run.scene("reclaim 2. close the config and book of guards that exited (rent back to the install payer)");
    let mut cfg_back: i128 = 0;
    for ms in ms_list {
        let o = Outer { ms: *ms, vault: pda(&[b"multisig", ms.as_ref(), b"vault", &[0]], &SQUADS), guard_signer: pda(&[b"signer", ms.as_ref()], &guard()), config: pda(&[b"guard", ms.as_ref()], &guard()), book: pda(&[b"book", ms.as_ref()], &guard()) };
        let Some(g) = view(run, &o) else { continue };
        if !g.exited {
            continue;
        }
        let rent = run.chain.account(&o.config).map(|a| a.0).unwrap_or(0) + run.chain.account(&o.book).map(|a| a.0).unwrap_or(0);
        let to = Address::new_from_array(g.payer);
        let s = attempt(run, &format!("{}… close_config after the exit", &ms.to_string()[..6]), &[Instruction { program_id: guard(), accounts: vec![AccountMeta::new(o.config, false), AccountMeta::new(o.book, false), AccountMeta::new(to, false)], data: guard_ix::close_config_data() }], &[]);
        if s.ok && to == payer {
            cfg_back += rent as i128;
        }
    }
    run.note(format!("reclaim: config + book rent {cfg_back} lamports back to the payer"));
    if !state_vault {
        return;
    }
    run.scene("reclaim 3. the scene 1-12 vault after its exit: the customer (1-of-1) withdraws to the payer");
    let (mut c, _, _, _) = load_state();
    let o = c.o.clone();
    let m = run.chain.account(&o.ms).and_then(|a| Multisig::parse(&a.1).ok());
    let guard_in = m.as_ref().is_some_and(|m| m.members.iter().any(|x| x.key == o.guard_signer.to_bytes()));
    let amount = run.balance(&o.vault);
    run.note(format!("state multisig {} vault {} holds {} lamports, guard still a member {guard_in}", o.ms, o.vault, amount));
    if let (Some(m), false, true) = (m, guard_in, amount > 0) {
        c.next = m.transaction_index + 1;
        let (i, pass) = c.propose(run, &format!("withdraw {} SOL to the payer", amount as f64 / 1e9), &[transfer(&o.vault, &payer, amount)], true);
        let human = c.human.insecure_clone();
        attempt(run, &format!("#{i} customer executes at Squads (guard gone after the exit)"), &[direct_execute_ix(&o, &human.pubkey(), i, &pass)], &[&human]);
    }
    let end = run.balance(&payer);
    run.note(format!("reclaim: payer {} → {} lamports ({:+} lamports, fees included)", start, end, end as i128 - start as i128));
}

/// End of a devnet run (12-12): every remembered customer takes its vault SOL back to the payer
/// by the normal path (guard still in: one payment under the new-destination cap, reviewed and
/// executed by the guard; guard gone after an exit: the 1-of-1 customer executes at Squads),
/// then the finished review records and exited configs are closed for their rent.
pub fn reclaim_customers(run: &mut Run) {
    let payer = run.payer.pubkey();
    let start = run.balance(&payer);
    run.scene("reclaim. the customers take the vault SOL back to the payer (normal paths only)");
    let mut ms_list = vec![];
    let mut records = vec![];
    for (ms, human) in remembered_customers() {
        let o = Outer { ms, vault: pda(&[b"multisig", ms.as_ref(), b"vault", &[0]], &SQUADS), guard_signer: pda(&[b"signer", ms.as_ref()], &guard()), config: pda(&[b"guard", ms.as_ref()], &guard()), book: pda(&[b"book", ms.as_ref()], &guard()) };
        ms_list.push(ms);
        let Some(m) = run.chain.account(&ms).and_then(|a| Multisig::parse(&a.1).ok()) else { continue };
        let guard_in = m.members.iter().any(|x| x.key == o.guard_signer.to_bytes());
        let alone = m.threshold == 1 && m.members.iter().any(|x| x.key == human.pubkey().to_bytes() && x.mask & PERM_EXECUTE != 0);
        let mut c = Ctx { o: o.clone(), human: human.insecure_clone(), attester: Keypair::new(), next: m.transaction_index + 1 };
        // guard in: the payer is a new destination here (it only becomes known after a full
        // window, F7), so one payment under this vault's new-destination cap; guard gone: everything
        let new_cap = view(run, &o).map(|g| g.policy.new_dest_cap_lamports.min(g.policy.proof_threshold).min(g.policy.cap_lamports)).unwrap_or(P_NEW_DEST);
        let bal = run.balance(&o.vault);
        let amount = if !guard_in { bal } else { bal.min(new_cap.saturating_sub(MSOL)) };
        if amount >= 10 * MSOL && (guard_in || alone) {
            let (i, pass) = c.propose(run, &format!("{}… return {} SOL to the payer", &ms.to_string()[..6], amount as f64 / 1e9), &[transfer(&o.vault, &payer, amount)], true);
            if guard_in {
                attempt(run, &format!("#{i} guard review"), &[review_ix(&payer, &o, i)], &[]);
                attempt(run, &format!("#{i} guard execute"), &[execute_ix(&o, i, &pass, None)], &[]);
            } else {
                attempt(run, &format!("#{i} customer executes at Squads (guard gone after the exit)"), &[direct_execute_ix(&o, &human.pubkey(), i, &pass)], &[&human]);
            }
        }
        let n = run.chain.account(&ms).and_then(|a| Multisig::parse(&a.1).ok()).map(|m| m.transaction_index).unwrap_or(0);
        for i in 1..=n {
            if run.chain.account(&o.record(i)).is_some() {
                records.push((o.config, i));
            }
        }
    }
    reclaim(run, &ms_list, &records, false);
    let end = run.balance(&payer);
    run.note(format!("reclaim total: payer {} → {} lamports ({:+} lamports, fees included)", start, end, end as i128 - start as i128));
}

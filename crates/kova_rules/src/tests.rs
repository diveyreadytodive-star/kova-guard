//! Incident-shaped unit tests (shapes from incident_evidence/, not real keys).

use crate::borsh::Writer;
use crate::classify::*;
use crate::config::*;
use crate::decide::*;
use crate::proof::*;
use crate::scorer;
use crate::squads::*;
use crate::Key;

fn k(n: u8) -> Key {
    let mut a = [0u8; 32];
    a[0] = n;
    a[31] = 0xAA;
    a
}

const SYS: u8 = 200;
const STAKE: u8 = 201;
const LOADER: u8 = 202;
const CB: u8 = 203;
const SQUADS: u8 = 204;
const GUARD: u8 = 205;
const DRIFT: u8 = 206;
const TOKEN: u8 = 207;
const TOKEN22: u8 = 208;
const ATA: u8 = 209;
const RAYDIUM: u8 = 210;
const PUMP: u8 = 211;
const WITHDRAW_PNL: [u8; 8] = [7; 8];
const PUMP_WITHDRAW: [u8; 8] = [9, 9, 9, 9, 1, 1, 1, 1];
const UPDATE_ADMIN: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

fn known() -> Known {
    Known {
        system: k(SYS), stake: k(STAKE), loader_upgradeable: k(LOADER), compute_budget: k(CB),
        squads: k(SQUADS), guard: k(GUARD),
        token: k(TOKEN), token_2022: k(TOKEN22), ata: k(ATA),
        protocols: vec![
            ProtocolIx { program: k(DRIFT), disc: UPDATE_ADMIN, class: ProtocolClass::AdminChange },
            // Raydium WithdrawPnl shape: no amount in the data, funds go to account 3
            ProtocolIx { program: k(RAYDIUM), disc: WITHDRAW_PNL, class: ProtocolClass::Withdraw { amount_off: None, dest_idx: 3 } },
            // Pump.fun withdraw shape: u64 amount right after the discriminator, funds to account 1
            ProtocolIx { program: k(PUMP), disc: PUMP_WITHDRAW, class: ProtocolClass::Withdraw { amount_off: Some(8), dest_idx: 1 } },
        ],
    }
}

/// Build a vault message: keys[0] = vault; `ixs` = (program, accounts, data)
fn msg(extra_keys: &[Key], ixs: &[(Key, Vec<Key>, Vec<u8>)]) -> VaultMessage {
    let mut keys: Vec<Key> = vec![k(1)]; // vault
    let mut idx = |key: Key, keys: &mut Vec<Key>| -> u8 {
        if let Some(p) = keys.iter().position(|x| *x == key) { p as u8 } else { keys.push(key); (keys.len() - 1) as u8 }
    };
    for e in extra_keys { idx(*e, &mut keys); }
    let mut out = Vec::new();
    for (p, accts, data) in ixs {
        let pi = idx(*p, &mut keys);
        let ai: Vec<u8> = accts.iter().map(|a| idx(*a, &mut keys)).collect();
        out.push(CompiledIx { program_id_index: pi, account_indexes: ai, data: data.clone() });
    }
    VaultMessage { num_signers: 1, num_writable_signers: 1, num_writable_non_signers: 0, account_keys: keys, instructions: out, address_table_lookups: vec![] }
}

fn tag(t: u32) -> Vec<u8> { t.to_le_bytes().to_vec() }

#[test]
fn registered_rotation_requires_the_exact_single_order_and_a_live_receipt() {
    use crate::rotation::{check_execution, matches_order};
    let mut p = Policy::demo();
    p.auth_response = AuthResponse::RegisteredRotation;
    let ix = (k(LOADER), vec![k(11), k(1), k(12)], tag(4));
    let m = msg(&[], &[ix.clone()]);
    let matches = |m| matches_order(m, &k(LOADER), &k(11), &k(1), &k(12));
    assert!(matches(&m));
    assert!(!matches_order(&m, &k(LOADER), &k(11), &k(1), &k(13)));
    let batch = msg(&[], &[ix, (k(CB), vec![], vec![])]);
    assert!(!matches(&batch));
    assert!(!run(&batch, &p).verdict.approves());
    let mut with_lookup = m.clone();
    with_lookup.address_table_lookups.push(Lookup {account_key:k(14), writable_indexes:vec![], readonly_indexes:vec![0]});
    assert!(!matches(&with_lookup));
    let reason = run(&m, &p).verdict.reason();
    assert_eq!(reason, Reason::RotationApprovalRequired);
    for receipt in [None, Some((&k(20), 100)), Some((&k(19), 99)), Some((&k(19), 100))] {
        assert_eq!(check_execution(0, reason, &k(19), receipt, 100), Err(reason));
    }
    assert_eq!(check_execution(0, reason, &k(19), Some((&k(19),101)), 100), Ok(()));
    assert_eq!(check_execution(reason as u8, Reason::None, &k(19), None, 100), Err(reason));
    let mut delay = p.clone();
    delay.auth_response = AuthResponse::Delay;
    assert!(delay.is_tightening_to(&p) && !p.is_tightening_to(&delay));
    assert!(p.is_tightening_to(&Policy::demo()) && !Policy::demo().is_tightening_to(&p));
}
fn tag_amt(t: u32, a: u64) -> Vec<u8> { let mut v = tag(t); v.extend_from_slice(&a.to_le_bytes()); v }

fn run(m: &VaultMessage, p: &Policy) -> Decision {
    let acts = classify_message(m, &known());
    decide_vault(acts.as_deref(), p)
}

// ---------- Kiln 2025-09: deactivate + 8 hidden stake authorize ----------
#[test]
fn kiln_hidden_authorize_rejected() {
    let mut ixs = vec![(k(STAKE), vec![k(50), k(1)], tag(5))]; // Deactivate
    for i in 0..8u8 {
        ixs.push((k(STAKE), vec![k(60 + i), k(1)], tag(1))); // Authorize(Withdrawer)
    }
    let d = run(&msg(&[], &ixs), &Policy::demo());
    assert_eq!(d.verdict, Verdict::Reject(Reason::AuthChange));
}

#[test]
fn kiln_variant_authorize_checked_with_seed_also_rejected() {
    // technique-level rule: other Authorize variants are the same technique
    for t in [8u32, 10, 11, 6, 12] {
        let d = run(&msg(&[], &[(k(STAKE), vec![k(50), k(1)], tag(t))]), &Policy::demo());
        assert_eq!(d.verdict, Verdict::Reject(Reason::AuthChange), "stake tag {t}");
    }
}

#[test]
fn auth_delay_mode_holds() {
    let mut p = Policy::demo();
    p.auth_response = AuthResponse::Delay;
    let d = run(&msg(&[], &[(k(STAKE), vec![k(50), k(1)], tag(1))]), &p);
    assert_eq!(d.verdict, Verdict::Hold { delay: p.delay_secs, reason: Reason::AuthChange });
}

#[test]
fn program_close_never_delayed() {
    let mut p = Policy::demo();
    p.auth_response = AuthResponse::Delay;
    let d = run(&msg(&[], &[(k(LOADER), vec![k(70), k(1)], tag(5))]), &p);
    assert_eq!(d.verdict, Verdict::Reject(Reason::AuthChange));
}

// ---------- Drift 2026-04: UpdateAdmin ----------
#[test]
fn drift_update_admin_rejected() {
    let mut data = UPDATE_ADMIN.to_vec();
    data.extend_from_slice(&k(99));
    let d = run(&msg(&[], &[(k(DRIFT), vec![k(80), k(1)], data)]), &Policy::demo());
    assert_eq!(d.verdict, Verdict::Reject(Reason::AuthChange));
}

#[test]
fn registered_protocol_unknown_ix_unverifiable() {
    let d = run(&msg(&[], &[(k(DRIFT), vec![k(80)], vec![9; 8])]), &Policy::demo());
    assert_eq!(d.verdict, Verdict::Unverifiable(Reason::UnknownInstruction));
}

// ---------- Binance 2026-10: plain system.transfer, 965,455.1 SOL ----------
const BIG: u64 = 965_455_100_000_000;

#[test]
fn binance_big_transfer_needs_proof() {
    let p = Policy::demo();
    let d = run(&msg(&[], &[(k(SYS), vec![k(1), k(90)], tag_amt(2, BIG))]), &p);
    assert_eq!(d.verdict, Verdict::Allow); // content alone looks normal: this is the point
    let mut obs = vec![];
    let r = check_execute(&d, &p, 1000, CapState::default(), &|_| false, None, &mut obs);
    assert_eq!(r, Err(Reason::ProofMissing));
}

#[test]
fn binance_with_valid_proof_still_capped_last_line() {
    let p = Policy::demo();
    let d = run(&msg(&[], &[(k(SYS), vec![k(1), k(90)], tag_amt(2, BIG))]), &p);
    let mut obs = vec![];
    // even if the attester were fooled, the cap stops it
    let r = check_execute(&d, &p, 1000, CapState::default(), &|_| true, Some(true), &mut obs);
    assert_eq!(r, Err(Reason::CapExceeded));
}

#[test]
fn split_transfers_to_new_destination_hit_new_dest_cap() {
    let p = Policy::demo();
    let mut cap = CapState::default();
    let mut now = 1000;
    let mut blocked_at = None;
    for i in 0..10 {
        let d = run(&msg(&[], &[(k(SYS), vec![k(1), k(91)], tag_amt(2, 20_000_000_000))]), &p); // 20 SOL each
        let mut obs = vec![];
        match check_execute(&d, &p, now, cap, &|_| false, None, &mut obs) {
            Ok(c) => cap = c,
            Err(r) => { assert_eq!(r, Reason::NewDestCapExceeded); blocked_at = Some(i); break; }
        }
        now += 10;
    }
    assert_eq!(blocked_at, Some(2)); // 20 + 20 ok, third exceeds 50 SOL
}

#[test]
fn normal_small_payment_to_seen_dest_allowed() {
    let p = Policy::demo();
    let d = run(&msg(&[], &[(k(CB), vec![], vec![2, 0, 0, 0]), (k(SYS), vec![k(1), k(92)], tag_amt(2, 5_000_000_000))]), &p);
    assert_eq!(d.verdict, Verdict::Allow);
    let mut obs = vec![];
    assert!(check_execute(&d, &p, 1000, CapState::default(), &|_| true, None, &mut obs).is_ok());
}

#[test]
fn cap_window_resets() {
    let p = Policy::demo();
    let d = run(&msg(&[], &[(k(SYS), vec![k(1), k(92)], tag_amt(2, 900_000_000_000))]), &p);
    let mut obs = vec![];
    let c = check_execute(&d, &p, 1000, CapState::default(), &|_| true, Some(true), &mut obs).unwrap();
    assert!(check_execute(&d, &p, 1500, c, &|_| true, Some(true), &mut obs).is_err());
    assert!(check_execute(&d, &p, 1000 + p.cap_window_secs, c, &|_| true, Some(true), &mut obs).is_ok());
}

// ---------- owner phishing (system.assign) — candidate "new module" demo ----------
#[test]
fn owner_change_rejected_and_observe_mode_only_records() {
    let m = msg(&[], &[(k(SYS), vec![k(1)], { let mut v = tag(1); v.extend_from_slice(&k(66)); v })]);
    assert_eq!(run(&m, &Policy::demo()).verdict, Verdict::Reject(Reason::OwnerChange));
    let mut p = Policy::demo();
    p.m_owner = Mode::Observe;
    let d = run(&m, &p);
    assert_eq!(d.verdict, Verdict::Allow);
    assert_eq!(d.observed, vec![Reason::OwnerChange]);
}

// ---------- fail-closed ----------
#[test]
fn alt_unknown_program_guard_and_squads_calls_fail_closed() {
    let mut m = msg(&[], &[(k(SYS), vec![k(1), k(92)], tag_amt(2, 1))]);
    m.address_table_lookups.push(Lookup { account_key: k(77), writable_indexes: vec![0], readonly_indexes: vec![] });
    assert_eq!(run(&m, &Policy::demo()).verdict, Verdict::Unverifiable(Reason::AddressLookupTable));
    assert_eq!(run(&msg(&[], &[(k(123), vec![], vec![])]), &Policy::demo()).verdict, Verdict::Unverifiable(Reason::UnknownProgram));
    assert_eq!(run(&msg(&[], &[(k(GUARD), vec![], vec![])]), &Policy::demo()).verdict, Verdict::Unverifiable(Reason::CallsGuard));
    assert_eq!(run(&msg(&[], &[(k(SQUADS), vec![], vec![])]), &Policy::demo()).verdict, Verdict::Unverifiable(Reason::CallsSquads));
    // malformed transfer (short data)
    assert_eq!(run(&msg(&[], &[(k(SYS), vec![k(1), k(92)], tag(2))]), &Policy::demo()).verdict, Verdict::Unverifiable(Reason::Malformed));
    // unknown wins over reject
    let m2 = msg(&[], &[(k(STAKE), vec![k(50)], tag(1)), (k(123), vec![], vec![])]);
    assert_eq!(run(&m2, &Policy::demo()).verdict, Verdict::Unverifiable(Reason::UnknownProgram));
}

// ---------- structure B install checks ----------
fn ms(threshold: u16, members: Vec<Member>, controlled: bool) -> Multisig {
    Multisig {
        create_key: k(3), config_authority: if controlled { k(4) } else { [0; 32] }, threshold, time_lock: 60,
        transaction_index: 0, stale_transaction_index: 0, rent_collector: None, bump: 255, members,
    }
}
fn guard_m() -> Member { Member { key: k(GUARD), mask: PERM_VOTE | PERM_EXECUTE } }
fn inner_m() -> Member { Member { key: k(10), mask: PERM_INITIATE | PERM_VOTE } }

#[test]
fn outer_two_of_two_installs() {
    assert_eq!(check_outer(&ms(2, vec![inner_m(), guard_m()], false), &k(GUARD)), Ok(()));
    assert_eq!(ms(2, vec![inner_m(), guard_m()], false).cutoff(), 1); // one guard reject = Rejected
}

#[test]
fn outer_bad_setups_refused() {
    let g = k(GUARD);
    assert_eq!(check_outer(&ms(2, vec![inner_m(), guard_m()], true), &g), Err(InstallError::Controlled));
    // plain "add guard as a voter to 2-of-3" → 3-of-4 still passes without guard? here 2-of-4
    let humans = |n: u8| (0..n).map(|i| Member { key: k(20 + i), mask: PERM_INITIATE | PERM_VOTE }).collect::<Vec<_>>();
    let mut m = humans(3); m.push(guard_m());
    assert_eq!(check_outer(&ms(3, m.clone(), false), &g), Err(InstallError::GuardNotRequired));
    assert_eq!(ms(3, m, false).cutoff(), 2); // guard alone cannot reject
    let mut m = humans(1); m[0].mask |= PERM_EXECUTE; m.push(guard_m());
    assert_eq!(check_outer(&ms(2, m, false), &g), Err(InstallError::OtherExecutor));
    let mut gm = guard_m(); gm.mask |= PERM_INITIATE;
    assert_eq!(check_outer(&ms(2, vec![inner_m(), gm], false), &g), Err(InstallError::GuardCanInitiate));
}

#[test]
fn config_decisions() {
    let p = Policy::demo();
    let g = k(GUARD);
    let outer = ms(2, vec![inner_m(), guard_m()], false);
    let dec = |a: Vec<ConfigAction>| decide_config(&outer, &a, &g, &p).0;
    assert_eq!(dec(vec![ConfigAction::AddSpendingLimit { destinations_empty: true, amount: 1, mint: [0; 32] }]), Verdict::Reject(Reason::ConfigSpendingLimit));
    assert_eq!(dec(vec![ConfigAction::SetTimeLock(0)]), Verdict::Reject(Reason::ConfigTimeLockTooLow)); // Drift 03-25
    assert_eq!(dec(vec![ConfigAction::ChangeThreshold(1)]), Verdict::Reject(Reason::ConfigRemovesGuardRequirement));
    assert_eq!(dec(vec![ConfigAction::AddMember(Member { key: k(30), mask: PERM_VOTE | PERM_EXECUTE })]), Verdict::Reject(Reason::ConfigAddsExecutor));
    assert_eq!(dec(vec![ConfigAction::RemoveMember(g)]), Verdict::Hold { delay: p.exit_delay_secs, reason: Reason::ConfigRemovesGuardRequirement });
    // swap inner multisig for another, keep 2-of-2 → delayed by the exit delay (V1 M5, 12-03), not rejected
    assert_eq!(dec(vec![ConfigAction::RemoveMember(k(10)), ConfigAction::AddMember(Member { key: k(11), mask: PERM_INITIATE | PERM_VOTE })]), Verdict::Hold { delay: p.exit_delay_secs, reason: Reason::AuthChange });
    // same keys, other permissions → policy delay
    assert_eq!(dec(vec![ConfigAction::RemoveMember(k(10)), ConfigAction::AddMember(Member { key: k(10), mask: PERM_VOTE })]), Verdict::Hold { delay: p.delay_secs, reason: Reason::AuthChange });
    // rent collector to some key → exit delay (V2-20); back to none → allowed
    assert_eq!(dec(vec![ConfigAction::SetRentCollector(Some(k(40)))]), Verdict::Hold { delay: p.exit_delay_secs, reason: Reason::AuthChange });
    assert_eq!(dec(vec![ConfigAction::SetRentCollector(None)]), Verdict::Allow);
    assert_eq!(dec(vec![ConfigAction::SetTimeLock(3600)]), Verdict::Allow);
    // M-CONFIG off still refuses to drop the guard requirement
    let mut off = p.clone(); off.m_config = Mode::Off;
    assert_eq!(decide_config(&outer, &[ConfigAction::ChangeThreshold(1)], &g, &off).0, Verdict::Reject(Reason::ConfigRemovesGuardRequirement));
    // V1b B-H1 (12-03): Observe refuses them too (it used to approve, weaker than Off)
    let mut obs = p.clone(); obs.m_config = Mode::Observe;
    let swap_exec = vec![ConfigAction::RemoveMember(k(10)), ConfigAction::AddMember(Member { key: k(11), mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE })];
    assert_eq!(decide_config(&outer, &swap_exec, &g, &obs).0, Verdict::Reject(Reason::ConfigAddsExecutor));
    assert_eq!(decide_config(&outer, &[ConfigAction::ChangeThreshold(1)], &g, &obs).0, Verdict::Reject(Reason::ConfigRemovesGuardRequirement));
    // V1b B-M1: member swaps and rent collector changes wait the exit delay in Observe and Off too
    let swap = vec![ConfigAction::RemoveMember(k(10)), ConfigAction::AddMember(Member { key: k(11), mask: PERM_INITIATE | PERM_VOTE })];
    let held = Verdict::Hold { delay: p.exit_delay_secs, reason: Reason::AuthChange };
    for q in [&obs, &off] {
        assert_eq!(decide_config(&outer, &swap, &g, q).0, held);
        assert_eq!(decide_config(&outer, &[ConfigAction::SetRentCollector(Some(k(40)))], &g, q).0, held);
        // ordinary changes are still not enforced in these modes
        assert_eq!(decide_config(&outer, &[ConfigAction::SetTimeLock(0)], &g, q).0, Verdict::Allow);
    }
}

#[test]
fn policy_tightening_and_floors() {
    let p = Policy::demo();
    let mut q = p.clone(); q.cap_lamports /= 2;
    assert!(p.is_tightening_to(&q));
    let mut q = p.clone(); q.m_auth = Mode::Observe;
    assert!(!p.is_tightening_to(&q));
    let mut q = p.clone(); q.auth_response = AuthResponse::Delay;
    assert!(!p.is_tightening_to(&q));
    let mut q = p.clone(); q.exit_delay_secs = 10;
    assert!(!policy_within_floors(&q));
    // V1 H2: a longer exit delay is not an immediate tightening (it waits like a loosening)
    let mut q = p.clone(); q.exit_delay_secs = i64::MAX;
    assert!(!p.is_tightening_to(&q));
    let mut q = p.clone(); q.exit_delay_secs = i64::MAX; q.cap_lamports = 0;
    assert!(!p.is_tightening_to(&q));
    let mut q = p.clone(); q.delay_secs = i64::MAX; q.cap_lamports = 0;
    assert!(p.is_tightening_to(&q));
    // dev floors (short waits) accept 10 s / 120 s, production floors do not
    let mut q = p.clone(); q.delay_secs = 10; q.exit_delay_secs = 120;
    assert!(policy_within(&q, &DEV_FLOORS));
    assert!(!policy_within_floors(&q));
    q.exit_delay_secs = 119;
    assert!(!policy_within(&q, &DEV_FLOORS));
    // V1 H2 (12-03): the policy delay may not exceed the exit delay
    let mut q = p.clone(); q.delay_secs = q.exit_delay_secs;
    assert!(policy_within_floors(&q));
    q.delay_secs += 1;
    assert!(!policy_within_floors(&q));
    assert!(DEV_FLOORS.delay_secs < FLOORS.delay_secs && DEV_FLOORS.exit_delay_secs < FLOORS.exit_delay_secs);
}

// ---------- account parsing ----------
#[test]
fn parse_multisig_with_none_rent_collector() {
    let mut w = Writer::default();
    w.bytes(&DISC_MULTISIG).bytes(&k(3)).bytes(&[0; 32]).u16(2).u32(60).u64(7).u64(3).u8(0).u8(254);
    w.u32(2).bytes(&k(10)).u8(3).bytes(&k(GUARD)).u8(6);
    let m = Multisig::parse(&w.0).unwrap();
    assert_eq!(m.threshold, 2);
    assert_eq!(m.rent_collector, None);
    assert_eq!(m.members[1], guard_m());
    assert_eq!(check_outer(&m, &k(GUARD)), Ok(()));
    // wrong discriminator
    let mut bad = w.0.clone(); bad[0] ^= 1;
    assert!(Multisig::parse(&bad).is_err());
    // truncated
    assert!(Multisig::parse(&w.0[..w.0.len() - 1]).is_err());
}

#[test]
fn parse_vault_tx_and_proposal_and_config() {
    let mut w = Writer::default();
    w.bytes(&DISC_VAULT_TX).bytes(&k(2)).bytes(&k(10)).u64(5).u8(1).u8(0).u8(2).vec_u8(&[]);
    let msg_start = w.0.len();
    w.u8(1).u8(1).u8(1).vec_keys(&[k(1), k(92), k(SYS)]);
    w.u32(1).u8(2).vec_u8(&[0, 1]).vec_u8(&tag_amt(2, 42));
    w.u32(0);
    let end = w.0.len();
    w.bytes(&[0; 16]); // trailing account padding
    let t = VaultTransaction::parse(&w.0).unwrap();
    assert_eq!((t.message_offset, t.message_end), (msg_start, end));
    let acts = classify_message(&t.message, &known()).unwrap();
    assert_eq!(acts, vec![Action::Outflow { kind: OutflowKind::SystemTransfer, to: k(92), lamports: 42 }]);

    let mut w = Writer::default();
    w.bytes(&DISC_PROPOSAL).bytes(&k(2)).u64(5).u8(3).i64(1234).u8(250).vec_keys(&[k(10), k(GUARD)]).vec_keys(&[]).vec_keys(&[]);
    let pr = Proposal::parse(&w.0).unwrap();
    assert_eq!(pr.status, ProposalStatus::Approved(1234));

    let mut w = Writer::default();
    w.bytes(&DISC_CONFIG_TX).bytes(&k(2)).bytes(&k(10)).u64(6).u8(1).u32(2);
    w.u8(3).u32(0); // SetTimeLock(0)
    w.u8(4).bytes(&k(40)).u8(0).bytes(&[0; 32]).u64(10).u8(1).vec_keys(&[k(10)]).vec_keys(&[]); // AddSpendingLimit
    let c = ConfigTransaction::parse(&w.0).unwrap();
    assert_eq!(c.actions[0], ConfigAction::SetTimeLock(0));
    assert_eq!(c.actions[1], ConfigAction::AddSpendingLimit { destinations_empty: true, amount: 10, mint: [0; 32] });
}

// ---------- Ed25519 precompile pitfalls ----------
fn ed_ix(num: u8, ix_idx: u16, pk: &Key, m: &[u8]) -> Vec<u8> {
    let sig_off = 16u16;
    let pk_off = sig_off + 64;
    let msg_off = pk_off + 32;
    let mut w = Writer::default();
    w.u8(num).u8(0).u16(sig_off).u16(ix_idx).u16(pk_off).u16(ix_idx).u16(msg_off).u16(m.len() as u16).u16(ix_idx);
    w.bytes(&[7; 64]).bytes(pk).bytes(m);
    w.0
}

#[test]
fn ed25519_checks() {
    let pm = proof_message(&k(1), &k(2), 5, &[9; 32], &[3; 16], 2000);
    assert!(ed25519_ix_matches(&ed_ix(1, u16::MAX, &k(8), &pm), &k(8), &pm));
    assert!(!ed25519_ix_matches(&ed_ix(0, u16::MAX, &k(8), &pm), &k(8), &pm), "num_signatures 0 passes the precompile");
    assert!(!ed25519_ix_matches(&ed_ix(2, u16::MAX, &k(8), &pm), &k(8), &pm));
    assert!(!ed25519_ix_matches(&ed_ix(1, 0, &k(8), &pm), &k(8), &pm), "data from another instruction");
    assert!(!ed25519_ix_matches(&ed_ix(1, u16::MAX, &k(9), &pm), &k(8), &pm), "wrong attester");
    let other = proof_message(&k(1), &k(2), 6, &[9; 32], &[3; 16], 2000);
    assert!(!ed25519_ix_matches(&ed_ix(1, u16::MAX, &k(8), &pm), &k(8), &other), "replay to another tx_index");
    let mut short = ed_ix(1, u16::MAX, &k(8), &pm); short.truncate(100);
    assert!(!ed25519_ix_matches(&short, &k(8), &pm));
}

// ---------- scorer ----------
#[test]
fn scorer_drift_like_setup_flags_and_guarded_setup_is_clean() {
    let drift_like = scorer::Snapshot {
        multisig: Some(ms(2, (0..5).map(|i| Member { key: k(20 + i), mask: 7 }).collect(), false)),
        guard: None,
        nonces: vec![scorer::NonceInfo { authority_is_member: true, created_by_member: false }],
        admin_single_key: false,
        ..Default::default()
    };
    let mut dl = drift_like.clone();
    if let Some(m) = dl.multisig.as_mut() { m.time_lock = 0; }
    let r = scorer::score(&dl);
    let ids: Vec<&str> = r.findings.iter().map(|f| f.rule.id).collect();
    for id in ["S-TL0", "S-NOGUARD", "S-NONCE-EXT", "S-LOW-TH"] {
        assert!(ids.contains(&id), "missing {id}: {ids:?}");
    }
    assert!(r.installable);
    assert!(r.score < 50);

    let guarded = scorer::Snapshot { multisig: Some(ms(2, vec![inner_m(), guard_m()], false)), guard: Some(k(GUARD)), ..Default::default() };
    let r = scorer::score(&guarded);
    assert!(r.findings.is_empty(), "{:?}", r.findings.iter().map(|f| f.rule.id).collect::<Vec<_>>());
    assert_eq!(r.score, 100);

    let ctrl = scorer::Snapshot { multisig: Some(ms(2, vec![inner_m(), guard_m()], true)), guard: Some(k(GUARD)), ..Default::default() };
    assert!(!scorer::score(&ctrl).installable);
}

// ---------- exit path (immutable guard + permissionless exit) ----------
#[test]
fn exit_hands_full_control_back() {
    let outer = ms(2, vec![inner_m(), guard_m()], false);
    let acts = vec![
        ConfigAction::RemoveMember(k(GUARD)),
        ConfigAction::RemoveMember(k(10)),
        ConfigAction::AddMember(Member { key: k(10), mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ];
    assert_eq!(check_exit(&outer, &acts, &k(GUARD)), Ok(()));
}

#[test]
fn exit_refuses_wrong_shapes() {
    let outer = ms(2, vec![inner_m(), guard_m()], false);
    let g = k(GUARD);
    // does not remove the guard
    assert_eq!(check_exit(&outer, &[ConfigAction::ChangeThreshold(1)], &g), Err(ExitError::NotRemovingGuard));
    // removes then re-adds the guard
    assert_eq!(
        check_exit(&outer, &[ConfigAction::RemoveMember(g), ConfigAction::AddMember(guard_m())], &g),
        Err(ExitError::NotRemovingGuard)
    );
    // spending limits are not part of leaving
    assert_eq!(
        check_exit(&outer, &[ConfigAction::RemoveMember(g), ConfigAction::AddSpendingLimit { destinations_empty: true, amount: 1, mint: [0; 32] }], &g),
        Err(ExitError::UnsupportedAction)
    );
    // guard removed but nobody left can execute, and threshold 2 > 1 voter → would lock funds
    assert_eq!(check_exit(&outer, &[ConfigAction::RemoveMember(g)], &g), Err(ExitError::NotOperable));
    // executor restored but threshold still 2 with one voter
    assert_eq!(
        check_exit(&outer, &[
            ConfigAction::RemoveMember(g),
            ConfigAction::RemoveMember(k(10)),
            ConfigAction::AddMember(Member { key: k(10), mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ], &g),
        Err(ExitError::NotOperable)
    );
    // V1 M3 (12-03): the exit hands the multisig to a new key K
    assert_eq!(
        check_exit(&outer, &[
            ConfigAction::RemoveMember(g),
            ConfigAction::RemoveMember(k(10)),
            ConfigAction::AddMember(Member { key: k(55), mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
            ConfigAction::ChangeThreshold(1),
        ], &g),
        Err(ExitError::AddsNewMember)
    );
}


// ---------- M-TOKEN: SPL token shapes ----------
fn tok(tag: u8, amount: Option<u64>) -> Vec<u8> {
    let mut v = vec![tag];
    if let Some(a) = amount { v.extend_from_slice(&a.to_le_bytes()); }
    v
}

#[test]
fn token_transfer_to_seen_account_allowed_new_account_needs_proof() {
    let p = Policy::demo();
    // TransferChecked: [source, mint, destination, owner=vault]
    let m = msg(&[], &[(k(TOKEN), vec![k(110), k(111), k(112), k(1)], { let mut d = tok(12, Some(1_000_000)); d.push(6); d })]);
    let d = run(&m, &p);
    assert_eq!(d.verdict, Verdict::Allow);
    assert_eq!(d.token_outflows, vec![(k(112), 1_000_000)]);
    let mut obs = vec![];
    // never paid before, no proof → blocked
    assert_eq!(check_execute(&d, &p, 0, CapState::default(), &|_| false, None, &mut obs), Err(Reason::TokenNewDestNoProof));
    // with a valid proof → passes
    assert!(check_execute(&d, &p, 0, CapState::default(), &|_| false, Some(true), &mut obs).is_ok());
    // paid before → passes without proof
    assert!(check_execute(&d, &p, 0, CapState::default(), &|x| *x == k(112), None, &mut obs).is_ok());
    // Token-2022 plain Transfer [source, dest, owner] is the same rule
    let m = msg(&[], &[(k(TOKEN22), vec![k(110), k(113), k(1)], tok(3, Some(5)))]);
    assert_eq!(run(&m, &p).token_outflows, vec![(k(113), 5)]);
}

#[test]
fn badger_style_approve_and_owner_phishing_rejected() {
    let p = Policy::demo();
    for (t, r) in [(4u8, Reason::TokenDelegate), (13, Reason::TokenDelegate), (6, Reason::TokenAuthority)] {
        let d = run(&msg(&[], &[(k(TOKEN), vec![k(110), k(120), k(1)], tok(t, Some(u64::MAX)))]), &p);
        assert_eq!(d.verdict, Verdict::Reject(r), "token tag {t}");
    }
    // close account: rent back to the vault is fine, to someone else is not
    let d = run(&msg(&[], &[(k(TOKEN), vec![k(110), k(1), k(1)], tok(9, None))]), &p);
    assert_eq!(d.verdict, Verdict::Allow);
    let d = run(&msg(&[], &[(k(TOKEN), vec![k(110), k(121), k(1)], tok(9, None))]), &p);
    assert_eq!(d.verdict, Verdict::Reject(Reason::TokenAuthority));
}

#[test]
fn cashio_style_mint_follows_auth_response() {
    let mut p = Policy::demo();
    let m = msg(&[], &[(k(TOKEN), vec![k(130), k(131), k(1)], tok(7, Some(1)))]);
    assert_eq!(run(&m, &p).verdict, Verdict::Reject(Reason::TokenMint));
    p.auth_response = AuthResponse::Delay;
    assert_eq!(run(&m, &p).verdict, Verdict::Hold { delay: p.delay_secs, reason: Reason::TokenMint });
    p.m_token = Mode::Observe;
    let d = run(&m, &p);
    assert_eq!((d.verdict, d.observed), (Verdict::Allow, vec![Reason::TokenMint]));
}

#[test]
fn token_benign_and_unknown_extension() {
    let p = Policy::demo();
    // ATA create idempotent + revoke + burn + sync native
    let m = msg(&[], &[
        (k(ATA), vec![k(1), k(140), k(1)], vec![1]),
        (k(TOKEN), vec![k(110), k(1)], tok(5, None)),
        (k(TOKEN), vec![k(110), k(111), k(1)], tok(8, Some(1))),
        (k(TOKEN), vec![k(110)], tok(17, None)),
    ]);
    assert_eq!(run(&m, &p).verdict, Verdict::Allow);
    // Token-2022 extension instruction (e.g. 26 TransferFeeExtension) → fail-closed
    let d = run(&msg(&[], &[(k(TOKEN22), vec![k(110)], vec![26, 1])]), &p);
    assert_eq!(d.verdict, Verdict::Unverifiable(Reason::UnknownInstruction));
}

// ---------- M-LOOKALIKE: address poisoning ----------
#[test]
fn base58_matches_known_vectors() {
    let enc = |k: &Key| { let (b, n) = base58(k); String::from_utf8(b[..n].to_vec()).unwrap() };
    assert_eq!(enc(&[0u8; 32]), "11111111111111111111111111111111");
    let mut sys_stake = [0u8; 32];
    // Stake11111111111111111111111111111111111111
    sys_stake.copy_from_slice(&[6, 161, 216, 23, 145, 55, 84, 42, 152, 52, 55, 189, 254, 42, 122, 178, 85, 127, 83, 92, 138, 120, 114, 43, 104, 164, 157, 192, 0, 0, 0, 0]);
    assert_eq!(enc(&sys_stake), "Stake11111111111111111111111111111111111111");
    assert_eq!(&fingerprint(&sys_stake), b"Stak1111");
}

#[test]
fn lookalike_destination_blocked_even_with_proof() {
    let p = Policy::demo();
    let real = k(150);
    let fake = k(151);
    let d = run(&msg(&[], &[(k(SYS), vec![k(1), fake], tag_amt(2, 10))]), &p);
    let mut obs = vec![];
    let looks = |x: &Key| *x == fake; // pretend fake shares first/last 4 chars with `real`
    let seen = |x: &Key| *x == real;
    assert_eq!(check_execute_fp(&d, &p, 0, CapState::default(), &seen, &looks, Some(true), &mut obs), Err(Reason::Lookalike));
    // Observe: recorded, not blocked
    let mut p2 = p.clone();
    p2.m_lookalike = Mode::Observe;
    assert!(check_execute_fp(&d, &p2, 0, CapState::default(), &seen, &looks, Some(true), &mut obs).is_ok());
    assert!(obs.contains(&Reason::Lookalike));
}

#[test]
fn new_modules_count_in_tightening() {
    let p = Policy::demo();
    let mut q = p.clone();
    q.m_token = Mode::Observe;
    assert!(!p.is_tightening_to(&q));
    assert!(q.is_tightening_to(&p));
    q.m_token = Mode::Enforce;
    q.m_lookalike = Mode::Off;
    assert!(!p.is_tightening_to(&q));
}


// ---------- registered protocol withdrawals (Raydium 2022-12, Pump.fun 2024-05, Infini 2025-02) ----------
#[test]
fn protocol_withdraw_without_amount_always_needs_proof() {
    let p = Policy::demo();
    let m = msg(&[], &[(k(RAYDIUM), vec![k(160), k(161), k(1), k(162)], WITHDRAW_PNL.to_vec())]);
    let d = run(&m, &p);
    assert_eq!(d.verdict, Verdict::Allow);
    assert!(d.needs_proof);
    assert_eq!(d.outflows, vec![(k(162), 0)]);
    let mut obs = vec![];
    assert_eq!(check_execute(&d, &p, 0, CapState::default(), &|_| true, None, &mut obs), Err(Reason::ProofMissing));
    assert!(check_execute(&d, &p, 0, CapState::default(), &|_| true, Some(true), &mut obs).is_ok());
}

#[test]
fn protocol_withdraw_with_amount_counts_like_a_transfer() {
    let p = Policy::demo();
    let mut data = PUMP_WITHDRAW.to_vec();
    data.extend_from_slice(&(12_300 * 1_000_000_000u64).to_le_bytes());
    let d = run(&msg(&[], &[(k(PUMP), vec![k(170), k(171), k(1)], data)]), &p);
    assert_eq!((d.outflow_total, d.outflows.clone()), (12_300 * 1_000_000_000, vec![(k(171), 12_300 * 1_000_000_000)]));
    let mut obs = vec![];
    assert_eq!(check_execute(&d, &p, 0, CapState::default(), &|_| true, None, &mut obs), Err(Reason::ProofMissing));
    // small one under the proof threshold: only the caps apply
    let mut data = PUMP_WITHDRAW.to_vec();
    data.extend_from_slice(&(1_000_000_000u64).to_le_bytes());
    let d = run(&msg(&[], &[(k(PUMP), vec![k(170), k(171), k(1)], data)]), &p);
    assert!(check_execute(&d, &p, 0, CapState::default(), &|_| true, None, &mut obs).is_ok());
    // other instructions of a registered protocol stay fail-closed
    let d = run(&msg(&[], &[(k(PUMP), vec![k(170)], vec![1; 8])]), &p);
    assert_eq!(d.verdict, Verdict::Unverifiable(Reason::UnknownInstruction));
}

#[test]
fn foreign_message_signer_is_found() {
    // msg() makes key 0 the vault; num_signers says how many leading keys sign
    let mut m = msg(&[], &[(k(SYS), vec![k(1), k(120)], { let mut d = 2u32.to_le_bytes().to_vec(); d.extend_from_slice(&5u64.to_le_bytes()); d })]);
    m.num_signers = 1;
    assert_eq!(foreign_signer(&m, &[k(1)]), None);
    // a second signer that is neither the vault nor an ephemeral signer (V2-05: the executing wallet)
    m.account_keys.insert(1, k(130));
    m.num_signers = 2;
    assert_eq!(foreign_signer(&m, &[k(1)]), Some(k(130)));
    // listed as an ephemeral signer → allowed
    assert_eq!(foreign_signer(&m, &[k(1), k(130)]), None);
    // the attacker first, the vault second (V1 M1)
    m.account_keys.swap(0, 1);
    assert_eq!(foreign_signer(&m, &[k(1)]), Some(k(130)));
}

#[test]
fn sol_payment_does_not_make_a_token_destination_known() {
    // V1 H3: X was paid SOL before; a token transfer to X still needs the proof
    let p = Policy::demo();
    let m = msg(&[], &[(k(TOKEN), vec![k(110), k(111), k(112), k(1)], { let mut d = tok(12, Some(1_000_000)); d.push(6); d })]);
    let d = run(&m, &p);
    let mut obs = vec![];
    let sol_seen = |x: &Key| *x == k(112);
    let tok_seen = |_: &Key| false;
    assert_eq!(check_execute_split(&d, &p, 0, CapState::default(), &sol_seen, &tok_seen, &|_| false, None, &mut obs), Err(Reason::TokenNewDestNoProof));
    // paid tokens before → passes without proof
    assert!(check_execute_split(&d, &p, 0, CapState::default(), &tok_seen, &sol_seen, &|_| false, None, &mut obs).is_ok());
    // and a token payment does not make the same key a known SOL destination
    let t = msg(&[], &[(k(SYS), vec![k(1), k(112)], { let mut d = 2u32.to_le_bytes().to_vec(); d.extend_from_slice(&(p.new_dest_cap_lamports + 1).to_le_bytes()); d })]);
    let d = run(&t, &p);
    assert_eq!(check_execute_split(&d, &p, 0, CapState::default(), &tok_seen, &sol_seen, &|_| false, Some(true), &mut obs), Err(Reason::NewDestCapExceeded));
}

// ---------- address lookup tables resolved on-chain (V2-13 / V3b, user decision 12-03) ----------
fn alt_data(addrs: &[Key]) -> Vec<u8> {
    let mut d = vec![0u8; ALT_META_SIZE];
    d[0..4].copy_from_slice(&1u32.to_le_bytes());
    for a in addrs {
        d.extend_from_slice(a);
    }
    d
}

#[test]
fn lookup_tables_resolve_in_squads_index_order() {
    // static keys: vault k(1), System; instruction accounts 2 and 3 point into the tables.
    // Index order: static (0,1), all writable loaded (2 = t1[1], 3 = t2[0]), all readonly (4 = t1[0]).
    let mut m = msg(&[k(SYS)], &[]);
    m.instructions.push(CompiledIx { program_id_index: 1, account_indexes: vec![0, 3], data: tag_amt(2, 7) });
    m.address_table_lookups.push(Lookup { account_key: k(77), writable_indexes: vec![1], readonly_indexes: vec![0] });
    m.address_table_lookups.push(Lookup { account_key: k(78), writable_indexes: vec![0], readonly_indexes: vec![] });
    let t1 = alt_data(&[k(40), k(41)]);
    let t2 = alt_data(&[k(50)]);
    let (a1, a2) = (alt_addresses(&t1).unwrap(), alt_addresses(&t2).unwrap());
    let loaded = resolve_lookups(&m, &[a1, a2]).unwrap();
    assert_eq!(loaded, vec![k(41), k(50), k(40)]);
    let acts = classify_resolved(&m, &loaded, &known());
    assert_eq!(acts, vec![Action::Outflow { kind: OutflowKind::SystemTransfer, to: k(50), lamports: 7 }]);
    // without the tables the message stays unverifiable
    assert!(classify_message(&m, &known()).is_none());
    // index past the end of a table, wrong table count, not a table: unresolvable
    m.address_table_lookups[1].writable_indexes = vec![1];
    assert!(resolve_lookups(&m, &[a1, a2]).is_none());
    assert!(resolve_lookups(&m, &[a1]).is_none());
    assert!(alt_addresses(&[0u8; 10]).is_none());
    let mut bad = t1.clone();
    bad[0] = 0; // uninitialized state
    assert!(alt_addresses(&bad).is_none());
}

// ---------- V1b B-L2: CloseAccount rent must go to the real vault, not message key 0 ----------
#[test]
fn close_account_judged_against_the_real_vault() {
    // key 0 = an ephemeral signer k(60), key 1 = the vault k(1)
    let mut m = msg(&[], &[]);
    m.account_keys = vec![k(60), k(1), k(61), k(TOKEN)];
    m.num_signers = 2;
    m.instructions.push(CompiledIx { program_id_index: 3, account_indexes: vec![2, 0, 1], data: vec![9] });
    // old reading (key 0 taken as the vault): harmless
    assert_eq!(classify_message(&m, &known()).unwrap(), vec![Action::Benign]);
    // with the real vault: rent goes elsewhere
    assert!(matches!(classify_message_for(&m, &known(), &k(1)).unwrap()[0], Action::TokenAuth { kind: TokenAuthKind::CloseToOther, .. }));
    // destination = the real vault: harmless
    m.instructions[0].account_indexes = vec![2, 1, 1];
    assert_eq!(classify_message_for(&m, &known(), &k(1)).unwrap(), vec![Action::Benign]);
}

// ---------- guard account views for `kova watch` (12-03) ----------
#[test]
fn guard_views_parse_and_refuse_other_layouts() {
    use crate::guard_state::*;
    let pol = |w: &mut Writer, delay: i64, exit: i64| {
        w.u8(2).u8(0).u8(2).u8(2).u8(2).u8(2).i64(delay).i64(exit).u32(0).u64(1).i64(3600).u64(2).u64(3).u8(2).u8(2);
    };
    let mut w = Writer::default();
    w.bytes(&DISC_GUARD_CONFIG).bytes(&k(1)).bytes(&k(2)).bytes(&k(3)).u8(255).u8(254);
    pol(&mut w, 60, 86_400);
    w.u8(1);
    pol(&mut w, 60, 864_000);
    w.i64(1_000);
    w.i64(5).u64(6).u64(7);
    w.bytes(&[0u8; 32 * 16]).u8(0).bytes(&[0u8; 8 * 16]).bytes(&[0u8; 16]).bytes(&[0u8; 8 * 16]).bytes(&[0u8; 12 * 48]).u8(0);
    w.bytes(&[0u8; 43 * 4]).u8(0).u64(9).bytes(&[7u8; 32]).i64(2_000);
    let mut d = w.0.clone();
    d.resize(GUARD_CONFIG_LEN, 0);
    let g = GuardView::parse(&d).unwrap();
    assert_eq!((g.multisig, g.policy_authority, g.attester), (k(1), k(2), k(3)));
    assert_eq!((g.policy.delay_secs, g.policy.exit_delay_secs), (60, 86_400));
    assert_eq!(g.pending.as_ref().map(|(p, eta)| (p.exit_delay_secs, *eta)), Some((864_000, 1_000)));
    assert_eq!((g.cap_window_start, g.cap_spent, g.cap_spent_new_dest, g.record_seq, g.exit_ready_at), (5, 6, 7, 9, 2_000));
    // a config of another build (another size) is reported, not misread
    assert_eq!(GuardView::parse(&d[..1265]), Err(ViewError::OtherLayout { len: 1265 }));
    let mut r = Writer::default();
    r.bytes(&DISC_REVIEW_RECORD).bytes(&k(4)).u64(12).u8(1).bytes(&[0u8; 64]).i64(100).u8(1).u8(1).i64(86_500).u8(250).u8(1);
    let rv = ReviewView::parse(&r.0).unwrap();
    assert_eq!((rv.tx_index, rv.kind, rv.verdict, rv.reason, rv.hold_until, rv.cancel_requested), (12, 1, 1, 1, 86_500, true));
    assert_eq!(ReviewView::parse(&r.0[..132]), Err(ViewError::OtherLayout { len: 132 }));
    assert_eq!((verdict_name(1), reason_name(28)), ("Hold", "StaleProposal"));
}

// ---------- a proven payment skips the new-destination cap (user decision 12-03) ----------
#[test]
fn proven_payment_to_a_new_destination_skips_the_new_dest_cap() {
    let mut p = Policy::demo();
    p.proof_threshold = 100;
    p.new_dest_cap_lamports = 50;
    p.cap_lamports = 1_000;
    p.cap_window_secs = 3600;
    let pay = |amt: u64| decide_vault(Some(&[Action::Outflow { kind: OutflowKind::SystemTransfer, to: k(70), lamports: amt }]), &p);
    let unseen = |_: &Key| false;
    let none = |_: &Key| false;
    let cap0 = CapState { window_start: 0, spent: 0, spent_new_dest: 0 };
    let run = |amt: u64, proof: Option<bool>| {
        let mut obs = vec![];
        check_execute_split(&pay(amt), &p, 10, cap0, &unseen, &unseen, &none, proof, &mut obs)
    };
    // above the proof threshold, valid proof: no reason 12, and the amount is not counted as new-destination spend
    let c = run(150, Some(true)).unwrap();
    assert_eq!((c.spent, c.spent_new_dest), (150, 0));
    // the same without a proof stops at the proof rule
    assert_eq!(run(150, None), Err(Reason::ProofMissing));
    // below the proof threshold a valid proof exempts nothing: M7(a) stays closed
    assert_eq!(run(80, Some(true)), Err(Reason::NewDestCapExceeded));
    // the hourly total cap still applies to proven payments
    assert_eq!(run(1_500, Some(true)), Err(Reason::CapExceeded));
}

// ---------- install readiness, kept apart from the score (12-04) ----------
#[test]
fn install_check_separates_ready_blocked_and_unknown() {
    use crate::install::*;
    let g = k(GUARD);
    let fresh_b = ms(2, vec![inner_m(), guard_m()], false);
    let snap = |m: &Multisig, sl: usize| scorer::Snapshot {
        multisig: Some(m.clone()),
        spending_limits: vec![scorer::SpendingLimitInfo { destinations_empty: true }; sl],
        ..Default::default()
    };
    let check = |m: &Multisig, guard: GuardSeen, sl_found: usize, sl: Lookup| {
        let mut s = snap(m, sl_found);
        if guard == GuardSeen::Installed { s.guard = Some(g); }
        install_check(m, &g, &scorer::score(&s), guard, sl)
    };

    // structure B, no proposal yet, spending limits listed and empty: initialize can run
    let r = check(&fresh_b, GuardSeen::ConfigMissing, 0, Lookup::Checked);
    assert_eq!((r.state, r.reasons.clone()), (InstallState::Ready, vec![]));
    // same multisig, the spending limit lookup failed: never the same answer as "0 found"
    let r = check(&fresh_b, GuardSeen::ConfigMissing, 0, Lookup::Failed);
    assert_eq!((r.state, r.reasons.clone()), (InstallState::Unknown, vec![InstallReason::SpendingLimitUnknown]));
    // ... while the score and the critical flag stay what the rules say
    let s = scorer::score(&snap(&fresh_b, 0));
    assert!(s.installable);
    // a limit that was found blocks, whatever else failed
    let r = check(&fresh_b, GuardSeen::Unknown, 1, Lookup::Checked);
    assert_eq!(r.state, InstallState::Blocked);
    assert_eq!(r.reasons, vec![InstallReason::Critical, InstallReason::GuardUnknown]);

    // proposals already made: initialize refuses with 6015
    let mut used = fresh_b.clone();
    used.transaction_index = 41;
    let r = check(&used, GuardSeen::ConfigMissing, 0, Lookup::Checked);
    assert_eq!((r.state, r.reasons.clone()), (InstallState::Blocked, vec![InstallReason::NotFresh(41)]));
    // an installed guard on the same multisig is fine: proposals are its normal life
    let r = check(&used, GuardSeen::Installed, 0, Lookup::Checked);
    assert_eq!((r.state, r.reasons.clone()), (InstallState::Installed, vec![]));
    // config read failed: not known whether 41 proposals matter
    let r = check(&used, GuardSeen::Unknown, 0, Lookup::Checked);
    assert_eq!((r.state, r.reasons.clone()), (InstallState::Unknown, vec![InstallReason::GuardUnknown]));

    // an ordinary 2-of-3 without the guard member: no direct install on this account
    let plain = ms(2, (0..3).map(|i| Member { key: k(20 + i), mask: 7 }).collect(), false);
    let r = check(&plain, GuardSeen::NotMember, 0, Lookup::Checked);
    assert_eq!((r.state, r.reasons.clone()), (InstallState::Blocked, vec![InstallReason::NotStructureB(InstallError::GuardNotMember)]));
    assert!(scorer::score(&snap(&plain, 0)).installable); // no critical: the old flag is unchanged

    // the guard alone can vote: initialize refuses with 6014
    let alone = ms(1, vec![guard_m()], false);
    let r = check(&alone, GuardSeen::ConfigMissing, 0, Lookup::Checked);
    assert_eq!((r.state, r.reasons.clone()), (InstallState::Blocked, vec![InstallReason::NoCustomer]));

    // exit-code mapping: only ready and installed end with 0
    assert!(InstallState::Ready.ok() && InstallState::Installed.ok());
    assert!(!InstallState::Blocked.ok() && !InstallState::Unknown.ok());
}

// ---------- 12-04 review of the registered rotation (dev session) ----------
// Each change kind must stay monotone: Delay <= RegisteredRotation <= Reject.
#[test]
fn registered_rotation_sits_between_delay_and_reject_for_every_kind() {
    let rank = |v: &Verdict| match v { Verdict::Allow => 0, Verdict::Hold { .. } => 1, Verdict::Reject(_) => 2, Verdict::Unverifiable(_) => 3 };
    let mut admin = UPDATE_ADMIN.to_vec();
    admin.extend_from_slice(&[0; 32]);
    let cases: Vec<(&str, VaultMessage)> = vec![
        ("stake authorize", msg(&[], &[(k(STAKE), vec![k(50), k(1)], tag(1))])),
        ("program upgrade", msg(&[], &[(k(LOADER), vec![k(11), k(70), k(71), k(72), k(1)], tag(3))])),
        ("program set authority", msg(&[], &[(k(LOADER), vec![k(11), k(1), k(12)], tag(4))])),
        ("program set authority + compute budget", msg(&[], &[(k(LOADER), vec![k(11), k(1), k(12)], tag(4)), (k(CB), vec![], vec![])])),
        ("program close", msg(&[], &[(k(LOADER), vec![k(70), k(1)], tag(5))])),
        ("protocol admin", msg(&[], &[(k(DRIFT), vec![k(80), k(1)], admin)])),
        ("token mint", msg(&[], &[(k(TOKEN), vec![k(130), k(131), k(1)], tok(7, Some(1)))])),
    ];
    let with = |r: AuthResponse| { let mut p = Policy::demo(); p.auth_response = r; p };
    let mut got = vec![];
    for (name, m) in &cases {
        let d = run(m, &with(AuthResponse::Delay)).verdict;
        let r = run(m, &with(AuthResponse::RegisteredRotation)).verdict;
        let j = run(m, &with(AuthResponse::Reject)).verdict;
        assert!(rank(&d) <= rank(&r) && rank(&r) <= rank(&j), "{name}: {d:?} {r:?} {j:?}");
        got.push((*name, r));
    }
    let hold = |reason| Verdict::Hold { delay: Policy::demo().delay_secs, reason };
    assert_eq!(got, vec![
        ("stake authorize", Verdict::Reject(Reason::AuthChange)),
        // availability cost of the choice: upgrades that Delay only held are rejected
        ("program upgrade", Verdict::Reject(Reason::AuthChange)),
        ("program set authority", hold(Reason::RotationApprovalRequired)),
        ("program set authority + compute budget", Verdict::Reject(Reason::AuthChange)),
        ("program close", Verdict::Reject(Reason::AuthChange)),
        ("protocol admin", Verdict::Reject(Reason::AuthChange)),
        // working tree 13:55: mint follows Delay; the 13:53 snapshot (VM build) rejected it
        ("token mint", hold(Reason::TokenMint)),
    ]);
}

#[test]
fn registered_rotation_order_refuses_every_near_miss() {
    use crate::rotation::matches_order;
    let ok = |m: &VaultMessage| matches_order(m, &k(LOADER), &k(11), &k(1), &k(12));
    assert!(ok(&msg(&[], &[(k(LOADER), vec![k(11), k(1), k(12)], tag(4))])));
    // SetAuthorityChecked (7) passes the order; the successor must sign, which review
    // refuses as a foreign signer before any receipt matters.
    assert!(ok(&msg(&[], &[(k(LOADER), vec![k(11), k(1), k(12)], tag(7))])));
    let near = [
        ("make immutable (no successor)", msg(&[], &[(k(LOADER), vec![k(11), k(1)], tag(4))])),
        ("upgrade tag", msg(&[], &[(k(LOADER), vec![k(11), k(1), k(12)], tag(3))])),
        ("trailing data", msg(&[], &[(k(LOADER), vec![k(11), k(1), k(12)], { let mut v = tag(4); v.push(0); v })])),
        ("other program", msg(&[], &[(k(STAKE), vec![k(11), k(1), k(12)], tag(4))])),
        ("buffer, not program data", msg(&[], &[(k(LOADER), vec![k(13), k(1), k(12)], tag(4))])),
        ("swapped authority", msg(&[], &[(k(LOADER), vec![k(11), k(12), k(1)], tag(4))])),
        ("extra account", msg(&[], &[(k(LOADER), vec![k(11), k(1), k(12), k(14)], tag(4))])),
    ];
    for (name, m) in &near { assert!(!ok(m), "{name}"); }
    assert!(!matches_order(&near[0].1, &k(LOADER), &k(11), &k(1), &k(1)), "successor == current");
    let same = msg(&[], &[(k(LOADER), vec![k(11), k(1), k(1)], tag(4))]);
    assert!(!matches_order(&same, &k(LOADER), &k(11), &k(1), &k(1)));
    // A buffer SetAuthority is still held for a receipt at review, but no receipt can be
    // registered for it (program data is derived from the program id): it never executes.
    let mut p = Policy::demo();
    p.auth_response = AuthResponse::RegisteredRotation;
    assert_eq!(run(&near[4].1, &p).verdict.reason(), Reason::RotationApprovalRequired);
}

#[test]
fn auth_response_wire_byte_two_changed_meaning() {
    // Before 12-04 the guard read every byte other than 1 as Reject. A config that stored
    // 2 before the upgrade reads as RegisteredRotation afterwards, without a pending wait.
    assert_eq!(AuthResponse::from_wire(0), AuthResponse::Reject);
    assert_eq!(AuthResponse::from_wire(1), AuthResponse::Delay);
    assert_eq!(AuthResponse::from_wire(2), AuthResponse::RegisteredRotation);
    for b in 3..=255u8 { assert_eq!(AuthResponse::from_wire(b), AuthResponse::Reject); }
    // 12-04 decision: a new policy may only store 0..=2 (initialize and set_policy check it).
    assert!((0..=2u8).all(AuthResponse::wire_valid));
    assert!(!(3..=255u8).any(AuthResponse::wire_valid));
}

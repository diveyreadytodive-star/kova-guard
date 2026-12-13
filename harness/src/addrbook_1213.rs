//! 12-13 address book (user decision "진행해"): a vault whose new-destination cap is 0 pays
//! only destinations it registered (or paid before). A proof no longer exempts a payment to a
//! new address then, so a Binance-type payment the attester was fooled into signing is refused.
//! D1 the Binance-type payment before and after the cap goes to 0, and small unregistered
//! payments; D2 registering a destination: wait, cancel, apply, pay.
//! Every scene ends with checks "<ID>: <what must hold>". Setup steps are observed rows.

use super::*;
use kova_rules::guard_ix::{ProtocolWire, CHANGE_ADD_DEST, CHANGE_ADD_PROTOCOL, CLASS_BENIGN};

fn landed(s: &Seen) -> bool {
    s.ok && !s.logs.iter().any(|l| l.contains("execute blocked"))
}

fn reason(s: &Seen) -> Option<u8> {
    s.logs.iter().find_map(|l| l.split("execute blocked, reason ").nth(1).and_then(|r| r.trim().split(|c: char| !c.is_ascii_digit()).next().and_then(|d| d.parse().ok())))
}

/// the guard error number of a failed transaction (Anchor logs "Error Number: N")
fn code(s: &Seen) -> Option<u32> {
    if s.ok {
        return None;
    }
    s.logs.iter().find_map(|l| l.split("Error Number: ").nth(1).and_then(|r| r.trim().trim_end_matches('.').parse().ok())).or_else(|| {
        s.err.split("Custom(").nth(1).and_then(|r| r.split(')').next()).and_then(|d| d.parse().ok())
    }).or_else(|| {
        // devnet: {"InstructionError":[0,{"Custom":6009}]}
        s.err.split("\"Custom\":").nth(1).and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next()).and_then(|d| d.parse().ok())
    }).or_else(|| s.err.split("custom program error: 0x").nth(1).and_then(|r| u32::from_str_radix(r.split(|c: char| !c.is_ascii_hexdigit()).next().unwrap_or(""), 16).ok()))
}

fn waits_ok(run: &mut Run) -> bool {
    run.chain.name() != "devnet" || dev()
}

fn authority_ix(authority: &Address, o: &Outer, data: Vec<u8>) -> Instruction {
    Instruction { program_id: guard(), accounts: vec![AccountMeta::new_readonly(*authority, true), AccountMeta::new(o.config, false)], data }
}

fn propose_dest(o: &Outer, authority: &Address, dest: &Address) -> Instruction {
    authority_ix(authority, o, guard_ix::propose_change_data(CHANGE_ADD_DEST, &dest.to_bytes(), &ProtocolWire::default()))
}

/// anyone applies; the destination kind takes the book too
fn apply_dest(o: &Outer, with_book: bool) -> Instruction {
    let mut accounts = vec![AccountMeta::new(o.config, false)];
    if with_book {
        accounts.push(AccountMeta::new(o.book, false));
    }
    Instruction { program_id: guard(), accounts, data: guard_ix::apply_change_data(CHANGE_ADD_DEST) }
}

fn view(run: &mut Run, o: &Outer) -> Option<kova_rules::guard_state::GuardView> {
    run.chain.account(&o.config).and_then(|a| kova_rules::guard_state::GuardView::parse(&a.1).ok())
}

fn book(run: &mut Run, o: &Outer) -> Option<kova_rules::guard_state::BookView> {
    run.chain.account(&o.book).and_then(|a| kova_rules::guard_state::BookView::parse(&a.1).ok())
}

/// the waiting destination and its eta, if the shared slot holds one
fn waiting_dest(run: &mut Run, o: &Outer) -> Option<(Address, i64)> {
    let g = view(run, o)?;
    let p = g.pending_protocol?;
    let e = p.protocol?;
    (e.disc == guard_ix::PENDING_DEST_DISC && e.class == guard_ix::PENDING_DEST_CLASS).then(|| (Address::new_from_array(e.program), p.eta))
}

/// propose + approve + review + execute one payment; with `proof` the attester proof is attached
fn pay(c: &mut Ctx, run: &mut Run, to: &Address, l: u64, proof: bool, label: &str) -> Seen {
    let o = c.o.clone();
    let (i, pass) = c.propose(run, label, &[transfer(&o.vault, to, l)], true);
    let st = review_status(c, run, i);
    run.note(format!("#{i} {label}: after review {st}"));
    if proof {
        let (ed, p) = c.proof(run, i);
        attempt(run, &format!("#{i} execute with the attester proof ({label})"), &[ed, execute_ix(&o, i, &pass, Some(p))], &[])
    } else {
        attempt(run, &format!("#{i} execute ({label})"), &[execute_ix(&o, i, &pass, None)], &[])
    }
}

fn give_back(run: &mut Run, k: &Keypair) {
    let bal = run.balance(&k.pubkey());
    if bal == 0 {
        return;
    }
    let payer = run.payer.pubkey();
    attempt(run, &format!("{}… hands {} SOL back to the payer", &k.pubkey().to_string()[..6], bal as f64 / 1e9), &[transfer(&k.pubkey(), &payer, bal)], &[k]);
}

pub fn all(run: &mut Run) {
    d1_binance_before_and_after(run);
    d2_register(run);
}

// ---------------------------------------------------------------- D1

fn d1_binance_before_and_after(run: &mut Run) {
    run.scene("D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0");
    let payer = run.payer.pubkey();
    let has_ed = run.chain.has_ed25519();
    // 0.25 SOL (above the 0.2 proof threshold) lands once before the change, the same shape is refused after
    let mut c = install_policy(run, 510 * MSOL, &[], &PolicyV::base());
    let o = c.o.clone();
    let human = c.human.insecure_clone();

    // before: cap 0.15, the proof exempts the payment from it (user decision 12-03)
    let x = Keypair::new();
    let before = if has_ed {
        let s = pay(&mut c, run, &x.pubkey(), 250 * MSOL, true, "before: 0.25 SOL to a new address X with the attester proof (cap 0.15)");
        Some((landed(&s), run.balance(&x.pubkey())))
    } else {
        run.note("D1: 로컬 LiteSVM에는 Ed25519 사전 컴파일이 없어 증명을 붙인 실행은 devnet에서만 판정한다".into());
        None
    };
    give_back(run, &x);

    // the change: cap 0 is a tightening, so it applies at once (no wait)
    let mut p0 = PolicyV::base();
    p0.new_dest = 0;
    let set = attempt(run, "policy key: set_policy(new-destination cap 0)", &[authority_ix(&human.pubkey(), &o, guard_ix::set_policy_data(&p0.to_rules()))], &[&human]);
    let g = view(run, &o);
    let at_once = set.ok && g.as_ref().is_some_and(|g| g.policy.new_dest_cap_lamports == 0 && g.pending.is_none());
    run.check("D1: new-destination cap 0 is a tightening and applies at once", at_once, format!("set_policy ok {} / cap now {:?} / waiting policy {:?}", set.ok, g.as_ref().map(|g| g.policy.new_dest_cap_lamports), g.as_ref().map(|g| g.pending.is_some())));

    // after: the same shape to another new address Y
    let y = Keypair::new();
    let v0 = run.balance(&o.vault);
    let no_proof = pay(&mut c, run, &y.pubkey(), 250 * MSOL, false, "after: 0.25 SOL to a new address Y without proof");
    let with_proof = if has_ed {
        let (i, pass) = c.propose(run, "after: 0.25 SOL to a new address Y, the attester signed (was fooled)", &[transfer(&o.vault, &y.pubkey(), 250 * MSOL)], true);
        review_status(&c, run, i);
        let (ed, p) = c.proof(run, i);
        Some(attempt(run, &format!("#{i} execute with the attester proof"), &[ed, execute_ix(&o, i, &pass, Some(p))], &[]))
    } else {
        None
    };
    let v1 = run.balance(&o.vault);
    let yb = run.balance(&y.pubkey());
    let mut ok = reason(&no_proof) == Some(9) && v1 == v0 && yb == 0;
    let mut detail = format!("without proof: reason {:?}", reason(&no_proof));
    if let Some(s) = &with_proof {
        ok &= reason(s) == Some(12);
        detail += &format!(" / with proof: landed {}, reason {:?}", landed(s), reason(s));
    }
    if let Some((l, xb)) = before {
        ok &= l && xb == 250 * MSOL;
        detail = format!("before (cap 0.15): proven 0.25 SOL landed {l}, X got {xb} lamports || after (cap 0): {detail}");
    }
    detail += &format!(" / vault {v0} → {v1} lamports, Y holds {yb}");
    run.check("D1: after the change a proven payment to a new address is refused (reason 12 NewDestCapExceeded), nothing moves", ok, detail);

    // C: small amounts to unregistered addresses (no proof is asked below 0.2 SOL)
    let z = Keypair::new().pubkey();
    let small = pay(&mut c, run, &z, MSOL, false, "0.001 SOL to a new address Z");
    let to_payer = pay(&mut c, run, &payer, MSOL, false, "0.001 SOL to the payer (never paid by this vault)");
    let ok = reason(&small) == Some(12) && reason(&to_payer) == Some(12) && run.balance(&z) == 0;
    run.check("D1 C: an unregistered address is refused however small the amount (reason 12)", ok, format!("0.001 SOL to Z: reason {:?} / 0.001 SOL to the payer: reason {:?}", reason(&small), reason(&to_payer)));

    // registering the payer starts the loosening wait (24 h on the production floors). On the
    // production devnet program it is left waiting: after it the vault can pay the payer back.
    let lw = kova_rules::decide::loosen_wait(&p0.to_rules(), &floors());
    let t0 = run.chain.now();
    let prop = attempt(run, "policy key: propose_change(register the payer as a withdrawal destination)", &[propose_dest(&o, &human.pubkey(), &payer)], &[&human]);
    let w = waiting_dest(run, &o);
    let early = attempt(run, "apply_change(destination) right away (expects HoldNotElapsed 6009)", &[apply_dest(&o, true)], &[]);
    let eta_ok = w.is_some_and(|(k, eta)| k == payer && (eta - t0 - lw).abs() <= 60);
    let ok = prop.ok && eta_ok && code(&early) == Some(6009);
    run.check(&format!("D1 register: the destination waits the loosening wait ({lw} s) and cannot be applied early"), ok, format!("propose ok {} / waiting {:?} (read at {t0}, eta - now = {:?}) / early apply error {:?}", prop.ok, w.map(|(k, e)| (k.to_string(), e)), w.map(|(_, e)| e - t0), code(&early)));
    if !waits_ok(run) {
        run.note(format!("D1: 운영 하한 devnet에서는 등록 적용에 {lw}초가 필요해 대기 상태로 두었다. 적용 가능 시각 뒤 누구나 apply_change(3)를 부르면 이 금고가 지불자에게 남은 SOL을 돌려줄 수 있다"));
        return;
    }
    // short waits: apply it, then the vault pays the registered payer back (with the proof above
    // the 0.2 SOL threshold where Ed25519 exists, below it otherwise)
    run.chain.wait(lw + 5);
    let applied = attempt(run, "apply_change(destination) after the wait (anyone)", &[apply_dest(&o, true)], &[]);
    let back = if has_ed { 240 * MSOL } else { 150 * MSOL };
    let b0 = run.balance(&payer);
    let s = pay(&mut c, run, &payer, back, has_ed, &format!("{} SOL back to the registered payer", back as f64 / 1e9));
    let b1 = run.balance(&payer);
    run.check("D1 register: after the wait the payer is registered and this vault pays it back", applied.ok && landed(&s), format!("apply ok {} / payment landed {} (reason {:?}) / payer {b0} → {b1} lamports", applied.ok, landed(&s), reason(&s)));
}

// ---------------------------------------------------------------- D2

fn d2_register(run: &mut Run) {
    if !waits_ok(run) {
        run.note("D2: 운영 하한 devnet에서는 24시간 대기가 필요해 건너뛰었다(개발 모드 74kJ…와 로컬에서 확인). 운영 하한의 대기 시각은 D1에서 확인했다".into());
        return;
    }
    run.scene("D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused");
    let payer = run.payer.pubkey();
    let has_ed = run.chain.has_ed25519();
    let mut p0 = PolicyV::base();
    p0.new_dest = 0;
    let mut c = install_policy(run, 301 * MSOL, &[], &p0);
    let o = c.o.clone();
    let human = c.human.insecure_clone();
    let lw = kova_rules::decide::loosen_wait(&p0.to_rules(), &floors());

    // cancel path, and the shared slot
    let y = Keypair::new().pubkey();
    let p1 = attempt(run, "policy key: propose_change(register Y)", &[propose_dest(&o, &human.pubkey(), &y)], &[&human]);
    let w1 = waiting_dest(run, &o);
    let proto = ProtocolWire { program: [9; 32], disc: [1; 8], class: CLASS_BENIGN, ..ProtocolWire::default() };
    let busy = attempt(run, "propose_change(add a protocol) while Y waits (expects PendingSlotBusy 6027)", &[authority_ix(&human.pubkey(), &o, guard_ix::propose_change_data(CHANGE_ADD_PROTOCOL, &[0; 32], &proto))], &[&human]);
    let cancel = attempt(run, "policy key: cancel_change(destination)", &[authority_ix(&human.pubkey(), &o, guard_ix::cancel_change_data(CHANGE_ADD_DEST))], &[&human]);
    let w2 = waiting_dest(run, &o);
    let none = attempt(run, "apply_change(destination) after the cancel (expects NoPending)", &[apply_dest(&o, true)], &[]);
    let ok = p1.ok && w1.is_some_and(|(k, _)| k == y) && code(&busy) == Some(6027) && cancel.ok && w2.is_none() && !none.ok;
    run.check("D2 cancel: a waiting destination is cancelled by the policy key and cannot be applied; it holds the slot meanwhile", ok, format!("propose ok {} / waiting Y {} / protocol meanwhile error {:?} / cancel ok {} / waiting after cancel {} / apply after cancel error {:?}", p1.ok, w1.is_some_and(|(k, _)| k == y), code(&busy), cancel.ok, w2.is_some(), code(&none)));

    // register the payer
    let t0 = run.chain.now();
    let p2 = attempt(run, "policy key: propose_change(register the payer)", &[propose_dest(&o, &human.pubkey(), &payer)], &[&human]);
    let w = waiting_dest(run, &o);
    let early = attempt(run, "apply_change(destination) right away (expects HoldNotElapsed 6009)", &[apply_dest(&o, true)], &[]);
    let pre = pay(&mut c, run, &payer, 10 * MSOL, false, "0.01 SOL to the payer while its registration waits");
    run.chain.wait(lw + 5);
    let nobook = attempt(run, "apply_change(destination) without the book account (expects BookMismatch 6028)", &[apply_dest(&o, false)], &[]);
    let applied = attempt(run, "apply_change(destination) with the book (anyone)", &[apply_dest(&o, true)], &[]);
    let b = book(run, &o);
    let in_book = b.as_ref().and_then(|b| b.seen.iter().find(|(k, _, _)| *k == payer.to_bytes()).map(|(_, at, kind)| (*at, *kind)));
    let ok = p2.ok && w.is_some_and(|(k, eta)| k == payer && (eta - t0 - lw).abs() <= 60) && code(&early) == Some(6009) && reason(&pre) == Some(12) && code(&nobook) == Some(6028) && applied.ok && in_book == Some((0, 1)) && waiting_dest(run, &o).is_none();
    run.check(&format!("D2 apply: after the wait ({lw} s) anyone applies it; the payer is a known SOL destination at once"), ok, format!("propose ok {} / eta - now {:?} / early error {:?} / payment while waiting reason {:?} / without book error {:?} / apply ok {} / book entry (time, kind) {:?}", p2.ok, w.map(|(_, e)| e - t0), code(&early), reason(&pre), code(&nobook), applied.ok, in_book));

    // pay the registered destination, small and (with the proof) large
    let b0 = run.balance(&payer);
    let small = pay(&mut c, run, &payer, 50 * MSOL, false, "0.05 SOL to the registered payer");
    let big = if has_ed { Some(pay(&mut c, run, &payer, 250 * MSOL, true, "0.25 SOL to the registered payer with the attester proof")) } else { None };
    let other = Keypair::new().pubkey();
    let refused = pay(&mut c, run, &other, MSOL, false, "0.001 SOL to an unregistered address");
    let b1 = run.balance(&payer);
    let mut ok = landed(&small) && reason(&refused) == Some(12) && run.balance(&other) == 0;
    let mut detail = format!("0.05 SOL landed {} / unregistered 0.001 SOL reason {:?}", landed(&small), reason(&refused));
    if let Some(s) = &big {
        ok &= landed(s);
        detail += &format!(" / 0.25 SOL with proof landed {}", landed(s));
    } else {
        run.note("D2: 로컬 LiteSVM에는 Ed25519 사전 컴파일이 없어 증명을 붙인 0.25 SOL 지급은 devnet에서만 판정한다".into());
    }
    detail += &format!(" / payer balance {b0} → {b1} lamports (fees of this run included)");
    run.check("D2 pay: the registered destination is paid (proof rules unchanged); an unregistered one is still refused", ok, detail);
}

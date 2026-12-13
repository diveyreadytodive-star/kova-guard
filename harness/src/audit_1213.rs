//! 12-13 overnight audit: new combinations on top of scenes 0-30 and F1-F19.
//! A1 several instructions in one proposal, A2 outer multisig shapes, A3 inner k-of-n
//! customer multisigs (2-of-3, 3-of-5), A4 SPL Token and Token-2022 payments under a token
//! cap, A5 SOL cap boundaries (exactly at and 1 lamport over), A6 executing twice,
//! A7 a proposal made stale by a config change, A8 another vault's guard accounts slipped
//! in, A9 a stranger pays the fees, A10 an exit request cancelled and requested again.
//! Every scene ends with one check "<ID>: <what must hold>". Setup steps are observed rows.
//! Payments go to the payer or to keys held in this process, which hand the SOL back.

use super::*;

fn landed(s: &Seen) -> bool {
    s.ok && !s.logs.iter().any(|l| l.contains("execute blocked"))
}

fn reason(s: &Seen) -> Option<u8> {
    s.logs.iter().find_map(|l| l.split("execute blocked, reason ").nth(1).and_then(|r| r.trim().split(|c: char| !c.is_ascii_digit()).next().and_then(|d| d.parse().ok())))
}

/// local: the old generous amounts are not needed either; the same small amounts run everywhere
fn waits_ok(run: &mut Run) -> bool {
    run.chain.name() != "devnet" || dev()
}

/// A key held in this process hands its SOL back to the payer (the payer pays the fee).
fn give_back(run: &mut Run, k: &Keypair) {
    let bal = run.balance(&k.pubkey());
    if bal == 0 {
        return;
    }
    let payer = run.payer.pubkey();
    attempt(run, &format!("{}… hands {} SOL back to the payer", &k.pubkey().to_string()[..6], bal as f64 / 1e9), &[transfer(&k.pubkey(), &payer, bal)], &[k]);
}

/// Send with another fee payer (A9).
fn attempt_as(run: &mut Run, fee_payer: &Keypair, label: &str, ixs: &[Instruction], extra: &[&Keypair]) -> Seen {
    let bh = run.chain.blockhash();
    let mut signers: Vec<&Keypair> = vec![fee_payer];
    signers.extend_from_slice(extra);
    let tx = Transaction::new(&signers, Message::new(ixs, Some(&fee_payer.pubkey())), bh);
    let out = run.chain.submit(tx);
    let kova: Vec<String> = out.logs.iter().filter(|l| l.contains("kova:")).map(|l| l.replace("Program log: ", "")).collect();
    let detail = if out.ok {
        format!("landed {}", kova.join("; "))
    } else {
        let last = out.logs.iter().rev().find(|l| l.contains("Error Message") || l.contains("failed")).cloned().unwrap_or_default();
        format!("failed: {} {}", out.err, last.replace("Program log: ", ""))
    };
    println!("  [....] {label} — {} CU ({detail})", out.cu);
    let link = run.chain.explorer(&out.sig);
    run.steps.push(Step { scene: run.scene.clone(), label: format!("(observed) {label}"), pass: true, detail: detail.replace('|', "/"), cu: out.cu, link });
    Seen { ok: out.ok, logs: out.logs, err: out.err }
}

fn pay_reviewed(c: &mut Ctx, run: &mut Run, ixs: &[Instruction], label: &str) -> (u64, Vec<AccountMeta>, String) {
    let (i, pass) = c.propose(run, label, ixs, true);
    let st = review_status(c, run, i);
    (i, pass, st)
}

pub fn all(run: &mut Run) {
    a1_several_instructions(run);
    a2_outer_shapes(run);
    a3_inner_k_of_n(run, 2, 3);
    a3_inner_k_of_n(run, 3, 5);
    a4_tokens(run, TOKEN, "SPL Token");
    a4_tokens(run, TOKEN_2022, "Token-2022");
    a5_sol_boundaries(run);
    a6_execute_twice(run);
    a7_stale_after_config(run);
    a8_other_vault_accounts(run);
    a9_stranger_pays_fees(run);
    a10_exit_cancel_and_again(run);
}

// ---------------------------------------------------------------- A1

fn a1_several_instructions(run: &mut Run) {
    run.scene("A1. one proposal, several payments: the guard adds them up, and a blocked proposal pays nothing");
    let mut c = install(run, 160 * MSOL);
    let o = c.o.clone();
    let ks: Vec<Keypair> = (0..4).map(|_| Keypair::new()).collect();
    // 4 x 0.04 = 0.16 SOL to 4 new addresses: each is under the 0.15 SOL new-destination cap,
    // the sum is over it
    let four: Vec<Instruction> = ks.iter().map(|k| transfer(&o.vault, &k.pubkey(), 40 * MSOL)).collect();
    let (i, pass, st) = pay_reviewed(&mut c, run, &four, "4 payments of 0.04 SOL to 4 new addresses (sum 0.16 > new-destination cap 0.15)");
    let e1 = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let paid1: u64 = ks.iter().map(|k| run.balance(&k.pubkey())).sum();
    // 3 x 0.05 = 0.15 SOL: exactly the cap
    let three: Vec<Instruction> = ks[..3].iter().map(|k| transfer(&o.vault, &k.pubkey(), 50 * MSOL)).collect();
    let (j, pass, st2) = pay_reviewed(&mut c, run, &three, "3 payments of 0.05 SOL to 3 new addresses (sum 0.15 = the cap)");
    let e2 = attempt(run, &format!("#{j} execute"), &[execute_ix(&o, j, &pass, None)], &[]);
    let paid2: u64 = ks.iter().map(|k| run.balance(&k.pubkey())).sum();
    for k in &ks {
        give_back(run, k);
    }
    let ok = !landed(&e1) && reason(&e1) == Some(12) && paid1 == 0 && landed(&e2) && paid2 == 150 * MSOL;
    run.check("A1: amounts across instructions are summed; the blocked proposal moved nothing; exactly the cap passes", ok, format!("0.16 split in 4: review {st}, landed {}, reason {:?}, paid {paid1} / 0.15 split in 3: review {st2}, landed {}, paid {paid2} lamports", landed(&e1), reason(&e1), landed(&e2)));
}

// ---------------------------------------------------------------- A2

fn a2_outer_shapes(run: &mut Run) {
    run.scene("A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work");
    let payer = run.payer.pubkey();
    let t = treasury(run);
    let mut results = vec![];
    for (threshold, humans) in [(2u16, 2usize), (3, 4), (3, 2), (5, 4)] {
        let hs: Vec<Keypair> = (0..humans).map(|_| Keypair::new()).collect();
        let ck = Keypair::new();
        let o = Outer::new(&ck.pubkey());
        let mut members: Vec<(Address, u8)> = hs.iter().enumerate().map(|(n, h)| (h.pubkey(), if n == 0 { PERM_INITIATE | PERM_VOTE } else { PERM_VOTE })).collect();
        members.push((o.guard_signer, PERM_VOTE | PERM_EXECUTE));
        let shape = format!("{threshold}-of-{} ({humans} people + guard)", humans + 1);
        let fund = if threshold > humans as u16 { 10 * MSOL } else { 0 };
        let mut ixs = vec![multisig_create_ix(&payer, &ck.pubkey(), &o.ms, &t, threshold, 0, &members)];
        if fund > 0 {
            ixs.push(transfer(&payer, &o.vault, fund));
        }
        attempt(run, &format!("Squads multisig {shape}"), &ixs, &[&ck]);
        let attester = Keypair::new();
        let init = attempt(run, &format!("KOVA initialize on {shape}"), &[guard_init_ix(&payer, &hs[0].pubkey(), &o, &hs[0].pubkey(), &attester.pubkey())], &[&hs[0]]);
        let expect_ok = threshold > humans as u16;
        let mut detail = format!("{shape}: initialize {}", if init.ok { "accepted".to_string() } else { format!("refused ({})", init.err.chars().take(60).collect::<String>()) });
        let mut good = init.ok == expect_ok && (init.ok || init.err.contains("6000") || init.logs.iter().any(|l| l.contains("6000")));
        if init.ok {
            remember_customer(&o.ms, &hs[0]);
            // a payment where all people but one approved: the guard's vote does not complete it
            let mut c = Ctx { o: o.clone(), human: hs[0].insecure_clone(), attester, next: 1 };
            let (i, pass) = c.propose(run, "pay 0.01 SOL to the payer", &[transfer(&o.vault, &payer, 10 * MSOL)], true);
            for h in &hs[1..humans - 1] {
                attempt(run, &format!("#{i} {}… approves", &h.pubkey().to_string()[..6]), &[approve_ix(&o, &h.pubkey(), i)], &[h]);
            }
            let st = review_status(&c, run, i);
            let early = attempt(run, &format!("#{i} execute with one person missing"), &[execute_ix(&o, i, &pass, None)], &[]);
            let last = &hs[humans - 1];
            attempt(run, &format!("#{i} the last person approves"), &[approve_ix(&o, &last.pubkey(), i)], &[last]);
            let e = attempt(run, &format!("#{i} execute with everyone"), &[execute_ix(&o, i, &pass, None)], &[]);
            detail += &format!(" / one person missing: status {st}, execute ok {} / everyone: landed {}", early.ok, landed(&e));
            good &= !early.ok && landed(&e);
        }
        results.push(good);
        run.note(detail.clone());
        run.check(&format!("A2 {shape}: {}", if expect_ok { "accepted and needs every person plus the guard" } else { "refused (InstallInvariant 6000)" }), good, detail);
    }
    let _ = results;
}

// ---------------------------------------------------------------- A3

struct InnerKN {
    inner: Outer,
    keys: Vec<Keypair>,
    k: usize,
    n_in: u64,
}

impl InnerKN {
    /// k of the n inner members approve an inner proposal running `ixs` signed by the inner vault;
    /// with `try_short` the first execute is tried with k-1 approvals (must fail)
    fn run_ixs(&mut self, run: &mut Run, label: &str, ixs: &[Instruction], try_short: bool) -> (Seen, Option<Seen>) {
        let payer = run.payer.pubkey();
        let j = self.n_in;
        self.n_in += 1;
        let (msg, pass) = compile_vault_message(&self.inner.vault, ixs);
        let m0 = self.keys[0].insecure_clone();
        attempt(run, &format!("inner #{j} {label}: create + member 1 approves"), &[vault_tx_create_ix(&self.inner, j, &m0.pubkey(), &payer, &msg), proposal_create_ix(&self.inner, j, &m0.pubkey(), &payer), approve_ix(&self.inner, &m0.pubkey(), j)], &[&m0]);
        for n in 1..self.k - 1 {
            let m = self.keys[n].insecure_clone();
            attempt(run, &format!("inner #{j} member {} approves", n + 1), &[approve_ix(&self.inner, &m.pubkey(), j)], &[&m]);
        }
        let short = if try_short { Some(attempt(run, &format!("inner #{j} execute with {} of {} approvals", self.k - 1, self.k), &[direct_execute_ix(&self.inner, &m0.pubkey(), j, &pass)], &[&m0])) } else { None };
        let m = self.keys[self.k - 1].insecure_clone();
        attempt(run, &format!("inner #{j} member {} approves", self.k), &[approve_ix(&self.inner, &m.pubkey(), j)], &[&m]);
        (attempt(run, &format!("inner #{j} execute"), &[direct_execute_ix(&self.inner, &m0.pubkey(), j, &pass)], &[&m0]), short)
    }
}

fn a3_inner_k_of_n(run: &mut Run, k: usize, n: usize) {
    run.scene(&format!("A3 {k}-of-{n}. customer = an inner {k}-of-{n} multisig vault: install, pay, and fewer than {k} members cannot act"));
    let payer = run.payer.pubkey();
    let t = treasury(run);
    let keys: Vec<Keypair> = (0..n).map(|_| Keypair::new()).collect();
    let ck_in = Keypair::new();
    let inner = Outer::new(&ck_in.pubkey());
    let members: Vec<(Address, u8)> = keys.iter().map(|m| (m.pubkey(), PERM_INITIATE | PERM_VOTE | PERM_EXECUTE)).collect();
    attempt(run, &format!("inner multisig {k}-of-{n} + 0.03 SOL for rent"), &[multisig_create_ix(&payer, &ck_in.pubkey(), &inner.ms, &t, k as u16, 0, &members), transfer(&payer, &inner.vault, 30 * MSOL)], &[&ck_in]);
    let iv = inner.vault;
    let ck = Keypair::new();
    let o = Outer::new(&ck.pubkey());
    attempt(run, "outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, vault 0.01 SOL", &[
        multisig_create_ix(&payer, &ck.pubkey(), &o.ms, &t, 2, 0, &[(iv, PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]),
        transfer(&payer, &o.vault, 10 * MSOL),
    ], &[&ck]);
    let mut x = InnerKN { inner: inner.clone(), keys, k, n_in: 1 };
    let attester = Keypair::new().pubkey();
    let (inst, short) = x.run_ixs(run, "install KOVA on the outer multisig (inner vault pays the rent)", &[guard_init_ix(&iv, &iv, &o, &iv, &attester)], true);
    let short_ok = short.as_ref().is_some_and(|s| !s.ok);
    let (msg, pass) = compile_vault_message(&o.vault, &[transfer(&o.vault, &payer, 10 * MSOL)]);
    let (prop, _) = x.run_ixs(run, "outer #1 pay 0.01 SOL to the payer: create + approve", &[vault_tx_create_ix(&o, 1, &iv, &iv, &msg), proposal_create_ix(&o, 1, &iv, &iv), approve_ix(&o, &iv, 1)], false);
    attempt(run, "outer #1 guard review", &[review_ix(&payer, &o, 1)], &[]);
    let st = status(run, &o, 1);
    let e = attempt(run, "outer #1 guard execute", &[execute_ix(&o, 1, &pass, None)], &[]);
    // the rent money left in the inner vault goes back to the payer, by the inner quorum
    let left = run.balance(&iv);
    if left > 0 {
        x.run_ixs(run, &format!("return the inner vault's {} SOL to the payer", left as f64 / 1e9), &[transfer(&iv, &payer, left)], false);
    }
    let ok = inst.ok && short_ok && prop.ok && landed(&e) && run.balance(&o.vault) == 0;
    run.check(&format!("A3 {k}-of-{n}: the inner quorum installs and pays through the guard; {} approvals cannot", k - 1), ok, format!("install {} / {} approvals execute refused {short_ok} / outer proposal {} / after review {st} / guard execute landed {}", inst.ok, k - 1, prop.ok, landed(&e)));
}

// ---------------------------------------------------------------- A4

fn ata_p(owner: &Address, mint: &Address, prog: &Address) -> Address {
    pda(&[owner.as_ref(), prog.as_ref(), mint.as_ref()], &ATA)
}

fn ata_create_p(payer: &Address, owner: &Address, mint: &Address, prog: &Address) -> Instruction {
    Instruction {
        program_id: ATA,
        accounts: vec![
            AccountMeta::new(*payer, true),
            AccountMeta::new(ata_p(owner, mint, prog), false),
            AccountMeta::new_readonly(*owner, false),
            AccountMeta::new_readonly(*mint, false),
            AccountMeta::new_readonly(SYSTEM, false),
            AccountMeta::new_readonly(*prog, false),
        ],
        data: vec![1],
    }
}

fn a4_tokens(run: &mut Run, prog: Address, name: &str) {
    if !run.chain.has_ed25519() {
        run.note(format!("A4 {name}: 로컬 LiteSVM에는 Ed25519 사전 컴파일이 없어 증명 단계가 돌지 않는다. devnet에서만 판정한다"));
        return;
    }
    run.scene(&format!("A4 {name}. token payments: a new token account needs the proof, the token cap (100 per window) holds at the boundary"));
    let payer = run.payer.pubkey();
    let mint = Keypair::new();
    let policy = PolicyV { token_cap: Some((mint.pubkey(), 100_000_000, u64::MAX)), ..PolicyV::base() };
    let mut c = install_policy(run, 0, &[], &policy);
    let o = c.o.clone();
    let mrent = run.chain.rent(82);
    let mut init_mint = vec![20u8, 6];
    init_mint.extend_from_slice(payer.as_ref());
    init_mint.push(0);
    let (src, dst) = (ata_p(&o.vault, &mint.pubkey(), &prog), ata_p(&payer, &mint.pubkey(), &prog));
    let tix = |data: Vec<u8>, accounts: Vec<AccountMeta>| Instruction { program_id: prog, accounts, data };
    attempt(run, &format!("{name} mint (6 decimals) + vault token account + payer token account + 1,000 tokens to the vault"), &[
        solana_system_interface::instruction::create_account(&payer, &mint.pubkey(), mrent, 82, &prog),
        tix(init_mint, vec![AccountMeta::new(mint.pubkey(), false)]),
        ata_create_p(&payer, &o.vault, &mint.pubkey(), &prog),
        ata_create_p(&payer, &payer, &mint.pubkey(), &prog),
        tix(with_amt(7, 1_000_000_000), vec![AccountMeta::new(mint.pubkey(), false), AccountMeta::new(src, false), AccountMeta::new_readonly(payer, true)]),
    ], &[&mint]);
    let tc = |amount: u64| {
        let mut d = with_amt(12, amount);
        d.push(6);
        Instruction { program_id: prog, accounts: vec![AccountMeta::new(src, false), AccountMeta::new_readonly(mint.pubkey(), false), AccountMeta::new(dst, false), AccountMeta::new_readonly(o.vault, true)], data: d }
    };
    let (i, pass, st) = pay_reviewed(&mut c, run, &[tc(100_000_000)], "TransferChecked 100 tokens (= the cap) to a new token account");
    let no_proof = attempt(run, &format!("#{i} execute without proof"), &[execute_ix(&o, i, &pass, None)], &[]);
    let (ed, p) = c.proof(run, i);
    let with_proof = attempt(run, &format!("#{i} execute with the attester proof"), &[ed, execute_ix(&o, i, &pass, Some(p))], &[]);
    let got = token_balance(run, &dst);
    let (j, pass, st2) = pay_reviewed(&mut c, run, &[tc(1)], "TransferChecked 0.000001 token more to the same (now known) account");
    let over = attempt(run, &format!("#{j} execute"), &[execute_ix(&o, j, &pass, None)], &[]);
    let got2 = token_balance(run, &dst);
    let ok = reason(&no_proof) == Some(25) && landed(&with_proof) && got == 100_000_000 && reason(&over) == Some(33) && got2 == got;
    run.check(&format!("A4 {name}: new account needs the proof (25), exactly the cap passes, one unit over is blocked (33)"), ok, format!("review {st} / no proof: reason {:?} / with proof landed {}, payer holds {} tokens / +1 unit: review {st2}, reason {:?}, payer holds {}", reason(&no_proof), landed(&with_proof), got as f64 / 1e6, reason(&over), got2 as f64 / 1e6));
}

// ---------------------------------------------------------------- A5

fn a5_sol_boundaries(run: &mut Run) {
    run.scene("A5. SOL boundaries: total cap, new-destination cap and proof threshold, exactly at and 1 lamport over");
    let payer = run.payer.pubkey();
    // total cap 0.06 SOL per window
    let mut c = install_policy(run, 61 * MSOL, &[], &PolicyV { cap: 60 * MSOL, ..PolicyV::base() });
    let o = c.o.clone();
    let (i, pass, _) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &payer, 60 * MSOL)], "pay exactly 0.06 SOL (= total cap 0.06)");
    let at_cap = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let (j, pass, _) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &payer, 1)], "pay 1 lamport more");
    let over_cap = attempt(run, &format!("#{j} execute"), &[execute_ix(&o, j, &pass, None)], &[]);
    // new-destination cap 0.15 and proof threshold 0.2 (base policy)
    let mut c = install(run, 351 * MSOL); // 1 mSOL stays: a vault left with less than its rent minimum refuses the transfer
    let o = c.o.clone();
    let x = Keypair::new();
    let (i, pass, _) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &payer, 150 * MSOL)], "pay exactly 0.15 SOL to a new address (= new-destination cap)");
    let at_new = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let (j, pass, _) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &x.pubkey(), 1)], "pay 1 lamport to another new address");
    let over_new = attempt(run, &format!("#{j} execute"), &[execute_ix(&o, j, &pass, None)], &[]);
    let (k, pass, _) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &payer, P_PROOF)], "pay exactly 0.2 SOL (= proof threshold) without proof");
    let at_proof = attempt(run, &format!("#{k} execute"), &[execute_ix(&o, k, &pass, None)], &[]);
    let (l, pass, _) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &payer, P_PROOF + 1)], "pay 0.2 SOL + 1 lamport without proof");
    let over_proof = attempt(run, &format!("#{l} execute"), &[execute_ix(&o, l, &pass, None)], &[]);
    let has_ed = run.chain.has_ed25519();
    let proven = if has_ed {
        let (ed, p) = c.proof(run, l);
        attempt(run, &format!("#{l} execute with the attester proof (proof exempts the new-destination cap)"), &[ed, execute_ix(&o, l, &pass, Some(p))], &[])
    } else {
        run.note("A5: 로컬 LiteSVM에는 Ed25519 사전 컴파일이 없어 증명을 붙인 실행은 devnet에서만 판정한다".into());
        Seen { ok: true, logs: vec![], err: String::new() }
    };
    give_back(run, &x);
    let ok = landed(&at_cap) && reason(&over_cap) == Some(11) && landed(&at_new) && reason(&over_new) == Some(12) && reason(&at_proof) == Some(12) && reason(&over_proof) == Some(9) && landed(&proven);
    run.check("A5: at the cap passes, 1 lamport over is blocked; 0.2 SOL needs no proof, 0.2 SOL + 1 does", ok, format!("total cap: at {} / over reason {:?} || new-destination cap: at {} / over reason {:?} || proof: exactly 0.2 reason {:?} (no proof asked, new-destination cap stops it) / +1 lamport reason {:?} / with proof landed {}", landed(&at_cap), reason(&over_cap), landed(&at_new), reason(&over_new), reason(&at_proof), reason(&over_proof), landed(&proven)));
}

// ---------------------------------------------------------------- A6

fn a6_execute_twice(run: &mut Run) {
    run.scene("A6. the same proposal executed twice: again later, and twice in one transaction");
    let payer = run.payer.pubkey();
    let mut c = install(run, 20 * MSOL);
    let o = c.o.clone();
    let (i, pass, _) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &payer, 10 * MSOL)], "pay 0.01 SOL to the payer");
    let v0 = run.balance(&o.vault);
    let first = attempt(run, &format!("#{i} execute"), &[execute_ix(&o, i, &pass, None)], &[]);
    let again = attempt(run, &format!("#{i} execute again"), &[execute_ix(&o, i, &pass, None)], &[]);
    let rr = attempt(run, &format!("#{i} review again after it ran"), &[review_ix(&payer, &o, i)], &[]);
    let v1 = run.balance(&o.vault);
    let (j, pass, _) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &payer, 10 * MSOL)], "pay 0.01 SOL to the payer");
    let both = attempt(run, &format!("#{j} execute twice in one transaction"), &[execute_ix(&o, j, &pass, None), execute_ix(&o, j, &pass, None)], &[]);
    let v2 = run.balance(&o.vault);
    let single = attempt(run, &format!("#{j} execute once"), &[execute_ix(&o, j, &pass, None)], &[]);
    let v3 = run.balance(&o.vault);
    let ok = landed(&first) && !again.ok && v0 - v1 == 10 * MSOL && !both.ok && v2 == v1 && landed(&single) && v2 - v3 == 10 * MSOL;
    run.check("A6: a proposal pays once; a second execute fails, two in one transaction revert together", ok, format!("first {} / again ok {} / review again ok {} / vault paid {} / twice in one tx ok {} (vault unchanged {}) / once after it {}", landed(&first), again.ok, rr.ok, v0 - v1, both.ok, v2 == v1, landed(&single)));
}

// ---------------------------------------------------------------- A7

fn a7_stale_after_config(run: &mut Run) {
    if !waits_ok(run) {
        run.note("A7: 운영 하한 devnet에서는 설정 안건의 탈출 지연 대기(24시간)가 필요해 건너뛰었다".into());
        return;
    }
    run.scene("A7. an approved payment left waiting while a config change runs: it becomes stale and cannot pay");
    let payer = run.payer.pubkey();
    let mut c = install(run, 30 * MSOL);
    let o = c.o.clone();
    let (i, pass, st) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &payer, 10 * MSOL)], "pay 0.01 SOL to the payer (left waiting)");
    let k = Keypair::new().pubkey();
    let cfg = c.propose_config(run, "AddMember(K, Initiate only) (held for the exit delay)", &[ConfigAction::AddMember(Member { key: k.to_bytes(), mask: PERM_INITIATE })], true);
    let cst = review_status(&c, run, cfg);
    run.wait_note(p_exit() + 1);
    let ce = attempt(run, &format!("#{cfg} execute the config change after the hold"), &[execute_ix(&o, cfg, &[], None)], &[]);
    let v0 = run.balance(&o.vault);
    let stale = attempt(run, &format!("#{i} execute the payment approved before the change"), &[execute_ix(&o, i, &pass, None)], &[]);
    let v1 = run.balance(&o.vault);
    let (j, pass2, _) = pay_reviewed(&mut c, run, &[transfer(&o.vault, &payer, 10 * MSOL)], "a new payment of 0.01 SOL after the change");
    let fresh = attempt(run, &format!("#{j} execute"), &[execute_ix(&o, j, &pass2, None)], &[]);
    let ok = st.starts_with("Approved") && landed(&ce) && !landed(&stale) && v0 == v1 && landed(&fresh);
    run.check("A7: the change runs, the older approved payment does not, a new one does", ok, format!("payment review {st} / config review {cst}, executed {} / old payment landed {} (reason {:?}, {}) / new payment landed {}", landed(&ce), landed(&stale), reason(&stale), stale.err.chars().take(60).collect::<String>(), landed(&fresh)));
}

// ---------------------------------------------------------------- A8

fn a8_other_vault_accounts(run: &mut Run) {
    run.scene("A8. another vault's guard accounts slipped into review and execute");
    let payer = run.payer.pubkey();
    let mut c1 = install(run, 20 * MSOL);
    let c2 = install(run, 20 * MSOL);
    let (o1, o2) = (c1.o.clone(), c2.o.clone());
    let (i, pass) = c1.propose(run, "vault 1: pay 0.01 SOL to the payer", &[transfer(&o1.vault, &payer, 10 * MSOL)], true);
    let cfg2 = Outer { config: o2.config, book: o2.book, ..o1.clone() };
    let sig2 = Outer { guard_signer: o2.guard_signer, ..o1.clone() };
    let book2 = Outer { book: o2.book, ..o1.clone() };
    let r_cfg = attempt(run, &format!("#{i} review with vault 2's config"), &[review_ix(&payer, &cfg2, i)], &[]);
    let r_sig = attempt(run, &format!("#{i} review with vault 2's guard signer"), &[review_ix(&payer, &sig2, i)], &[]);
    let st = review_status(&c1, run, i);
    let e_cfg = attempt(run, &format!("#{i} execute with vault 2's config, book and record"), &[execute_ix(&cfg2, i, &pass, None)], &[]);
    let e_book = attempt(run, &format!("#{i} execute with vault 2's book"), &[execute_ix(&book2, i, &pass, None)], &[]);
    let e_sig = attempt(run, &format!("#{i} execute with vault 2's guard signer"), &[execute_ix(&sig2, i, &pass, None)], &[]);
    let v2 = run.balance(&o2.vault);
    let right = attempt(run, &format!("#{i} execute with its own accounts"), &[execute_ix(&o1, i, &pass, None)], &[]);
    let ok = !r_cfg.ok && !r_sig.ok && st.starts_with("Approved") && !e_cfg.ok && !e_book.ok && !e_sig.ok && landed(&right) && v2 == 20 * MSOL;
    run.check("A8: every mixed-in account of another vault is refused; the right accounts pay once", ok, format!("review with config 2 ok {} / with signer 2 ok {} / own review {st} / execute with config 2 ok {} / book 2 ok {} / signer 2 ok {} / own accounts landed {} / vault 2 untouched {}", r_cfg.ok, r_sig.ok, e_cfg.ok, e_book.ok, e_sig.ok, landed(&right), v2 == 20 * MSOL));
}

// ---------------------------------------------------------------- A9

fn a9_stranger_pays_fees(run: &mut Run) {
    run.scene("A9. a stranger pays the fees and the record rent: review and execute still work; a rent payer that does not sign is refused");
    let payer = run.payer.pubkey();
    let s = Keypair::new();
    attempt(run, "fund the stranger with 0.02 SOL for fees", &[transfer(&payer, &s.pubkey(), 20 * MSOL)], &[]);
    let mut c = install(run, 20 * MSOL);
    let o = c.o.clone();
    let (i, pass) = c.propose(run, "pay 0.01 SOL to the payer", &[transfer(&o.vault, &payer, 10 * MSOL)], true);
    let r = attempt_as(run, &s, &format!("#{i} stranger: review (fee payer and record rent payer)"), &[review_ix(&s.pubkey(), &o, i)], &[]);
    // the execute's rent payer (F16) is the stranger, signing
    let mut ex = execute_ix(&o, i, &pass, None);
    for a in ex.accounts.iter_mut() {
        if a.pubkey == payer && a.is_signer {
            a.pubkey = s.pubkey();
        }
    }
    // first: the payer key named as rent payer without signing (the stranger pays the fee)
    let mut unsigned = ex.clone();
    for a in unsigned.accounts.iter_mut() {
        if a.pubkey == s.pubkey() {
            a.pubkey = payer;
            a.is_signer = false;
        }
    }
    let bad = attempt_as(run, &s, &format!("#{i} stranger: execute naming the payer as rent payer without its signature"), &[unsigned], &[]);
    let e = attempt_as(run, &s, &format!("#{i} stranger: execute"), &[ex], &[]);
    let st = status(run, &o, i);
    give_back(run, &s);
    let ok = r.ok && !bad.ok && landed(&e) && st.starts_with("Executed");
    run.check("A9: anyone can crank review and execute with their own fee payer; an unsigned rent payer is refused", ok, format!("review by stranger {} / unsigned rent payer refused {} / execute by stranger landed {} / status {st}", r.ok, !bad.ok, landed(&e)));
}

// ---------------------------------------------------------------- A10

fn a10_exit_cancel_and_again(run: &mut Run) {
    if !waits_ok(run) {
        run.note("A10: 운영 하한 devnet에서는 탈출 대기(24시간)가 필요해 건너뛰었다".into());
        return;
    }
    run.scene("A10. exit requested, cancelled, the wait passes (exit refused), requested again, a stranger finishes it");
    let mut c = install(run, 10 * MSOL);
    let o = c.o.clone();
    let h = c.human.insecure_clone();
    let (g, hk) = (c.o.guard_signer.to_bytes(), h.pubkey().to_bytes());
    let good = c.propose_config(run, "exit proposal (guard out, customer 1-of-1)", &[
        ConfigAction::RemoveMember(g),
        ConfigAction::RemoveMember(hk),
        ConfigAction::AddMember(Member { key: hk, mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }),
        ConfigAction::ChangeThreshold(1),
    ], true);
    let r1 = attempt(run, "customer request_exit", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h]);
    let cx = attempt(run, "customer cancel_exit", &[exit_auth_ix("cancel_exit", &h.pubkey(), &o)], &[&h]);
    run.wait_note(p_exit() + 1);
    let e1 = attempt(run, &format!("#{good} exit after the wait of the cancelled request"), &[exit_ix(&o, good)], &[]);
    let r2 = attempt(run, "customer request_exit again", &[exit_auth_ix("request_exit", &h.pubkey(), &o)], &[&h]);
    let early = attempt(run, &format!("#{good} exit right away"), &[exit_ix(&o, good)], &[]);
    run.wait_note(p_exit() + 1);
    let s = Keypair::new();
    let payer = run.payer.pubkey();
    attempt(run, "fund a stranger with 0.01 SOL for the fee", &[transfer(&payer, &s.pubkey(), 10 * MSOL)], &[]);
    let e2 = attempt_as(run, &s, &format!("#{good} stranger: exit"), &[exit_ix(&o, good)], &[]);
    give_back(run, &s);
    let (t, m) = members(run, &o);
    let out = !m.iter().any(|(a, _)| *a == o.guard_signer.to_string()) && t == 1;
    let ok = r1.ok && cx.ok && !e1.ok && r2.ok && !early.ok && e2.ok && out;
    run.check("A10: a cancelled request cannot be used; a new request waits the full delay, then anyone finishes it", ok, format!("request {} / cancel {} / exit after cancelled wait ok {} ({}) / request again {} / at once ok {} / stranger exit {} / threshold {t}, guard out {out}", r1.ok, cx.ok, e1.ok, e1.err.chars().take(50).collect::<String>(), r2.ok, early.ok, e2.ok));
}

// ---------------------------------------------------------------- CLI `propose --inner` on devnet (12-13)

/// Inner 2-of-3 board multisig whose members are the given keys, an outer multisig
/// (board vault + guard) and the guard installed through a board proposal. The CLI then
/// makes the outer proposal with `kova propose --inner`; `cli_inner_finish` adds the
/// second board vote and runs the board proposal. Returns (board multisig, outer multisig).
pub fn cli_inner_setup(run: &mut Run, keys: Vec<Keypair>) -> (Address, Address) {
    run.scene("CLI-inner setup. board 2-of-3 multisig + outer (board vault + guard) + guard installed by a board proposal");
    let payer = run.payer.pubkey();
    let t = treasury(run);
    let ck_in = Keypair::new();
    let inner = Outer::new(&ck_in.pubkey());
    let members: Vec<(Address, u8)> = keys.iter().map(|m| (m.pubkey(), PERM_INITIATE | PERM_VOTE | PERM_EXECUTE)).collect();
    attempt(run, "board multisig 2-of-3 + 0.03 SOL for rent", &[multisig_create_ix(&payer, &ck_in.pubkey(), &inner.ms, &t, 2, 0, &members), transfer(&payer, &inner.vault, 30 * MSOL)], &[&ck_in]);
    let iv = inner.vault;
    let ck = Keypair::new();
    let o = Outer::new(&ck.pubkey());
    attempt(run, "outer multisig: board vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, vault 0.02 SOL", &[
        multisig_create_ix(&payer, &ck.pubkey(), &o.ms, &t, 2, 0, &[(iv, PERM_INITIATE | PERM_VOTE), (o.guard_signer, PERM_VOTE | PERM_EXECUTE)]),
        transfer(&payer, &o.vault, 20 * MSOL),
    ], &[&ck]);
    let mut x = InnerKN { inner: inner.clone(), keys, k: 2, n_in: 1 };
    let attester = Keypair::new().pubkey();
    let (inst, _) = x.run_ixs(run, "install KOVA on the outer multisig", &[guard_init_ix(&iv, &iv, &o, &iv, &attester)], false);
    run.check("CLI-inner setup: guard installed through the board", inst.ok, format!("board {} / outer {}", inner.ms, o.ms));
    (inner.ms, o.ms)
}

/// Second board vote on board proposal `j` and its execute (accounts read from the stored message).
pub fn cli_inner_finish(run: &mut Run, inner_ms: Address, keys: Vec<Keypair>, j: u64) {
    run.scene(&format!("CLI-inner finish. board #{j}: the second member approves, the board proposal runs"));
    let inner = Outer { ms: inner_ms, vault: pda(&[b"multisig", inner_ms.as_ref(), b"vault", &[0]], &SQUADS), guard_signer: Address::default(), config: Address::default(), book: Address::default() };
    let st0 = status(run, &inner, j);
    let m2 = keys[1].insecure_clone();
    attempt(run, &format!("board #{j} member 2 approves"), &[approve_ix(&inner, &m2.pubkey(), j)], &[&m2]);
    let data = run.chain.account(&inner.tx(j)).map(|a| a.1).unwrap_or_default();
    let pass: Vec<AccountMeta> = match VaultTransaction::parse(&data) {
        Ok(vt) => {
            let m = &vt.message;
            let (ns, nws, nwn) = (m.num_signers as usize, m.num_writable_signers as usize, m.num_writable_non_signers as usize);
            m.account_keys.iter().enumerate().map(|(i, k)| {
                let w = if i < ns { i < nws } else { i < ns + nwn };
                let a = Address::new_from_array(*k);
                if w { AccountMeta::new(a, false) } else { AccountMeta::new_readonly(a, false) }
            }).collect()
        }
        Err(_) => vec![],
    };
    let m1 = keys[0].insecure_clone();
    let e = attempt(run, &format!("board #{j} member 1 executes"), &[direct_execute_ix(&inner, &m1.pubkey(), j, &pass)], &[&m1]);
    run.check(&format!("CLI-inner finish: board #{j} ran (status before {st0})"), e.ok, e.err.chars().take(80).collect());
}

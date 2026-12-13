//! KOVA Guard v0.2 — structure B (docs/dev-spec-v0.2.md §2):
//! outer Squads v4 multisig 2-of-2 = {customer multisig vault, guard PDA}; the guard PDA is
//! the ONLY member with Execute permission. So every execution passes `execute` below,
//! which re-checks the proposal at execution time. KOVA holds no keys; assets stay in the
//! customer's Squads vault.
//!
//! Squads facts used (docs/research/04): vote = `Signer` + Vote permission; reject when
//! rejections >= voters - threshold + 1 (2-of-2 → 1); execute needs an Execute member;
//! Approved never expires. Reentrancy: a vault tx must not call this program (A→B→A).

use anchor_lang::compat::solana_instructions_sysvar::load_instruction_at_checked;
use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke_signed;
use kova_rules::{classify, config as rcfg, decide, proof, squads};

#[cfg(not(feature = "prod-id"))]
declare_id!("74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX"); // target/deploy/kova_guard-keypair.json (local only, gitignored)
// Second devnet program for the production-floor build (verification V4, 2026-12-03).
// Key: .keys/kova_guard_prod-keypair.json (local only, gitignored).
#[cfg(feature = "prod-id")]
declare_id!("AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ");
#[cfg(all(feature = "prod-id", feature = "dev"))]
compile_error!("the prod-id program carries production floors: do not combine `prod-id` with `dev`");

pub const SQUADS_ID: Pubkey = pubkey!("SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf");
pub const STAKE_ID: Pubkey = pubkey!("Stake11111111111111111111111111111111111111");
pub const LOADER_V3_ID: Pubkey = pubkey!("BPFLoaderUpgradeab1e11111111111111111111111");
pub const COMPUTE_BUDGET_ID: Pubkey = pubkey!("ComputeBudget111111111111111111111111111111");
pub const TOKEN_ID: Pubkey = pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
pub const TOKEN_2022_ID: Pubkey = pubkey!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
pub const ATA_ID: Pubkey = pubkey!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
pub const ED25519_ID: Pubkey = pubkey!("Ed25519SigVerify111111111111111111111111111");
pub const IX_SYSVAR_ID: Pubkey = pubkey!("Sysvar1nstructions1111111111111111111111111");
pub const ALT_ID: Pubkey = pubkey!("AddressLookupTab1e1111111111111111111111111");

pub const SEED_GUARD: &[u8] = b"guard";
pub const SEED_SIGNER: &[u8] = b"signer";
pub const SEED_REVIEW: &[u8] = b"review";
pub const SEED_ROTATION: &[u8] = b"rotation";
/// F7 (12-12): the execute-time book (known destinations, look-alike memory, outflow log)
pub const SEED_BOOK: &[u8] = b"book";
/// registered protocol entries (F2, 12-12: 4 -> 16, added after install with a wait)
pub const MAX_PROTOCOLS: usize = 16;
pub const TOKEN_CAP_LEN: usize = decide::TOKEN_CAP_LEN;
pub const LOG_LEN: usize = decide::LOG_LEN;
/// Identity of this guard and of its account layout (D5, 12-12). Logged by `initialize`, so
/// the binary carries it and `kova install` can check a program id before using it.
pub const GUARD_MARKER: &str = "KOVA-GUARD layout 3 (12-12)";
/// `propose_change` kinds (F2)
pub const CHANGE_AUTHORITY: u8 = 0;
pub const CHANGE_ATTESTER: u8 = 1;
pub const CHANGE_ADD_PROTOCOL: u8 = 2;
/// Address book (12-13): register one withdrawal destination. It waits like the other
/// changes and then becomes a known SOL destination in the book. With a new-destination cap
/// of 0 the vault pays only destinations it registered (or paid before).
pub const CHANGE_ADD_DEST: u8 = 3;
/// A waiting destination uses the single `pending_protocol` slot (no new field, the account
/// keeps its 2,129 bytes): `program` = the address, `disc` = PENDING_DEST_DISC,
/// `class` = PENDING_DEST_CLASS (not a protocol class, so a real entry never looks like it).
pub const PENDING_DEST_DISC: [u8; 8] = *b"KOVADEST";
pub const PENDING_DEST_CLASS: u8 = 255;
pub const SEEN_LEN: usize = 16;
/// destinations pushed out of `seen` whose wallet fingerprint is still kept (V1 M7(b), 12-03)
pub const GONE_LEN: usize = 48;
/// `seen_kind` bits: what was paid to a seen destination
pub const SEEN_SOL: u8 = 1;
pub const SEEN_TOKEN: u8 = 2;
/// longest allowed attester proof lifetime
pub const MAX_PROOF_TTL: i64 = 600;

/// Hard floors for this build. `--features dev` (development mode, short waits) is for
/// tests only; the binary then carries DEV_MARKER and logs it, so it cannot pass for a
/// production build (scripts/devnet.sh and the harness check for it).
#[cfg(not(feature = "dev"))]
pub const FLOORS: decide::Floors = decide::FLOORS;
#[cfg(feature = "dev")]
pub const FLOORS: decide::Floors = decide::DEV_FLOORS;
pub const DEV_MARKER: &str = "KOVA-DEV-BUILD: short waits (delay floor 10 s, exit floor 120 s), not for production";

fn log_build_mode() {
    #[cfg(feature = "dev")]
    msg!(DEV_MARKER);
}

#[program]
pub mod kova_guard {
    use super::*;

    /// Install on an outer multisig whose members already include the guard signer PDA
    /// (derivable in advance from the multisig address).
    pub fn initialize(ctx: Context<Initialize>, args: InitArgs) -> Result<()> {
        let ms = read_multisig(&ctx.accounts.multisig)?;
        let signer = ctx.accounts.guard_signer.key();
        if let Err(e) = rcfg::check_outer(&ms, &signer.to_bytes()) {
            msg!("install refused: {:?}", e);
            return err!(GuardError::InstallInvariant);
        }
        // H1 (V1 review 12-03): only the customer side may install. A stranger cannot pick
        // the policy authority and attester first. The customer is a Vote member other than
        // the guard; when that member is an inner Squads vault, install runs as its proposal.
        let customer = ctx.accounts.customer.key().to_bytes();
        let is_customer = customer != signer.to_bytes() && ms.member(&customer).is_some_and(|m| m.mask & squads::PERM_VOTE != 0);
        require!(is_customer, GuardError::NotCustomer);
        // M4 (V1 review 12-03): install only on a multisig that never ran a proposal. The guard
        // cannot list spending limits on-chain (their addresses come from arbitrary keys), and
        // one made before install would bypass it. With no proposal ever made, an autonomous
        // multisig had no config transaction to add one. The CLI check (S-SPEND) stays a
        // required install step for the rest (e.g. a limit added while it was controlled).
        require!(ms.transaction_index == 0, GuardError::NotFresh);
        // F4 (12-12): `exit` approves and executes in one instruction, which Squads refuses
        // while time_lock > 0. A guard installed on such a multisig could never be left.
        require!(ms.time_lock == 0, GuardError::TimeLockNotZero);
        msg!(GUARD_MARKER);
        log_build_mode();
        check_policy_data(&args.policy)?;
        require!(args.protocols.len() <= MAX_PROTOCOLS, GuardError::TooManyProtocols);

        let c = &mut ctx.accounts.config;
        c.multisig = ctx.accounts.multisig.key();
        c.policy_authority = args.policy_authority;
        c.attester = args.attester;
        c.bump = ctx.bumps.config;
        c.signer_bump = ctx.bumps.guard_signer;
        c.policy = args.policy;
        c.pending = None;
        c.book_bump = ctx.bumps.book;
        // the book starts zeroed (no destination seen, empty log)
        ctx.accounts.book.load_init()?;
        c.protocols = [ProtocolEntry::default(); MAX_PROTOCOLS];
        for (i, p) in args.protocols.iter().enumerate() {
            c.protocols[i] = *p;
        }
        c.protocol_count = args.protocols.len() as u8;
        c.record_seq = 0;
        c.record_hash = [0; 32];
        c.exit_ready_at = 0;
        c.exit_expires_at = 0;
        c.pending_authority = None;
        c.pending_attester = None;
        c.pending_protocol = None;
        c.payer = ctx.accounts.payer.key();
        c.exited = false;
        Ok(())
    }

    /// Vote on a Squads proposal. Permissionless: the outcome is fully determined by the
    /// on-chain proposal content and policy. Allow/Hold → approve, otherwise → reject
    /// (in 2-of-2 one reject = Rejected).
    pub fn review(ctx: Context<Review>, tx_index: u64) -> Result<()> {
        let a = &ctx.accounts;
        let ms = read_multisig(&a.multisig)?;
        let prop = read_proposal(&a.proposal)?;
        require!(prop.transaction_index == tx_index && prop.multisig == a.multisig.key().to_bytes(), GuardError::Mismatch);
        require!(matches!(prop.status, squads::ProposalStatus::Active(_)), GuardError::NotActive);

        let policy = a.config.policy.to_rules();
        let data = a.transaction.try_borrow_data()?;
        // Guard removal belongs to the exit path only (request + delay + `exit`). If review
        // voted on it, anyone could reject a valid exit proposal while it waits (HQ review,
        // 2026-12-01). So review casts no vote at all on such a proposal.
        if data.get(0..8) == Some(&squads::DISC_CONFIG_TX[..]) {
            if let Ok(ct) = squads::ConfigTransaction::parse(&data) {
                let g = a.guard_signer.key().to_bytes();
                if ct.actions.iter().any(|x| matches!(x, squads::ConfigAction::RemoveMember(k) if *k == g)) {
                    return err!(GuardError::UseExitPath);
                }
            }
        }
        // lookup tables used by a vault message: the first remaining accounts, in lookup order
        let ev = evaluate(&a.config, &ms, &data, tx_index, a.multisig.key(), a.transaction.key(), &policy, ctx.remaining_accounts)?;
        drop(data);
        let (kind, msg_hash, verdict, observed) = (ev.kind, ev.msg_hash, ev.verdict, ev.observed);

        let now = Clock::get()?.unix_timestamp;
        let hold_until = match verdict {
            decide::Verdict::Hold { delay, .. } => now.saturating_add(delay),
            _ => now,
        };
        // vote via CPI, signed by the guard PDA
        let disc = if verdict.approves() { squads::IX_PROPOSAL_APPROVE } else { squads::IX_PROPOSAL_REJECT };
        let mut ix_data = disc.to_vec();
        ix_data.push(0); // ProposalVoteArgs { memo: None }
        let ix = Instruction {
            program_id: SQUADS_ID,
            accounts: vec![
                AccountMeta::new_readonly(a.multisig.key(), false),
                AccountMeta::new(a.guard_signer.key(), true),
                AccountMeta::new(a.proposal.key(), false),
            ],
            data: ix_data,
        };
        let ms_key = a.multisig.key();
        let seeds: &[&[u8]] = &[SEED_SIGNER, ms_key.as_ref(), &[a.config.signer_bump]];
        invoke_signed(
            &ix,
            &[a.multisig.to_account_info(), a.guard_signer.to_account_info(), a.proposal.to_account_info(), a.squads_program.to_account_info()],
            &[seeds],
        )?;

        let r = &mut ctx.accounts.record;
        r.config = ctx.accounts.config.key();
        r.tx_index = tx_index;
        r.kind = kind;
        r.msg_hash = msg_hash;
        r.alt_hash = ev.alt_hash;
        r.reviewed_at = now;
        r.verdict = verdict.code();
        r.reason = verdict.reason() as u8;
        r.hold_until = hold_until;
        r.bump = ctx.bumps.record;
        r.cancel_requested = false;
        r.payer = ctx.accounts.payer.key();
        r.last_block_reason = 0;
        r.last_block_at = 0;
        let (seq, h) = chain(&mut ctx.accounts.config, tx_index, 0, &verdict)?;
        emit!(GuardVerdict {
            multisig: ms_key, tx_index, stage: 0, verdict: verdict.code(), reason: verdict.reason() as u8,
            observed: observed.iter().map(|r| *r as u8).collect(), record_seq: seq, record_hash: h,
        });
        Ok(())
    }

    /// Register one reviewed business order against an immutable Squads proposal.
    pub fn register_rotation(ctx: Context<RegisterRotation>, tx_index: u64, program: Pubkey,
                             current_authority: Pubkey, successor: Pubkey, expires_at: i64) -> Result<()> {
        let c = &ctx.accounts.config;
        let p = c.policy.to_rules();
        require!(p.m_auth == decide::Mode::Enforce && p.auth_response == decide::AuthResponse::RegisteredRotation,
                 GuardError::RotationOrderMismatch);
        let data = ctx.accounts.transaction.try_borrow_data()?;
        let vt = squads::VaultTransaction::parse(&data).map_err(|_| error!(GuardError::Unparseable))?;
        require!(vt.index == tx_index && vt.multisig == c.multisig.to_bytes(), GuardError::Mismatch);
        let (vault, _) = Pubkey::find_program_address(&[b"multisig", c.multisig.as_ref(), b"vault", &[vt.vault_index]], &SQUADS_ID);
        let (program_data, _) = Pubkey::find_program_address(&[program.as_ref()], &LOADER_V3_ID);
        let now = Clock::get()?.unix_timestamp;
        // F3 (12-12): a receipt lives at most the hold plus one exit delay, like other waiting changes
        let longest = now.saturating_add(p.delay_secs).saturating_add(decide::pending_life(&p, &FLOORS));
        require!(expires_at <= longest, GuardError::RotationTooLong);
        require!(expires_at > now && current_authority == vault &&
            kova_rules::rotation::matches_order(&vt.message, &LOADER_V3_ID.to_bytes(), &program_data.to_bytes(),
                &current_authority.to_bytes(), &successor.to_bytes()), GuardError::RotationOrderMismatch);
        let receipt = &mut ctx.accounts.approval;
        receipt.msg_hash = solana_sha256_hasher::hashv(&[&data[vt.message_offset..vt.message_end]]).to_bytes();
        receipt.expires_at = expires_at;
        // 12-04 decision: registration is announced (event only; the hash chain and the
        // account list stay as they are).
        emit!(RotationRegistered {
            config: c.key(), tx_index, registrar: ctx.accounts.policy_authority.key(),
            msg_hash: receipt.msg_hash, expires_at,
        });
        Ok(())
    }

    /// Revokes an unused registration or recovers its rent after execution.
    pub fn close_rotation(ctx: Context<CloseRotation>, tx_index: u64) -> Result<()> {
        let r = &ctx.accounts.approval;
        emit!(RotationClosed {
            config: ctx.accounts.config.key(), tx_index, registrar: ctx.accounts.policy_authority.key(),
            msg_hash: r.msg_hash, expires_at: r.expires_at,
        });
        Ok(())
    }

    /// The only path to execution. Re-checks at execution time:
    /// content unchanged since review, hold elapsed, current (possibly tightened) policy,
    /// attester proof for large outflows, rolling caps. Blocked attempts are recorded
    /// (Ok + event) so the hash chain keeps them; nothing is executed.
    pub fn execute<'info>(ctx: Context<'info, Execute<'info>>, tx_index: u64, proof_args: Option<ProofArgs>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let ms_key = ctx.accounts.multisig.key();
        let ms = read_multisig(&ctx.accounts.multisig)?;
        let prop = read_proposal(&ctx.accounts.proposal)?;
        require!(prop.transaction_index == tx_index && prop.multisig == ms_key.to_bytes(), GuardError::Mismatch);
        let approved_at = match prop.status {
            squads::ProposalStatus::Approved(t) => t,
            _ => return err!(GuardError::NotApproved),
        };

        let policy = ctx.accounts.config.policy.to_rules();
        let data = ctx.accounts.transaction.try_borrow_data()?;
        // Squads takes the lookup tables as the first remaining accounts too, so the guard
        // resolves them again here and compares with what review saw.
        let ev = evaluate(&ctx.accounts.config, &ms, &data, tx_index, ms_key, ctx.accounts.transaction.key(), &policy, ctx.remaining_accounts)?;
        drop(data);
        let (kind, msg_hash, verdict, mut observed) = (ev.kind, ev.msg_hash, ev.verdict, ev.observed);

        let rec = &ctx.accounts.record;
        let mut block: Option<decide::Reason> = None;
        if rec.kind != kind || rec.msg_hash != msg_hash || rec.alt_hash != ev.alt_hash {
            block = Some(decide::Reason::ContentChanged);
        } else if rec.cancel_requested {
            // F5 (12-12): a customer member asked to cancel it (step 1). Until the cancel votes
            // land (step 2) the proposal is still Approved; it must not run in between.
            block = Some(decide::Reason::CancelRequested);
        } else if kind == KIND_VAULT && tx_index <= ms.stale_transaction_index {
            // V2-07 (12-03): Squads still executes a vault proposal approved before a config
            // change (member, threshold, time lock); the guard does not. Re-propose it.
            block = Some(decide::Reason::StaleProposal);
        } else if !verdict.approves() {
            block = Some(verdict.reason());
        } else {
            // F6 (12-12): the wait counts from the later of the guard's review and the Squads
            // approval. A review cast before the customer side approved used to start the
            // clock early, leaving no time to watch the approved proposal.
            let base = rec.reviewed_at.max(approved_at);
            let at_review = rec.hold_until.saturating_sub(rec.reviewed_at).max(0);
            let now_delay = match verdict {
                decide::Verdict::Hold { delay, .. } => delay,
                _ => 0,
            };
            let wait = at_review.max(now_delay);
            if wait > 0 && now < base.saturating_add(wait).max(rec.hold_until) {
                block = Some(decide::Reason::HoldNotElapsed);
            }
        }

        let mut forward = ctx.remaining_accounts;
        if block.is_none() && (rec.reason == decide::Reason::RotationApprovalRequired as u8 ||
                               verdict.reason() == decide::Reason::RotationApprovalRequired) {
            let expected = Pubkey::find_program_address(
                &[SEED_ROTATION, ctx.accounts.config.key().as_ref(), &tx_index.to_le_bytes()], &crate::ID).0;
            let mut receipt = None;
            if let Some((last, rest)) = forward.split_last() {
                if last.key() == expected && last.owner == &crate::ID {
                    let bytes = last.try_borrow_data()?;
                    receipt = RotationApproval::try_deserialize(&mut &bytes[..]).ok();
                    forward = rest;
                }
            }
            block = kova_rules::rotation::check_execution(rec.reason, verdict.reason(), &msg_hash,
                receipt.as_ref().map(|r| (&r.msg_hash, r.expires_at)), now).err();
        }
        let mut new_cap: Option<decide::CapState> = None;
        let all_accounts = ctx.remaining_accounts;
        let mut paid: Vec<([u8; 32], u8)> = vec![];
        if let (None, Some(d)) = (block, ev.decision) {
            let proof_ok = match &proof_args {
                None => None,
                Some(pa) => Some(
                    now <= pa.expiry
                        && pa.expiry - now <= MAX_PROOF_TTL
                        && find_proof(&ctx.accounts.instructions, &ctx.accounts.config, ms_key, tx_index, &msg_hash, pa)?,
                ),
            };
            let c = ctx.accounts.book.load()?;
            // one list, each entry tagged with what was paid to it: SOL (wallet) or tokens
            // (token account). A SOL payment must not make X a known token destination (V1 H3).
            let seen_as = |k: &[u8; 32], kind: u8| (0..SEEN_LEN).any(|i| c.seen[i].to_bytes() == *k && c.seen_kind[i] & kind != 0);
            // V1 M7(a), user decision 12-03: a SOL destination becomes "known" only once the
            // new-destination window (cap_window_secs) has passed since its first SOL payment.
            // This delays taming (pay X a little, then much more); it does not stop it.
            // 12-12 (F9): the vault itself is never a new destination (a registered protocol
            // withdrawal back to the vault still counts against the caps)
            let vault = ev.vault;
            let seen_sol = |k: &[u8; 32]| {
                *k == vault || (0..SEEN_LEN).any(|i| c.seen[i].to_bytes() == *k && c.seen_kind[i] & SEEN_SOL != 0 && now.saturating_sub(c.seen_sol_at[i]) >= policy.cap_window_secs)
            };
            let seen_token = |k: &[u8; 32]| *k == vault || seen_as(k, SEEN_TOKEN);
            // M-LOOKALIKE: an unseen destination showing the same first/last 4 characters as
            // a different address paid before (only computed when the module is on: base58 costs CU)
            let filled = (0..SEEN_LEN).filter(|i| c.seen[*i] != Pubkey::default()).collect::<Vec<_>>();
            // Destinations pushed out of the 16 slots keep their fingerprint plus 4 bytes of the
            // key (V1 M7(b), 12-03): pushing a partner out no longer hides its look-alike, and
            // paying the partner itself again is not mistaken for a look-alike.
            // F13 (12-12): "looks alike" = 6 of the 8 shown characters in place (classify::fp_similar)
            let looks = |k: &[u8; 32]| {
                policy.m_lookalike != decide::Mode::Off && {
                    let f = classify::fingerprint(k);
                    filled.iter().any(|i| classify::fp_similar(&c.seen_fp[*i], &f) && c.seen[*i].to_bytes() != *k)
                        || c.gone.iter().any(|g| g[..8] != [0u8; 8] && classify::fp_similar(g[..8].try_into().unwrap(), &f) && g[8..12] != k[16..20])
                }
            };
            // F8 (12-12): the mint of a plain Transfer is read from its source token account,
            // which the caller forwards to Squads anyway (owner must be a token program)
            let mint_of = |k: &[u8; 32]| -> Option<[u8; 32]> {
                let acc = all_accounts.iter().find(|a| a.key.to_bytes() == *k)?;
                if acc.owner != &TOKEN_ID && acc.owner != &TOKEN_2022_ID {
                    return None;
                }
                let d = acc.try_borrow_data().ok()?;
                // a token account is 165 bytes; a Token-2022 account longer than that says so at byte 165
                if d.len() < 165 || (d.len() > 165 && d[165] != 2) {
                    return None;
                }
                d[..32].try_into().ok()
            };
            let cap = decide::CapState { log: c.log.iter().map(|e| e.to_rules()).collect() };
            let env = decide::ExecEnv { seen_sol: &seen_sol, seen_token: &seen_token, looks_like_seen: &looks, mint_of: &mint_of, proof_ok };
            match decide::check_execute_env(&d, &policy, now, cap, &env, &mut observed) {
                Ok(cs) => {
                    new_cap = Some(cs);
                    paid = d.outflows.iter().map(|(k, _)| (*k, SEEN_SOL)).chain(d.token_outflows.iter().map(|(k, _)| (*k, SEEN_TOKEN))).collect();
                }
                Err(r) => block = Some(r),
            }
            drop(c);
        }

        if let Some(r) = block {
            // F15 (12-12): the reason is kept on the review record too (logs can be cut short)
            let rec = &mut ctx.accounts.record;
            rec.last_block_reason = r as u8;
            rec.last_block_at = now;
            let v = decide::Verdict::Reject(r);
            let (seq, h) = chain(&mut ctx.accounts.config, tx_index, 1, &v)?;
            emit!(GuardVerdict {
                multisig: ms_key, tx_index, stage: 1, verdict: v.code(), reason: r as u8,
                observed: observed.iter().map(|x| *x as u8).collect(), record_seq: seq, record_hash: h,
            });
            msg!("kova: execute blocked, reason {}", r as u8);
            return Ok(());
        }

        // commit state before the CPI (no reentrancy into this program is possible anyway)
        {
            let mut c = ctx.accounts.book.load_mut()?;
            if let Some(cs) = new_cap {
                for (slot, e) in c.log.iter_mut().zip(cs.log.iter()) {
                    *slot = LogEntryData::from_rules(e);
                }
            }
            for (k, kind) in paid {
                let pk = Pubkey::new_from_array(k);
                if let Some(i) = c.seen.iter().position(|s| *s == pk) {
                    if kind & SEEN_SOL != 0 && c.seen_kind[i] & SEEN_SOL == 0 {
                        c.seen_sol_at[i] = now;
                    }
                    c.seen_kind[i] |= kind;
                } else {
                    let i = book_take_slot(&mut c);
                    c.seen[i] = pk;
                    c.seen_fp[i] = classify::fingerprint(&k);
                    c.seen_kind[i] = kind;
                    c.seen_sol_at[i] = if kind & SEEN_SOL != 0 { now } else { 0 };
                }
            }
        }
        let v = decide::Verdict::Allow;
        let (seq, h) = chain(&mut ctx.accounts.config, tx_index, 1, &v)?;

        let a = &ctx.accounts;
        let mut metas: Vec<AccountMeta>;
        let mut infos: Vec<AccountInfo<'info>>;
        let disc;
        if kind == KIND_VAULT {
            disc = squads::IX_VAULT_TX_EXECUTE;
            metas = vec![
                AccountMeta::new_readonly(a.multisig.key(), false),
                AccountMeta::new(a.proposal.key(), false),
                AccountMeta::new_readonly(a.transaction.key(), false),
                AccountMeta::new_readonly(a.guard_signer.key(), true),
            ];
            infos = vec![a.multisig.to_account_info(), a.proposal.to_account_info(), a.transaction.to_account_info(), a.guard_signer.to_account_info()];
        } else {
            disc = squads::IX_CONFIG_TX_EXECUTE;
            // F16 (12-12): adding a member grows the multisig account; Squads then needs a rent
            // payer and the System program. The caller of `execute` pays (it signs this call).
            metas = vec![
                AccountMeta::new(a.multisig.key(), false),
                AccountMeta::new_readonly(a.guard_signer.key(), true),
                AccountMeta::new(a.proposal.key(), false),
                AccountMeta::new_readonly(a.transaction.key(), false),
                AccountMeta::new(a.payer.key(), true),
                AccountMeta::new_readonly(a.system_program.key(), false),
            ];
            infos = vec![a.multisig.to_account_info(), a.guard_signer.to_account_info(), a.proposal.to_account_info(), a.transaction.to_account_info(), a.payer.to_account_info(), a.system_program.to_account_info()];
        }
        for acc in forward {
            // never forward a signer flag: Squads signs the vault and ephemeral signer PDAs
            // itself, and any other signer would lend the caller's signature to the message
            metas.push(if acc.is_writable { AccountMeta::new(acc.key(), false) } else { AccountMeta::new_readonly(acc.key(), false) });
            infos.push(acc.clone());
        }
        infos.push(a.squads_program.to_account_info());
        let ix = Instruction { program_id: SQUADS_ID, accounts: metas, data: disc.to_vec() };
        let seeds: &[&[u8]] = &[SEED_SIGNER, ms_key.as_ref(), &[a.config.signer_bump]];
        invoke_signed(&ix, &infos, &[seeds])?;

        emit!(GuardVerdict { multisig: ms_key, tx_index, stage: 1, verdict: 0, reason: 0, observed: observed.iter().map(|x| *x as u8).collect(), record_seq: seq, record_hash: h });
        Ok(())
    }

    /// Policy changes come from the customer's inner multisig vault (the human side).
    /// They cannot ride through `execute` (reentrancy), so they have their own path:
    /// tightening applies at once; loosening waits and stays cancellable.
    /// F1 (12-12): a loosening waits `decide::loosen_wait` = max(policy delay, exit delay,
    /// exit floor) of the current policy, so switching modules off is never faster than
    /// leaving. F3: it can be applied only within `decide::pending_life` after that.
    /// Any exit delay change waits like a loosening (V1 H2).
    /// Hard floors (`FLOORS`: rules::decide::FLOORS, or DEV_FLOORS in a dev build) can never be crossed.
    pub fn set_policy(ctx: Context<PolicyAuth>, new_policy: PolicyData) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let c = &mut ctx.accounts.config;
        let cur = c.policy.to_rules();
        let new = new_policy.to_rules();
        check_policy_data(&new_policy)?;
        if cur.is_tightening_to(&new) {
            c.policy = new_policy;
            c.pending = None;
            // tightening is announced too (V1 H2): it applies at once, so monitoring sees it
            emit!(PolicyTightened { config: c.key(), policy: new_policy });
        } else {
            let eta = now.saturating_add(decide::loosen_wait(&cur, &FLOORS));
            let expires_at = eta.saturating_add(decide::pending_life(&cur, &FLOORS));
            c.pending = Some(PendingPolicy { policy: new_policy, eta, expires_at });
            // loosening is announced on-chain so monitoring can react during the wait
            emit!(PolicyLoosenPending { config: c.key(), eta, expires_at });
        }
        Ok(())
    }

    pub fn apply_policy(ctx: Context<ApplyPolicy>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let c = &mut ctx.accounts.config;
        let p = c.pending.take().ok_or(error!(GuardError::NoPending))?;
        require!(now >= p.eta, GuardError::HoldNotElapsed);
        // F3 (12-12): a forgotten loosening does not stay ready to apply for ever
        require!(now < p.expires_at, GuardError::PendingExpired);
        c.policy = p.policy;
        Ok(())
    }

    /// F2 (12-12): replace the policy authority or the attester, or register one more
    /// protocol. All three loosen the guard, so they wait like a policy loosening
    /// (`decide::loosen_wait`), are announced, stay cancellable, and expire (F3).
    /// A new proposal of the same kind replaces the waiting one.
    pub fn propose_change(ctx: Context<PolicyAuth>, change: ChangeArgs) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let c = &mut ctx.accounts.config;
        let cur = c.policy.to_rules();
        let eta = now.saturating_add(decide::loosen_wait(&cur, &FLOORS));
        let expires_at = eta.saturating_add(decide::pending_life(&cur, &FLOORS));
        let mut protocol = change.protocol;
        match change.kind {
            CHANGE_AUTHORITY => c.pending_authority = Some(PendingKey { key: change.key, eta, expires_at }),
            CHANGE_ATTESTER => c.pending_attester = Some(PendingKey { key: change.key, eta, expires_at }),
            CHANGE_ADD_PROTOCOL => {
                let e = change.protocol;
                require!(!is_dest_entry(&e), GuardError::PolicyValueInvalid);
                // 12-13: the slot is shared with a waiting destination; cancel that one first
                require!(!c.pending_protocol.is_some_and(|p| is_dest_entry(&p.entry)), GuardError::PendingSlotBusy);
                require!((c.protocol_count as usize) < MAX_PROTOCOLS, GuardError::TooManyProtocols);
                require!(!c.protocols[..c.protocol_count as usize].iter().any(|p| p.program == e.program && p.disc == e.disc), GuardError::ProtocolExists);
                c.pending_protocol = Some(PendingProtocol { entry: e, eta, expires_at });
            }
            CHANGE_ADD_DEST => {
                require!(change.key != Pubkey::default(), GuardError::PolicyValueInvalid);
                require!(!c.pending_protocol.is_some_and(|p| !is_dest_entry(&p.entry)), GuardError::PendingSlotBusy);
                protocol = dest_entry(change.key);
                c.pending_protocol = Some(PendingProtocol { entry: protocol, eta, expires_at });
            }
            _ => return err!(GuardError::PolicyValueInvalid),
        }
        emit!(ChangeProposed { config: c.key(), kind: change.kind, key: change.key, protocol, eta, expires_at });
        Ok(())
    }

    /// Anyone applies a waiting change once its wait is over and before it expires.
    /// CHANGE_ADD_DEST (12-13) also takes the book `["book", multisig]` (writable) as the
    /// first remaining account; the other kinds keep their one-account list.
    pub fn apply_change<'info>(ctx: Context<'info, ApplyPolicy<'info>>, kind: u8) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let c = &mut ctx.accounts.config;
        let (eta, expires_at) = match kind {
            CHANGE_AUTHORITY => c.pending_authority.map(|p| (p.eta, p.expires_at)),
            CHANGE_ATTESTER => c.pending_attester.map(|p| (p.eta, p.expires_at)),
            CHANGE_ADD_PROTOCOL => c.pending_protocol.filter(|p| !is_dest_entry(&p.entry)).map(|p| (p.eta, p.expires_at)),
            CHANGE_ADD_DEST => c.pending_protocol.filter(|p| is_dest_entry(&p.entry)).map(|p| (p.eta, p.expires_at)),
            _ => None,
        }
        .ok_or(error!(GuardError::NoPending))?;
        require!(now >= eta, GuardError::HoldNotElapsed);
        require!(now < expires_at, GuardError::PendingExpired);
        let mut key = Pubkey::default();
        let mut protocol = ProtocolEntry::default();
        match kind {
            CHANGE_AUTHORITY => {
                key = c.pending_authority.take().unwrap().key;
                c.policy_authority = key;
            }
            CHANGE_ATTESTER => {
                key = c.pending_attester.take().unwrap().key;
                c.attester = key;
            }
            CHANGE_ADD_DEST => {
                protocol = c.pending_protocol.take().unwrap().entry;
                key = protocol.program;
                let acc = ctx.remaining_accounts.first().ok_or(error!(GuardError::BookMismatch))?;
                let want = Pubkey::create_program_address(&[SEED_BOOK, c.multisig.as_ref(), &[c.book_bump]], &crate::ID).map_err(|_| error!(GuardError::BookMismatch))?;
                require_keys_eq!(*acc.key, want, GuardError::BookMismatch);
                let loader = AccountLoader::<GuardBook>::try_from(acc)?;
                let mut b = loader.load_mut()?;
                // known at once: the M7(a) window counts from seen_sol_at, so 0 = long ago
                match b.seen.iter().position(|s| *s == key) {
                    Some(i) => {
                        b.seen_kind[i] |= SEEN_SOL;
                        b.seen_sol_at[i] = 0;
                    }
                    None => {
                        let i = book_take_slot(&mut b);
                        b.seen[i] = key;
                        b.seen_fp[i] = classify::fingerprint(&key.to_bytes());
                        b.seen_kind[i] = SEEN_SOL;
                        b.seen_sol_at[i] = 0;
                    }
                }
            }
            _ => {
                protocol = c.pending_protocol.take().unwrap().entry;
                let n = c.protocol_count as usize;
                require!(n < MAX_PROTOCOLS, GuardError::TooManyProtocols);
                require!(!c.protocols[..n].iter().any(|p| p.program == protocol.program && p.disc == protocol.disc), GuardError::ProtocolExists);
                c.protocols[n] = protocol;
                c.protocol_count += 1;
            }
        }
        emit!(ChangeApplied { config: c.key(), kind, key, protocol });
        Ok(())
    }

    pub fn cancel_change(ctx: Context<PolicyAuth>, kind: u8) -> Result<()> {
        let c = &mut ctx.accounts.config;
        match kind {
            CHANGE_AUTHORITY => c.pending_authority = None,
            CHANGE_ATTESTER => c.pending_attester = None,
            // 12-13: the shared slot is cleared only by its own kind
            CHANGE_ADD_PROTOCOL | CHANGE_ADD_DEST => {
                if let Some(p) = c.pending_protocol {
                    require!(is_dest_entry(&p.entry) == (kind == CHANGE_ADD_DEST), GuardError::NoPending);
                }
                c.pending_protocol = None;
            }
            _ => return err!(GuardError::PolicyValueInvalid),
        }
        emit!(ChangeCancelled { config: c.key(), kind });
        Ok(())
    }

    /// F2 (12-12): removing a registered protocol tightens the guard (its calls become
    /// unknown again and are refused), so it applies at once.
    pub fn remove_protocol(ctx: Context<PolicyAuth>, program: Pubkey, disc: [u8; 8]) -> Result<()> {
        let c = &mut ctx.accounts.config;
        let n = c.protocol_count as usize;
        let i = c.protocols[..n].iter().position(|p| p.program == program && p.disc == disc).ok_or(error!(GuardError::ProtocolNotFound))?;
        for j in i..n - 1 {
            c.protocols[j] = c.protocols[j + 1];
        }
        c.protocols[n - 1] = ProtocolEntry::default();
        c.protocol_count -= 1;
        emit!(ProtocolRemoved { config: c.key(), program, disc });
        Ok(())
    }

    pub fn cancel_policy(ctx: Context<PolicyAuth>) -> Result<()> {
        ctx.accounts.config.pending = None;
        Ok(())
    }

    /// Step 1 of cancelling an Approved proposal (V1 M2; two steps since V1b B-M2, 12-03):
    /// a customer member (Vote, not the guard) records the request. A proposal the guard
    /// blocked at execute stays Approved and could run later, once the block lifts. This
    /// step makes no call into Squads, so a customer that is an inner Squads vault can call
    /// it from its own proposal (Squads -> guard; Squads -> guard -> Squads is reentrancy
    /// and Solana refuses it).
    pub fn request_cancel(ctx: Context<RequestCancel>, tx_index: u64) -> Result<()> {
        let a = &ctx.accounts;
        let ms_key = a.multisig.key();
        require!(a.config.multisig == ms_key, GuardError::Mismatch);
        let prop = read_proposal(&a.proposal)?;
        require!(prop.transaction_index == tx_index && prop.multisig == ms_key.to_bytes(), GuardError::Mismatch);
        require!(matches!(prop.status, squads::ProposalStatus::Approved(_)), GuardError::NotApproved);
        check_customer(&a.multisig, &a.config, &a.customer)?;
        let by = a.customer.key();
        ctx.accounts.record.cancel_requested = true;
        let (seq, h) = chain(&mut ctx.accounts.config, tx_index, 4, &decide::Verdict::Allow)?;
        emit!(CancelRequested { multisig: ms_key, tx_index, by, record_seq: seq, record_hash: h });
        Ok(())
    }

    /// Step 2: anyone casts the guard's Squads `proposal_cancel` vote, once a customer member
    /// asked for it (step 1). Squads cancels when cancel votes reach the threshold (2 of 2
    /// here), so the customer member also casts its own `proposal_cancel`. Squads itself
    /// checks that the proposal is Approved. A customer with a single key can put
    /// `request_cancel` and this in one transaction.
    pub fn cancel_proposal(ctx: Context<CancelProposal>, tx_index: u64) -> Result<()> {
        let a = &ctx.accounts;
        let ms_key = a.multisig.key();
        require!(a.config.multisig == ms_key, GuardError::Mismatch);
        let prop = read_proposal(&a.proposal)?;
        require!(prop.transaction_index == tx_index && prop.multisig == ms_key.to_bytes(), GuardError::Mismatch);
        require!(a.record.cancel_requested, GuardError::CancelNotRequested);

        let mut d = squads::IX_PROPOSAL_CANCEL.to_vec();
        d.push(0); // ProposalVoteArgs { memo: None }
        let ix = Instruction {
            program_id: SQUADS_ID,
            accounts: vec![
                AccountMeta::new_readonly(ms_key, false),
                AccountMeta::new(a.guard_signer.key(), true),
                AccountMeta::new(a.proposal.key(), false),
            ],
            data: d,
        };
        let seeds: &[&[u8]] = &[SEED_SIGNER, ms_key.as_ref(), &[a.config.signer_bump]];
        invoke_signed(&ix, &[a.multisig.to_account_info(), a.guard_signer.to_account_info(), a.proposal.to_account_info(), a.squads_program.to_account_info()], &[seeds])?;

        let (seq, h) = chain(&mut ctx.accounts.config, tx_index, 3, &decide::Verdict::Allow)?;
        emit!(GuardCancelVoted { multisig: ms_key, tx_index, record_seq: seq, record_hash: h });
        Ok(())
    }

    // ---------------- exit path (user decision 2026-12-01) ----------------
    // The guard is meant to be deployed immutable after audit. Leaving must then not
    // depend on KOVA, on any module, or on the classifier: the customer asks, waits
    // `exit_delay_secs` (floor 24h, announced on-chain), and anyone can finish it.

    /// A customer member asks to remove the guard. Since 12-03 (tug of war T1) this is the
    /// customer member's call (a Vote member of the outer multisig other than the guard),
    /// not the policy authority's: a copied policy key can no longer cancel a pending exit.
    /// No call into Squads, so an inner Squads vault can call it from its own proposal.
    pub fn request_exit(ctx: Context<ExitAuth>) -> Result<()> {
        check_customer(&ctx.accounts.multisig, &ctx.accounts.config, &ctx.accounts.customer)?;
        let now = Clock::get()?.unix_timestamp;
        let c = &mut ctx.accounts.config;
        require!(!c.exited, GuardError::ExitInvalid);
        // F3 (12-12): an expired request may be made again (a fresh wait)
        require!(c.exit_ready_at == 0 || now >= c.exit_expires_at, GuardError::ExitAlreadyRequested);
        log_build_mode();
        let p = c.policy.to_rules();
        let delay = p.exit_delay_secs.max(FLOORS.exit_delay_secs);
        c.exit_ready_at = now.saturating_add(delay);
        c.exit_expires_at = c.exit_ready_at.saturating_add(decide::pending_life(&p, &FLOORS));
        emit!(ExitRequested { config: c.key(), ready_at: c.exit_ready_at, expires_at: c.exit_expires_at });
        Ok(())
    }

    /// A customer member cancels its exit request (same signer rule as `request_exit`).
    pub fn cancel_exit(ctx: Context<ExitAuth>) -> Result<()> {
        check_customer(&ctx.accounts.multisig, &ctx.accounts.config, &ctx.accounts.customer)?;
        let c = &mut ctx.accounts.config;
        c.exit_ready_at = 0;
        c.exit_expires_at = 0;
        emit!(ExitCancelled { config: c.key() });
        Ok(())
    }

    /// Permissionless once the exit delay has passed. Votes for and executes a Squads
    /// config transaction that removes the guard and leaves an operable multisig
    /// (`rules::config::check_exit`). The customer's side must still approve that
    /// proposal itself, so this cannot be used to change members against its will.
    pub fn exit<'info>(ctx: Context<'info, ExitGuard<'info>>, tx_index: u64) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let a = &ctx.accounts;
        let ready = a.config.exit_ready_at;
        require!(ready != 0 && now >= ready, GuardError::ExitNotReady);
        // F3 (12-12): a request left unused past its window must be made again
        require!(now < a.config.exit_expires_at, GuardError::PendingExpired);
        let ms_key = a.multisig.key();
        require!(a.config.multisig == ms_key, GuardError::Mismatch);
        let ms = read_multisig(&a.multisig)?;
        let prop = read_proposal(&a.proposal)?;
        require!(prop.transaction_index == tx_index && prop.multisig == ms_key.to_bytes(), GuardError::Mismatch);

        let data = a.transaction.try_borrow_data()?;
        require!(data.get(0..8) == Some(&squads::DISC_CONFIG_TX[..]), GuardError::ExitInvalid);
        let ct = squads::ConfigTransaction::parse(&data).map_err(|_| error!(GuardError::Unparseable))?;
        drop(data);
        require!(ct.multisig == ms_key.to_bytes() && ct.index == tx_index, GuardError::Mismatch);
        let signer = a.guard_signer.key();
        if let Err(e) = rcfg::check_exit(&ms, &ct.actions, &signer.to_bytes()) {
            msg!("kova: exit refused {:?}", e);
            return err!(GuardError::ExitInvalid);
        }

        let seeds: &[&[u8]] = &[SEED_SIGNER, ms_key.as_ref(), &[a.config.signer_bump]];
        // approve if the guard has not voted yet
        if matches!(prop.status, squads::ProposalStatus::Active(_)) && !prop.approved.contains(&signer.to_bytes()) {
            let mut d = squads::IX_PROPOSAL_APPROVE.to_vec();
            d.push(0);
            let ix = Instruction {
                program_id: SQUADS_ID,
                accounts: vec![
                    AccountMeta::new_readonly(ms_key, false),
                    AccountMeta::new(signer, true),
                    AccountMeta::new(a.proposal.key(), false),
                ],
                data: d,
            };
            invoke_signed(&ix, &[a.multisig.to_account_info(), a.guard_signer.to_account_info(), a.proposal.to_account_info(), a.squads_program.to_account_info()], &[seeds])?;
        }
        let prop = read_proposal(&a.proposal)?;
        require!(matches!(prop.status, squads::ProposalStatus::Approved(_)), GuardError::NotApproved);

        let mut metas = vec![
            AccountMeta::new(ms_key, false),
            AccountMeta::new_readonly(signer, true),
            AccountMeta::new(a.proposal.key(), false),
            AccountMeta::new_readonly(a.transaction.key(), false),
            AccountMeta::new_readonly(SQUADS_ID, false),
            AccountMeta::new_readonly(SQUADS_ID, false),
        ];
        let mut infos = vec![a.multisig.to_account_info(), a.guard_signer.to_account_info(), a.proposal.to_account_info(), a.transaction.to_account_info(), a.squads_program.to_account_info()];
        for acc in ctx.remaining_accounts.iter() {
            metas.push(if acc.is_writable { AccountMeta::new(acc.key(), false) } else { AccountMeta::new_readonly(acc.key(), false) });
            infos.push(acc.clone());
        }
        let ix = Instruction { program_id: SQUADS_ID, accounts: metas, data: squads::IX_CONFIG_TX_EXECUTE.to_vec() };
        invoke_signed(&ix, &infos, &[seeds])?;

        let c = &mut ctx.accounts.config;
        c.exit_ready_at = 0;
        c.exit_expires_at = 0;
        c.exited = true;
        let (seq, h) = chain(c, tx_index, 2, &decide::Verdict::Allow)?;
        emit!(GuardExited { multisig: ms_key, tx_index, record_seq: seq, record_hash: h });
        msg!("kova: guard exited");
        Ok(())
    }

    /// F14 (12-12): anyone closes a review record once its proposal is finished (Executed,
    /// Rejected, Cancelled, or the Squads accounts closed) or the guard has left. The rent
    /// goes back to whoever paid for the review.
    pub fn close_record(ctx: Context<CloseRecord>, tx_index: u64) -> Result<()> {
        let a = &ctx.accounts;
        let cfg = &a.config;
        let gone = cfg.data_is_empty() || cfg.owner != &crate::ID || {
            let bytes = cfg.try_borrow_data()?;
            GuardConfig::try_deserialize(&mut &bytes[..]).map(|c| c.exited).unwrap_or(false)
        };
        let finished = gone || a.proposal.owner != &SQUADS_ID || a.proposal.data_is_empty() || {
            let p = read_proposal(&a.proposal)?;
            matches!(p.status, squads::ProposalStatus::Executed(_) | squads::ProposalStatus::Rejected(_) | squads::ProposalStatus::Cancelled(_))
        };
        require!(finished, GuardError::ProposalNotFinished);
        emit!(RecordClosed { config: cfg.key(), tx_index, payer: a.payer.key() });
        Ok(())
    }

    /// F14 (12-12): after the guard has left, anyone closes its config account; the rent goes
    /// back to whoever paid for the install. The last hash chain values are announced first.
    /// The same multisig cannot get a guard again (initialize needs transaction_index 0).
    pub fn close_config(ctx: Context<CloseConfig>) -> Result<()> {
        let c = &ctx.accounts.config;
        require!(c.exited, GuardError::NotExited);
        emit!(ConfigClosed { multisig: c.multisig, record_seq: c.record_seq, record_hash: c.record_hash, payer: c.payer });
        Ok(())
    }
}

/// Policy values a stored policy may carry (initialize and set_policy).
fn check_policy_data(p: &PolicyData) -> Result<()> {
    require!(decide::AuthResponse::wire_valid(p.auth_response), GuardError::PolicyValueInvalid);
    require!((p.token_cap_count as usize) <= TOKEN_CAP_LEN && p.unlisted_token_proof <= 1, GuardError::PolicyValueInvalid);
    require!(decide::policy_within(&p.to_rules(), &FLOORS), GuardError::BelowFloor);
    Ok(())
}

pub const KIND_VAULT: u8 = 0;
pub const KIND_CONFIG: u8 = 1;

fn read_multisig(acc: &AccountInfo) -> Result<squads::Multisig> {
    require_keys_eq!(*acc.owner, SQUADS_ID, GuardError::NotSquads);
    squads::Multisig::parse(&acc.try_borrow_data()?).map_err(|_| error!(GuardError::Unparseable))
}

/// The signer must be a customer member: a Vote member of the outer multisig other than the
/// guard (same rule as `initialize`, `request_cancel`, `request_exit`, `cancel_exit`).
fn check_customer(multisig: &AccountInfo, c: &GuardConfig, customer: &Signer) -> Result<()> {
    require!(c.multisig == multisig.key(), GuardError::Mismatch);
    let ms = read_multisig(multisig)?;
    let guard_signer = Pubkey::create_program_address(&[SEED_SIGNER, multisig.key.as_ref(), &[c.signer_bump]], &crate::ID)
        .map_err(|_| error!(GuardError::Mismatch))?;
    let k = customer.key().to_bytes();
    let ok = k != guard_signer.to_bytes() && ms.member(&k).is_some_and(|m| m.mask & squads::PERM_VOTE != 0);
    require!(ok, GuardError::NotCustomer);
    Ok(())
}

fn read_proposal(acc: &AccountInfo) -> Result<squads::Proposal> {
    require_keys_eq!(*acc.owner, SQUADS_ID, GuardError::NotSquads);
    squads::Proposal::parse(&acc.try_borrow_data()?).map_err(|_| error!(GuardError::Unparseable))
}

/// 12-13: a waiting destination in the shared `pending_protocol` slot
fn is_dest_entry(e: &ProtocolEntry) -> bool {
    e.class == PENDING_DEST_CLASS && e.disc == PENDING_DEST_DISC
}

fn dest_entry(key: Pubkey) -> ProtocolEntry {
    ProtocolEntry { program: key, disc: PENDING_DEST_DISC, class: PENDING_DEST_CLASS, ..ProtocolEntry::default() }
}

/// The next `seen` slot (ring of SEEN_LEN). The destination it held keeps its fingerprint
/// in `gone` (V1 M7(b)); it is no longer known and is a new destination again.
fn book_take_slot(c: &mut GuardBook) -> usize {
    let i = c.seen_next as usize % SEEN_LEN;
    if c.seen[i] != Pubkey::default() {
        let mut g = [0u8; 12];
        g[..8].copy_from_slice(&c.seen_fp[i]);
        g[8..].copy_from_slice(&c.seen[i].to_bytes()[16..20]);
        let j = c.gone_next as usize % GONE_LEN;
        c.gone[j] = g;
        c.gone_next = ((j + 1) % GONE_LEN) as u8;
    }
    c.seen_next = ((i + 1) % SEEN_LEN) as u8;
    i
}

fn known(c: &GuardConfig) -> classify::Known {
    classify::Known {
        system: anchor_lang::solana_program::system_program::ID.to_bytes(),
        stake: STAKE_ID.to_bytes(),
        token: TOKEN_ID.to_bytes(),
        token_2022: TOKEN_2022_ID.to_bytes(),
        ata: ATA_ID.to_bytes(),
        loader_upgradeable: LOADER_V3_ID.to_bytes(),
        compute_budget: COMPUTE_BUDGET_ID.to_bytes(),
        squads: SQUADS_ID.to_bytes(),
        guard: crate::ID.to_bytes(),
        protocols: c.protocols[..c.protocol_count as usize]
            .iter()
            .map(|p| classify::ProtocolIx {
                program: p.program.to_bytes(),
                disc: p.disc,
                class: match p.class {
                    0 => classify::ProtocolClass::AdminChange,
                    1 => classify::ProtocolClass::ParamChange,
                    2 => classify::ProtocolClass::Benign,
                    3 => classify::ProtocolClass::Withdraw {
                        amount_off: if p.amount_off == 255 { None } else { Some(p.amount_off) },
                        dest_idx: p.dest_idx,
                        // F9 (12-12): what the amount counts in (unknown: proof every time)
                        unit: match p.unit {
                            UNIT_LAMPORTS => classify::Unit::Lamports,
                            UNIT_MINT => classify::Unit::Mint(p.mint.to_bytes()),
                            _ => classify::Unit::Unknown,
                        },
                    },
                    // unknown class value: strictest interpretation
                    _ => classify::ProtocolClass::AdminChange,
                },
            })
            .collect(),
    }
}

/// What `evaluate` found. `decision` is the vault content decision (outflows for the
/// execute-time rules); None for config transactions and unparsed kinds.
struct Evaluated {
    kind: u8,
    msg_hash: [u8; 32],
    /// hash of the keys loaded from lookup tables (zero when the message has none)
    alt_hash: [u8; 32],
    verdict: decide::Verdict,
    observed: Vec<decide::Reason>,
    decision: Option<decide::Decision>,
    /// the vault the transaction spends from (zero for config transactions)
    vault: [u8; 32],
}

/// Parse the Squads transaction account (vault or config), check it belongs to this
/// multisig/index, and decide on it. `alts`: the accounts after the fixed ones; for a
/// vault message with lookup tables the first N must be those tables in lookup order.
#[allow(clippy::too_many_arguments)]
fn evaluate(
    c: &GuardConfig,
    ms: &squads::Multisig,
    data: &[u8],
    tx_index: u64,
    ms_key: Pubkey,
    tx_key: Pubkey,
    policy: &decide::Policy,
    alts: &[AccountInfo],
) -> Result<Evaluated> {
    require!(c.multisig == ms_key, GuardError::Mismatch);
    if data.get(0..8) == Some(&squads::DISC_VAULT_TX[..]) {
        let vt = squads::VaultTransaction::parse(data).map_err(|_| error!(GuardError::Unparseable))?;
        require!(vt.multisig == ms_key.to_bytes() && vt.index == tx_index, GuardError::Mismatch);
        let h = solana_sha256_hasher::hashv(&[&data[vt.message_offset..vt.message_end]]).to_bytes();
        let kn = known(c);
        // the transaction's real vault PDA (message key 0 may be an ephemeral signer, V1b B-L2)
        let vault = Pubkey::create_program_address(&[b"multisig", ms_key.as_ref(), b"vault", &[vt.vault_index], &[vt.vault_bump]], &SQUADS_ID)
            .map(|v| v.to_bytes())
            .unwrap_or([0u8; 32]);
        let (acts, alt_hash) = if vt.message.address_table_lookups.is_empty() {
            (classify::classify_message_for(&vt.message, &kn, &vault), [0u8; 32])
        } else {
            match resolve_alts(&vt.message, alts)? {
                Some(loaded) => {
                    let parts: Vec<&[u8]> = loaded.iter().map(|k| &k[..]).collect();
                    (Some(classify::classify_resolved_for(&vt.message, &loaded, &kn, &vault)), solana_sha256_hasher::hashv(&parts).to_bytes())
                }
                // tables given but not resolvable (not a table, index past the end): fail-closed
                None => (None, [0xffu8; 32]),
            }
        };
        let d = decide::decide_vault(acts.as_deref(), policy);
        // Message signers must be ones Squads signs itself (the vault, ephemeral signers).
        // Any other signer would be taken from the outer execute transaction.
        let verdict = if d.verdict.approves() && classify::foreign_signer(&vt.message, &squads_signers(&vt, ms_key, tx_key)).is_some() {
            decide::Verdict::Reject(decide::Reason::ForeignSigner)
        } else {
            d.verdict
        };
        let observed = d.observed.clone();
        Ok(Evaluated { kind: KIND_VAULT, msg_hash: h, alt_hash, verdict, observed, decision: Some(d), vault })
    } else if data.get(0..8) == Some(&squads::DISC_CONFIG_TX[..]) {
        let h = solana_sha256_hasher::hashv(&[data]).to_bytes();
        let (verdict, observed) = match squads::ConfigTransaction::parse(data) {
            Ok(ct) => {
                require!(ct.multisig == ms_key.to_bytes() && ct.index == tx_index, GuardError::Mismatch);
                let guard_signer = Pubkey::create_program_address(&[SEED_SIGNER, ms_key.as_ref(), &[c.signer_bump]], &crate::ID)
                    .map_err(|_| error!(GuardError::Mismatch))?;
                rcfg::decide_config(ms, &ct.actions, &guard_signer.to_bytes(), policy)
            }
            Err(_) => (decide::Verdict::Unverifiable(decide::Reason::ConfigUnparseable), vec![]),
        };
        Ok(Evaluated { kind: KIND_CONFIG, msg_hash: h, alt_hash: [0; 32], verdict, observed, decision: None, vault: [0; 32] })
    } else {
        // batch transactions etc.: not interpreted in MVP → fail-closed
        Ok(Evaluated { kind: u8::MAX, msg_hash: [0; 32], alt_hash: [0; 32], verdict: decide::Verdict::Unverifiable(decide::Reason::UnknownInstruction), observed: vec![], decision: None, vault: [0; 32] })
    }
}

/// Keys loaded from the message's lookup tables, read from `alts` (first N accounts, N =
/// number of lookups, same rule as Squads). A missing table account or a different key is a
/// transaction error, not a verdict: review is permissionless, and a caller who leaves the
/// tables out must not be able to make the guard reject a proposal. A table account that
/// is there but cannot be resolved (closed, not a table, index past the end) gives
/// Ok(None), which the content decision turns into Unverifiable.
fn resolve_alts(msg: &squads::VaultMessage, alts: &[AccountInfo]) -> Result<Option<Vec<[u8; 32]>>> {
    let n = msg.address_table_lookups.len();
    require!(alts.len() >= n, GuardError::LookupTablesMissing);
    let mut datas = Vec::with_capacity(n);
    for (l, acc) in msg.address_table_lookups.iter().zip(alts) {
        require!(acc.key.to_bytes() == l.account_key, GuardError::LookupTablesMissing);
        datas.push(if *acc.owner == ALT_ID { acc.try_borrow_data()?.to_vec() } else { vec![] });
    }
    let mut tables = Vec::with_capacity(n);
    for d in &datas {
        match classify::alt_addresses(d) {
            Some(t) => tables.push(t),
            None => return Ok(None),
        }
    }
    Ok(classify::resolve_lookups(msg, &tables))
}

/// The signers Squads itself provides when executing this vault transaction: the vault
/// PDA and the ephemeral signer PDAs (Squads v4 seeds). A seed/bump that does not give
/// a valid PDA is left out, so a message naming it as signer is rejected.
fn squads_signers(vt: &squads::VaultTransaction, ms_key: Pubkey, tx_key: Pubkey) -> Vec<[u8; 32]> {
    let mut out = Vec::with_capacity(1 + vt.ephemeral_signer_bumps.len());
    if let Ok(v) = Pubkey::create_program_address(&[b"multisig", ms_key.as_ref(), b"vault", &[vt.vault_index], &[vt.vault_bump]], &SQUADS_ID) {
        out.push(v.to_bytes());
    }
    for (i, b) in vt.ephemeral_signer_bumps.iter().enumerate() {
        if let Ok(e) = Pubkey::create_program_address(&[b"multisig", tx_key.as_ref(), b"ephemeral_signer", &[i as u8], &[*b]], &SQUADS_ID) {
            out.push(e.to_bytes());
        }
    }
    out
}

/// Look for an Ed25519 precompile instruction anywhere in this transaction that verifies
/// the attester's signature over the expected proof message.
fn find_proof(ixs: &AccountInfo, c: &GuardConfig, ms_key: Pubkey, tx_index: u64, msg_hash: &[u8; 32], pa: &ProofArgs) -> Result<bool> {
    let expected = proof::proof_message(&c.key_bytes(ms_key), &ms_key.to_bytes(), tx_index, msg_hash, &pa.request_id, pa.expiry);
    let mut i = 0usize;
    while let Ok(ix) = load_instruction_at_checked(i, ixs) {
        if ix.program_id == ED25519_ID && proof::ed25519_ix_matches(&ix.data, &c.attester.to_bytes(), &expected) {
            return Ok(true);
        }
        i += 1;
        if i > 64 {
            break;
        }
    }
    Ok(false)
}

fn chain(c: &mut GuardConfig, tx_index: u64, stage: u8, v: &decide::Verdict) -> Result<(u64, [u8; 32])> {
    let slot = Clock::get()?.slot;
    c.record_seq = c.record_seq.saturating_add(1);
    let h = solana_sha256_hasher::hashv(&[
        &c.record_hash,
        &c.record_seq.to_le_bytes(),
        &tx_index.to_le_bytes(),
        &[stage, v.code(), v.reason() as u8],
        &slot.to_le_bytes(),
    ])
    .to_bytes();
    c.record_hash = h;
    Ok((c.record_seq, h))
}

// ---------------- accounts ----------------

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace, Debug)]
pub struct PolicyData {
    pub m_auth: u8,
    pub auth_response: u8,
    pub m_owner: u8,
    pub m_config: u8,
    pub m_proof: u8,
    pub m_cap: u8,
    pub delay_secs: i64,
    pub exit_delay_secs: i64,
    pub min_time_lock: u32,
    pub proof_threshold: u64,
    pub cap_window_secs: i64,
    pub cap_lamports: u64,
    pub new_dest_cap_lamports: u64,
    pub m_token: u8,
    pub m_lookalike: u8,
    /// F8 (12-12): per-token caps; the first `token_cap_count` entries are used
    pub token_caps: [TokenCapData; TOKEN_CAP_LEN],
    pub token_cap_count: u8,
    /// F8 option: 1 = a token without a cap entry needs the attester proof (default 0, off)
    pub unlisted_token_proof: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace, Default, Debug)]
pub struct TokenCapData {
    pub mint: Pubkey,
    pub cap: u64,
    pub proof_threshold: u64,
}

impl PolicyData {
    pub fn to_rules(&self) -> decide::Policy {
        decide::Policy {
            m_auth: decide::Mode::from_u8(self.m_auth),
            auth_response: decide::AuthResponse::from_wire(self.auth_response),
            m_owner: decide::Mode::from_u8(self.m_owner),
            m_config: decide::Mode::from_u8(self.m_config),
            m_proof: decide::Mode::from_u8(self.m_proof),
            m_cap: decide::Mode::from_u8(self.m_cap),
            delay_secs: self.delay_secs,
            exit_delay_secs: self.exit_delay_secs,
            min_time_lock: self.min_time_lock,
            proof_threshold: self.proof_threshold,
            cap_window_secs: self.cap_window_secs,
            cap_lamports: self.cap_lamports,
            new_dest_cap_lamports: self.new_dest_cap_lamports,
            m_token: decide::Mode::from_u8(self.m_token),
            m_lookalike: decide::Mode::from_u8(self.m_lookalike),
            token_caps: self.token_caps[..(self.token_cap_count as usize).min(TOKEN_CAP_LEN)]
                .iter()
                .map(|t| decide::TokenCap { mint: t.mint.to_bytes(), cap: t.cap, proof_threshold: t.proof_threshold })
                .collect(),
            unlisted_token_proof: self.unlisted_token_proof != 0,
        }
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace, Debug)]
pub struct PendingPolicy {
    pub policy: PolicyData,
    pub eta: i64,
    /// F3 (12-12): no longer applicable from this time
    pub expires_at: i64,
}

/// F2 (12-12): a waiting replacement of the policy authority or the attester
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace, Debug)]
pub struct PendingKey {
    pub key: Pubkey,
    pub eta: i64,
    pub expires_at: i64,
}

/// F2 (12-12): a waiting protocol registration
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace, Debug)]
pub struct PendingProtocol {
    pub entry: ProtocolEntry,
    pub eta: i64,
    pub expires_at: i64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ChangeArgs {
    /// CHANGE_AUTHORITY, CHANGE_ATTESTER, CHANGE_ADD_PROTOCOL or CHANGE_ADD_DEST (12-13)
    pub kind: u8,
    /// new policy authority, attester, or destination to register (unused for a protocol)
    pub key: Pubkey,
    /// the protocol to register (unused otherwise)
    pub protocol: ProtocolEntry,
}

/// F7 (12-12): one executed outflow (decide::LogEntry)
#[zero_copy]
#[derive(Default, Debug, PartialEq, Eq)]
pub struct LogEntryData {
    pub at: i64,
    /// ASSET_SOL (zeros) or the first 8 bytes of a token mint
    pub asset: [u8; 8],
    pub amount: u64,
    pub new_dest: u64,
}

impl LogEntryData {
    fn to_rules(self) -> decide::LogEntry {
        decide::LogEntry { at: self.at, asset: self.asset, amount: self.amount, new_dest: self.new_dest }
    }
    fn from_rules(e: &decide::LogEntry) -> Self {
        LogEntryData { at: e.at, asset: e.asset, amount: e.amount, new_dest: e.new_dest }
    }
}

/// `ProtocolEntry::unit` (F9, 12-12)
pub const UNIT_UNKNOWN: u8 = 0;
pub const UNIT_LAMPORTS: u8 = 1;
pub const UNIT_MINT: u8 = 2;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace, Default, Debug)]
pub struct ProtocolEntry {
    pub program: Pubkey,
    pub disc: [u8; 8],
    /// 0 AdminChange, 1 ParamChange, 2 Benign, 3 Withdraw
    pub class: u8,
    /// Withdraw: byte offset of the u64 amount in the data (255 = no amount → proof always)
    pub amount_off: u8,
    /// Withdraw: instruction account index that receives the funds
    pub dest_idx: u8,
    /// Withdraw (F9, 12-12): unit of the amount. UNIT_LAMPORTS joins the SOL caps,
    /// UNIT_MINT joins the cap of `mint`, UNIT_UNKNOWN (0) needs the attester proof every time
    pub unit: u8,
    pub mint: Pubkey,
}

#[account]
#[derive(InitSpace)]
pub struct GuardConfig {
    pub multisig: Pubkey,
    pub policy_authority: Pubkey,
    pub attester: Pubkey,
    pub bump: u8,
    pub signer_bump: u8,
    pub policy: PolicyData,
    pub pending: Option<PendingPolicy>,
    /// bump of the GuardBook PDA (12-12: execute-time state moved there)
    pub book_bump: u8,
    pub protocols: [ProtocolEntry; MAX_PROTOCOLS],
    pub protocol_count: u8,
    pub record_seq: u64,
    pub record_hash: [u8; 32],
    /// 0 = no exit requested; otherwise unix time from which `exit` may run
    pub exit_ready_at: i64,
    /// F3 (12-12): `exit` may run until this time; afterwards the request must be made again
    pub exit_expires_at: i64,
    /// F2 (12-12): waiting replacements and protocol registration
    pub pending_authority: Option<PendingKey>,
    pub pending_attester: Option<PendingKey>,
    pub pending_protocol: Option<PendingProtocol>,
    /// F14 (12-12): who paid for the install (gets the rent back after exit)
    pub payer: Pubkey,
    /// F14: the guard has left this multisig (`exit` ran)
    pub exited: bool,
}

/// Execute-time state (12-12): what was paid before and the outflow log. Kept apart from
/// GuardConfig and zero-copy, so neither account has to be copied onto the 4 KB SBF stack.
/// Seeds `["book", multisig]`. Layout (repr C, after the 8-byte discriminator): log,
/// seen_sol_at, seen, seen_fp, gone, seen_kind, seen_next, gone_next, 6 bytes padding.
#[account(zero_copy)]
pub struct GuardBook {
    /// F7 (12-12): the last outflows (exact moving cap window)
    pub log: [LogEntryData; LOG_LEN],
    /// unix time of the first SOL payment to each seen destination (V1 M7a)
    pub seen_sol_at: [i64; SEEN_LEN],
    pub seen: [Pubkey; SEEN_LEN],
    /// wallet-visible fingerprint (first/last 4 base58 chars) of each seen destination
    pub seen_fp: [[u8; 8]; SEEN_LEN],
    /// destinations pushed out of `seen`: fingerprint (8 bytes) + key bytes 16..20 (V1 M7b)
    pub gone: [[u8; 12]; GONE_LEN],
    /// SEEN_SOL / SEEN_TOKEN bits per seen destination
    pub seen_kind: [u8; SEEN_LEN],
    pub seen_next: u8,
    pub gone_next: u8,
    pub _pad: [u8; 6],
}

impl GuardConfig {
    fn key_bytes(&self, ms_key: Pubkey) -> [u8; 32] {
        Pubkey::create_program_address(&[SEED_GUARD, ms_key.as_ref(), &[self.bump]], &crate::ID)
            .map(|k| k.to_bytes())
            .unwrap_or([0; 32])
    }
}

#[account]
#[derive(InitSpace)]
pub struct ReviewRecord {
    pub config: Pubkey,
    pub tx_index: u64,
    pub kind: u8,
    pub msg_hash: [u8; 32],
    /// hash of the keys loaded from lookup tables at review (zero when none); execute
    /// resolves the tables again and must find the same keys
    pub alt_hash: [u8; 32],
    pub reviewed_at: i64,
    pub verdict: u8,
    pub reason: u8,
    pub hold_until: i64,
    pub bump: u8,
    /// a customer member asked to cancel this proposal (`request_cancel`, V1b B-M2)
    pub cancel_requested: bool,
    /// F14 (12-12): who paid for the review (gets the rent back, `close_record`)
    pub payer: Pubkey,
    /// F15 (12-12): reason of the last blocked `execute` (0 = none) and when
    pub last_block_reason: u8,
    pub last_block_at: i64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InitArgs {
    pub policy: PolicyData,
    pub policy_authority: Pubkey,
    pub attester: Pubkey,
    pub protocols: Vec<ProtocolEntry>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct ProofArgs {
    pub request_id: [u8; 16],
    pub expiry: i64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// a Vote member of the outer multisig other than the guard (checked in `initialize`)
    pub customer: Signer<'info>,
    /// CHECK: owner and layout checked in `read_multisig`
    pub multisig: UncheckedAccount<'info>,
    #[account(init, payer = payer, space = 8 + GuardConfig::INIT_SPACE, seeds = [SEED_GUARD, multisig.key().as_ref()], bump)]
    pub config: Box<Account<'info, GuardConfig>>,
    /// CHECK: data-less PDA; only signs via invoke_signed
    #[account(seeds = [SEED_SIGNER, multisig.key().as_ref()], bump)]
    pub guard_signer: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
    /// 12-12: execute-time state, created with the config
    #[account(init, payer = payer, space = 8 + core::mem::size_of::<GuardBook>(), seeds = [SEED_BOOK, multisig.key().as_ref()], bump)]
    pub book: AccountLoader<'info, GuardBook>,
}

#[derive(Accounts)]
#[instruction(tx_index: u64)]
pub struct Review<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut, seeds = [SEED_GUARD, multisig.key().as_ref()], bump = config.bump)]
    pub config: Box<Account<'info, GuardConfig>>,
    /// CHECK: owner + layout checked; key bound by config seeds
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: owner + layout checked, index compared
    #[account(mut)]
    pub proposal: UncheckedAccount<'info>,
    /// CHECK: owner checked below via constraint, layout parsed
    #[account(owner = SQUADS_ID)]
    pub transaction: UncheckedAccount<'info>,
    /// CHECK: PDA signer
    #[account(mut, seeds = [SEED_SIGNER, multisig.key().as_ref()], bump = config.signer_bump)]
    pub guard_signer: UncheckedAccount<'info>,
    #[account(init, payer = payer, space = 8 + ReviewRecord::INIT_SPACE, seeds = [SEED_REVIEW, config.key().as_ref(), &tx_index.to_le_bytes()], bump)]
    pub record: Account<'info, ReviewRecord>,
    /// CHECK: address pinned
    #[account(address = SQUADS_ID)]
    pub squads_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(tx_index: u64)]
pub struct Execute<'info> {
    #[account(mut, seeds = [SEED_GUARD, multisig.key().as_ref()], bump = config.bump)]
    pub config: Box<Account<'info, GuardConfig>>,
    /// CHECK: owner + layout checked; writable for config_transaction_execute
    #[account(mut)]
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: owner + layout checked
    #[account(mut)]
    pub proposal: UncheckedAccount<'info>,
    /// CHECK: owner pinned, layout parsed, hash compared with review record
    #[account(owner = SQUADS_ID)]
    pub transaction: UncheckedAccount<'info>,
    /// writable since F15 (12-12): a block is written on it
    #[account(mut, seeds = [SEED_REVIEW, config.key().as_ref(), &tx_index.to_le_bytes()], bump = record.bump, has_one = config)]
    pub record: Account<'info, ReviewRecord>,
    /// CHECK: PDA signer
    #[account(seeds = [SEED_SIGNER, multisig.key().as_ref()], bump = config.signer_bump)]
    pub guard_signer: UncheckedAccount<'info>,
    /// CHECK: address pinned
    #[account(address = SQUADS_ID)]
    pub squads_program: UncheckedAccount<'info>,
    /// CHECK: the real instructions sysvar (fake-sysvar pitfall, Wormhole 2022)
    #[account(address = IX_SYSVAR_ID)]
    pub instructions: UncheckedAccount<'info>,
    /// F16 (12-12): whoever calls execute; pays the rent when a config proposal grows the multisig
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
    #[account(mut, seeds = [SEED_BOOK, multisig.key().as_ref()], bump = config.book_bump)]
    pub book: AccountLoader<'info, GuardBook>,
}

#[derive(Accounts)]
#[instruction(tx_index: u64)]
pub struct CloseRecord<'info> {
    /// CHECK: this guard's config PDA for `multisig`; may already be closed (after exit)
    #[account(seeds = [SEED_GUARD, multisig.key().as_ref()], bump)]
    pub config: UncheckedAccount<'info>,
    /// CHECK: only its key is used (seeds)
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: the Squads proposal PDA of this index; read when it still exists
    #[account(seeds = [b"multisig", multisig.key().as_ref(), b"transaction", &tx_index.to_le_bytes(), b"proposal"], bump, seeds::program = SQUADS_ID)]
    pub proposal: UncheckedAccount<'info>,
    #[account(mut, close = payer, seeds = [SEED_REVIEW, config.key().as_ref(), &tx_index.to_le_bytes()], bump = record.bump,
              constraint = record.config == config.key() @ GuardError::Mismatch)]
    pub record: Account<'info, ReviewRecord>,
    /// CHECK: receives the rent; must be the payer stored in the record
    #[account(mut, address = record.payer @ GuardError::Mismatch)]
    pub payer: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CloseConfig<'info> {
    #[account(mut, close = payer, seeds = [SEED_GUARD, config.multisig.as_ref()], bump = config.bump)]
    pub config: Box<Account<'info, GuardConfig>>,
    #[account(mut, close = payer, seeds = [SEED_BOOK, config.multisig.as_ref()], bump = config.book_bump)]
    pub book: AccountLoader<'info, GuardBook>,
    /// CHECK: receives the rent; must be the install payer stored in the config
    #[account(mut, address = config.payer @ GuardError::Mismatch)]
    pub payer: UncheckedAccount<'info>,
}

#[derive(Accounts)]
#[instruction(tx_index: u64)]
pub struct RequestCancel<'info> {
    /// a Vote member of the outer multisig other than the guard (checked in the handler)
    pub customer: Signer<'info>,
    #[account(mut, seeds = [SEED_GUARD, multisig.key().as_ref()], bump = config.bump)]
    pub config: Box<Account<'info, GuardConfig>>,
    /// CHECK: owner + layout checked; key bound by config seeds
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: owner + layout checked, index compared, must be Approved
    pub proposal: UncheckedAccount<'info>,
    #[account(mut, seeds = [SEED_REVIEW, config.key().as_ref(), &tx_index.to_le_bytes()], bump = record.bump, has_one = config)]
    pub record: Account<'info, ReviewRecord>,
}

#[derive(Accounts)]
#[instruction(tx_index: u64)]
pub struct CancelProposal<'info> {
    #[account(mut, seeds = [SEED_GUARD, multisig.key().as_ref()], bump = config.bump)]
    pub config: Box<Account<'info, GuardConfig>>,
    #[account(seeds = [SEED_REVIEW, config.key().as_ref(), &tx_index.to_le_bytes()], bump = record.bump, has_one = config)]
    pub record: Account<'info, ReviewRecord>,
    /// CHECK: owner + layout checked; key bound by config seeds
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: owner + layout checked, index compared
    #[account(mut)]
    pub proposal: UncheckedAccount<'info>,
    /// CHECK: PDA signer
    #[account(mut, seeds = [SEED_SIGNER, multisig.key().as_ref()], bump = config.signer_bump)]
    pub guard_signer: UncheckedAccount<'info>,
    /// CHECK: address pinned
    #[account(address = SQUADS_ID)]
    pub squads_program: UncheckedAccount<'info>,
}

/// Exit request and cancel (12-03): signed by a customer member, checked in the handler.
#[derive(Accounts)]
pub struct ExitAuth<'info> {
    pub customer: Signer<'info>,
    #[account(mut, seeds = [SEED_GUARD, multisig.key().as_ref()], bump = config.bump)]
    pub config: Box<Account<'info, GuardConfig>>,
    /// CHECK: owner + layout checked; key bound by config seeds
    pub multisig: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct PolicyAuth<'info> {
    pub policy_authority: Signer<'info>,
    #[account(mut, has_one = policy_authority)]
    pub config: Box<Account<'info, GuardConfig>>,
}

#[account]
#[derive(InitSpace)]
pub struct RotationApproval {
    pub msg_hash: [u8; 32],
    pub expires_at: i64,
}

#[derive(Accounts)]
#[instruction(tx_index: u64)]
pub struct RegisterRotation<'info> {
    #[account(mut)]
    pub policy_authority: Signer<'info>,
    #[account(has_one = policy_authority)]
    pub config: Box<Account<'info, GuardConfig>>,
    /// CHECK: canonical Squads vault transaction for this guard's multisig and index.
    #[account(owner = SQUADS_ID, seeds = [b"multisig", config.multisig.as_ref(), b"transaction", &tx_index.to_le_bytes()], bump, seeds::program = SQUADS_ID)]
    pub transaction: UncheckedAccount<'info>,
    #[account(init, payer = policy_authority, space = 8 + RotationApproval::INIT_SPACE,
              seeds = [SEED_ROTATION, config.key().as_ref(), &tx_index.to_le_bytes()], bump)]
    pub approval: Account<'info, RotationApproval>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(tx_index: u64)]
pub struct CloseRotation<'info> {
    #[account(mut)]
    pub policy_authority: Signer<'info>,
    #[account(has_one = policy_authority)]
    pub config: Box<Account<'info, GuardConfig>>,
    #[account(mut, close = policy_authority, seeds = [SEED_ROTATION, config.key().as_ref(), &tx_index.to_le_bytes()], bump)]
    pub approval: Account<'info, RotationApproval>,
}

#[derive(Accounts)]
#[instruction(tx_index: u64)]
pub struct ExitGuard<'info> {
    #[account(mut, seeds = [SEED_GUARD, multisig.key().as_ref()], bump = config.bump)]
    pub config: Box<Account<'info, GuardConfig>>,
    /// CHECK: owner + layout checked; writable for config_transaction_execute
    #[account(mut)]
    pub multisig: UncheckedAccount<'info>,
    /// CHECK: owner + layout checked
    #[account(mut)]
    pub proposal: UncheckedAccount<'info>,
    /// CHECK: owner pinned, must be a config transaction, parsed
    #[account(owner = SQUADS_ID)]
    pub transaction: UncheckedAccount<'info>,
    /// CHECK: PDA signer
    #[account(mut, seeds = [SEED_SIGNER, multisig.key().as_ref()], bump = config.signer_bump)]
    pub guard_signer: UncheckedAccount<'info>,
    /// CHECK: address pinned
    #[account(address = SQUADS_ID)]
    pub squads_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ApplyPolicy<'info> {
    #[account(mut)]
    pub config: Box<Account<'info, GuardConfig>>,
}

#[event]
pub struct GuardVerdict {
    pub multisig: Pubkey,
    pub tx_index: u64,
    /// 0 review, 1 execute (hash chain stages: 2 exit, 3 cancel vote, 4 cancel request)
    pub stage: u8,
    /// 0 Allow, 1 Hold, 2 Reject, 3 Unverifiable
    pub verdict: u8,
    pub reason: u8,
    pub observed: Vec<u8>,
    pub record_seq: u64,
    pub record_hash: [u8; 32],
}

#[event]
pub struct PolicyLoosenPending {
    pub config: Pubkey,
    pub eta: i64,
    pub expires_at: i64,
}

/// F2 (12-12): a replacement or protocol registration waits (announced like a loosening)
#[event]
pub struct ChangeProposed {
    pub config: Pubkey,
    pub kind: u8,
    pub key: Pubkey,
    pub protocol: ProtocolEntry,
    pub eta: i64,
    pub expires_at: i64,
}

#[event]
pub struct ChangeApplied {
    pub config: Pubkey,
    pub kind: u8,
    pub key: Pubkey,
    pub protocol: ProtocolEntry,
}

#[event]
pub struct ChangeCancelled {
    pub config: Pubkey,
    pub kind: u8,
}

#[event]
pub struct ProtocolRemoved {
    pub config: Pubkey,
    pub program: Pubkey,
    pub disc: [u8; 8],
}

/// F14 (12-12)
#[event]
pub struct RecordClosed {
    pub config: Pubkey,
    pub tx_index: u64,
    pub payer: Pubkey,
}

/// F14 (12-12): the last hash chain values, announced as the config closes
#[event]
pub struct ConfigClosed {
    pub multisig: Pubkey,
    pub record_seq: u64,
    pub record_hash: [u8; 32],
    pub payer: Pubkey,
}

#[event]
pub struct PolicyTightened {
    pub config: Pubkey,
    pub policy: PolicyData,
}

#[event]
pub struct ExitRequested {
    pub config: Pubkey,
    pub ready_at: i64,
    pub expires_at: i64,
}

#[event]
pub struct ExitCancelled {
    pub config: Pubkey,
}

#[event]
pub struct CancelRequested {
    pub multisig: Pubkey,
    pub tx_index: u64,
    /// the customer member who asked
    pub by: Pubkey,
    pub record_seq: u64,
    pub record_hash: [u8; 32],
}

#[event]
pub struct GuardCancelVoted {
    pub multisig: Pubkey,
    pub tx_index: u64,
    pub record_seq: u64,
    pub record_hash: [u8; 32],
}

#[event]
pub struct GuardExited {
    pub multisig: Pubkey,
    pub tx_index: u64,
    pub record_seq: u64,
    pub record_hash: [u8; 32],
}

/// The policy authority registered a program authority rotation for one proposal (12-04).
#[event]
pub struct RotationRegistered {
    pub config: Pubkey,
    pub tx_index: u64,
    pub registrar: Pubkey,
    pub msg_hash: [u8; 32],
    pub expires_at: i64,
}

/// The policy authority closed a rotation receipt: revoked before use, or rent back after (12-04).
#[event]
pub struct RotationClosed {
    pub config: Pubkey,
    pub tx_index: u64,
    pub registrar: Pubkey,
    pub msg_hash: [u8; 32],
    pub expires_at: i64,
}

#[error_code]
pub enum GuardError {
    #[msg("outer multisig does not satisfy structure B invariants")]
    InstallInvariant,
    #[msg("policy outside its bounds: below a hard floor, or policy delay above exit delay")]
    BelowFloor,
    #[msg("too many protocol entries")]
    TooManyProtocols,
    #[msg("account not owned by Squads v4")]
    NotSquads,
    #[msg("cannot parse Squads account")]
    Unparseable,
    #[msg("multisig / index mismatch")]
    Mismatch,
    #[msg("proposal not Active")]
    NotActive,
    #[msg("proposal not Approved")]
    NotApproved,
    #[msg("no pending policy")]
    NoPending,
    #[msg("delay not elapsed")]
    HoldNotElapsed,
    #[msg("exit already requested")]
    ExitAlreadyRequested,
    #[msg("exit not requested or exit delay not elapsed")]
    ExitNotReady,
    #[msg("not a valid exit config transaction")]
    ExitInvalid,
    #[msg("config transaction removes the guard: only the exit path may vote on it")]
    UseExitPath,
    #[msg("signer is not a customer member (Vote, not the guard) of the outer multisig")]
    NotCustomer,
    #[msg("install needs a multisig that never had a proposal (transaction_index 0)")]
    NotFresh,
    #[msg("pass the message's address lookup table accounts first, in lookup order")]
    LookupTablesMissing,
    #[msg("no customer member asked to cancel this proposal (request_cancel)")]
    CancelNotRequested,
    #[msg("proposal does not match the approved program authority rotation or expiry")]
    RotationOrderMismatch,
    #[msg("policy value out of range (auth_response must be 0, 1 or 2)")]
    PolicyValueInvalid,
    #[msg("install needs time_lock 0 on the outer multisig (the exit path approves and executes at once)")]
    TimeLockNotZero,
    #[msg("waiting change expired: make it again")]
    PendingExpired,
    #[msg("protocol entry already registered")]
    ProtocolExists,
    #[msg("protocol entry not registered")]
    ProtocolNotFound,
    #[msg("proposal not finished (Executed, Rejected, Cancelled or closed)")]
    ProposalNotFinished,
    #[msg("the guard has not exited this multisig")]
    NotExited,
    #[msg("rotation receipt would live longer than the hold plus one exit delay")]
    RotationTooLong,
    #[msg("a protocol registration or a destination registration is already waiting: cancel it first")]
    PendingSlotBusy,
    #[msg("apply_change(destination) needs the book account [\"book\", multisig] of this guard")]
    BookMismatch,
}

#[cfg(test)]
mod layout_sizes {
    //! The off-chain readers and encoders (kova_rules::guard_state, guard_ix) must match this
    //! program's layout byte for byte (12-12, layout 3).
    use super::*;
    use kova_rules::{guard_ix, guard_state};

    #[test]
    fn sizes_match_the_readers() {
        assert_eq!(8 + GuardConfig::INIT_SPACE, guard_state::GUARD_CONFIG_LEN);
        assert_eq!(8 + core::mem::size_of::<GuardBook>(), guard_state::GUARD_BOOK_LEN);
        assert_eq!(8 + ReviewRecord::INIT_SPACE, guard_state::REVIEW_RECORD_LEN);
        assert_eq!(ProtocolEntry::INIT_SPACE, 76);
        assert_eq!(MAX_PROTOCOLS, guard_state::MAX_PROTOCOLS);
    }

    #[test]
    fn encoder_matches_anchor_borsh() {
        let mut p = decide::Policy::demo();
        p.token_caps = vec![decide::TokenCap { mint: [7; 32], cap: 5, proof_threshold: 3 }];
        p.unlisted_token_proof = true;
        let mut caps = [TokenCapData::default(); TOKEN_CAP_LEN];
        caps[0] = TokenCapData { mint: Pubkey::new_from_array([7; 32]), cap: 5, proof_threshold: 3 };
        let pd = PolicyData {
            m_auth: 2, auth_response: 0, m_owner: 2, m_config: 2, m_proof: 2, m_cap: 2, delay_secs: p.delay_secs, exit_delay_secs: p.exit_delay_secs,
            min_time_lock: p.min_time_lock, proof_threshold: p.proof_threshold, cap_window_secs: p.cap_window_secs, cap_lamports: p.cap_lamports,
            new_dest_cap_lamports: p.new_dest_cap_lamports, m_token: 2, m_lookalike: 2, token_caps: caps, token_cap_count: 1, unlisted_token_proof: 1,
        };
        assert_eq!(pd.to_rules(), p);
        let proto = ProtocolEntry { program: Pubkey::new_from_array([9; 32]), disc: [1; 8], class: 3, amount_off: 8, dest_idx: 1, unit: UNIT_MINT, mint: Pubkey::new_from_array([7; 32]) };
        let args = InitArgs { policy: pd, policy_authority: Pubkey::new_from_array([2; 32]), attester: Pubkey::new_from_array([3; 32]), protocols: vec![proto] };
        let mut anchor_bytes = guard_ix::IX_INITIALIZE.to_vec();
        args.serialize(&mut anchor_bytes).unwrap();
        let wire = guard_ix::ProtocolWire { program: [9; 32], disc: [1; 8], class: 3, amount_off: 8, dest_idx: 1, unit: guard_ix::UNIT_MINT, mint: [7; 32] };
        assert_eq!(guard_ix::initialize_data(&p, &[2; 32], &[3; 32], &[wire]), anchor_bytes);
        let change = ChangeArgs { kind: CHANGE_ADD_PROTOCOL, key: Pubkey::new_from_array([4; 32]), protocol: proto };
        let mut cb = guard_ix::IX_PROPOSE_CHANGE.to_vec();
        change.serialize(&mut cb).unwrap();
        assert_eq!(guard_ix::propose_change_data(guard_ix::CHANGE_ADD_PROTOCOL, &[4; 32], &wire), cb);
        assert_eq!(&guard_ix::IX_INITIALIZE[..], &<instruction::Initialize as anchor_lang::Discriminator>::DISCRIMINATOR[..]);
        assert_eq!(&guard_ix::IX_EXECUTE[..], &<instruction::Execute as anchor_lang::Discriminator>::DISCRIMINATOR[..]);
        assert_eq!(&guard_ix::IX_CLOSE_RECORD[..], &<instruction::CloseRecord as anchor_lang::Discriminator>::DISCRIMINATOR[..]);
        assert_eq!(&guard_state::DISC_GUARD_BOOK[..], &<GuardBook as anchor_lang::Discriminator>::DISCRIMINATOR[..]);
    }
}

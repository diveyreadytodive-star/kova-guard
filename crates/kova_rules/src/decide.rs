//! Verdicts for vault transactions (content rules) and execute-time state rules.
//! Principles carried over to the chain layer: fail-closed, Observe → Enforce,
//! "violation" and "unverifiable" kept apart.

use crate::classify::{Action, AuthKind};
use crate::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Off = 0,
    Observe = 1,
    Enforce = 2,
}

impl Mode {
    pub fn from_u8(v: u8) -> Mode {
        match v {
            0 => Mode::Off,
            1 => Mode::Observe,
            _ => Mode::Enforce, // unknown => strictest
        }
    }
}

/// What M-AUTH does on a privileged change. User decision (spec v0.2 §10-4); both implemented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthResponse {
    Reject = 0,
    Delay = 1,
    RegisteredRotation = 2,
}

impl AuthResponse {
    pub fn from_wire(byte: u8) -> Self {
        match byte { 1 => Self::Delay, 2 => Self::RegisteredRotation, _ => Self::Reject }
    }

    /// Values a new policy may store (12-04 decision): 0..=2. Bytes 3..=255 stored by an
    /// earlier build keep reading as Reject through `from_wire`.
    pub fn wire_valid(byte: u8) -> bool {
        byte <= 2
    }

    fn strictness(self) -> u8 {
        match self { Self::Delay => 0, Self::RegisteredRotation => 1, Self::Reject => 2 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    pub m_auth: Mode,
    pub auth_response: AuthResponse,
    pub m_owner: Mode,
    pub m_config: Mode,
    pub m_proof: Mode,
    pub m_cap: Mode,
    /// M-TOKEN: SPL token delegate / authority / mint / close, token transfers to new accounts
    pub m_token: Mode,
    /// M-LOOKALIKE: payment to a new address that looks like one already paid (address poisoning)
    pub m_lookalike: Mode,
    /// Delay for Hold verdicts (seconds, counted from guard review).
    pub delay_secs: i64,
    /// Delay for removing the guard (exit path; availability).
    pub exit_delay_secs: i64,
    /// Minimum Squads time_lock the guard allows the outer multisig to set.
    pub min_time_lock: u32,
    /// Outflow total per tx above which an attester proof is required.
    pub proof_threshold: u64,
    pub cap_window_secs: i64,
    pub cap_lamports: u64,
    /// Separate, lower cap for destinations never seen before (Binance pattern).
    pub new_dest_cap_lamports: u64,
}

impl Policy {
    pub fn demo() -> Self {
        Policy {
            m_auth: Mode::Enforce,
            auth_response: AuthResponse::Reject,
            m_owner: Mode::Enforce,
            m_config: Mode::Enforce,
            m_proof: Mode::Enforce,
            m_cap: Mode::Enforce,
            m_token: Mode::Enforce,
            m_lookalike: Mode::Enforce,
            delay_secs: 60,
            exit_delay_secs: 7 * 24 * 3600,
            min_time_lock: 60,
            proof_threshold: 100_000_000_000, // 100 SOL
            cap_window_secs: 3600,
            cap_lamports: 1_000_000_000_000, // 1,000 SOL / h
            new_dest_cap_lamports: 50_000_000_000, // 50 SOL / h to unseen destinations
        }
    }

    /// true if `new` is at least as strict as `self` everywhere (tightening applies at once).
    /// The exit delay is left out of "tightening" (V1 H2, user decision 12-03): any change to
    /// it, longer too, waits like a loosening. Otherwise one immediate change to a huge exit
    /// delay would freeze the only way out.
    pub fn is_tightening_to(&self, new: &Policy) -> bool {
        let m = |a: Mode, b: Mode| (b as u8) >= (a as u8);
        m(self.m_auth, new.m_auth)
            && m(self.m_owner, new.m_owner)
            && m(self.m_config, new.m_config)
            && m(self.m_proof, new.m_proof)
            && m(self.m_cap, new.m_cap)
            && m(self.m_token, new.m_token)
            && m(self.m_lookalike, new.m_lookalike)
            && new.auth_response.strictness() >= self.auth_response.strictness()
            && new.delay_secs >= self.delay_secs
            && new.exit_delay_secs == self.exit_delay_secs
            && new.min_time_lock >= self.min_time_lock
            && new.proof_threshold <= self.proof_threshold
            && new.cap_window_secs >= self.cap_window_secs
            && new.cap_lamports <= self.cap_lamports
            && new.new_dest_cap_lamports <= self.new_dest_cap_lamports
    }
}

/// Hard floors that no policy change can go below (so a compromised policy authority
/// cannot simply switch the guard off after a delay).
pub const FLOOR_DELAY_SECS: i64 = 60;
pub const FLOOR_EXIT_DELAY_SECS: i64 = 24 * 3600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Floors {
    pub delay_secs: i64,
    pub exit_delay_secs: i64,
}

/// Production floors. The CLI, the web page and the default guard build use these.
pub const FLOORS: Floors = Floors { delay_secs: FLOOR_DELAY_SECS, exit_delay_secs: FLOOR_EXIT_DELAY_SECS };

/// Development mode (short waits) for tests only: the guard picks these with its `dev`
/// build feature, the harness with `KOVA_DEV=1`. Never for a production deploy.
pub const DEV_FLOORS: Floors = Floors { delay_secs: 10, exit_delay_secs: 120 };

/// Floors, plus one upper bound made of an existing value (V1 H2, 12-03): the policy
/// delay may not exceed the exit delay. Every tightening can then be loosened back within
/// at most the exit delay, so a tightening (cap 0, huge window) cannot freeze for good.
pub fn policy_within(p: &Policy, f: &Floors) -> bool {
    p.delay_secs >= f.delay_secs
        && p.exit_delay_secs >= f.exit_delay_secs
        && p.cap_window_secs > 0
        && p.delay_secs <= p.exit_delay_secs
}

pub fn policy_within_floors(p: &Policy) -> bool {
    policy_within(p, &FLOORS)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Reason {
    None = 0,
    AuthChange = 1,
    OwnerChange = 2,
    UnknownProgram = 3,
    UnknownInstruction = 4,
    Malformed = 5,
    AddressLookupTable = 6,
    CallsGuard = 7,
    CallsSquads = 8,
    ProofMissing = 9,
    ProofInvalid = 10,
    CapExceeded = 11,
    NewDestCapExceeded = 12,
    HoldNotElapsed = 13,
    ConfigRemovesGuardRequirement = 14,
    ConfigAddsExecutor = 15,
    ConfigSpendingLimit = 16,
    ConfigTimeLockTooLow = 17,
    ConfigUnparseable = 18,
    ContentChanged = 19,
    NotReviewed = 20,
    NotApproved = 21,
    TokenDelegate = 22,
    TokenAuthority = 23,
    TokenMint = 24,
    TokenNewDestNoProof = 25,
    Lookalike = 26,
    /// a message signer other than the vault and Squads ephemeral signers (V1 M1, V2-04(b), V2-05)
    ForeignSigner = 27,
    /// a vault proposal from before a config change (Squads marks it stale; V2-07)
    StaleProposal = 28,
    RotationApprovalRequired = 29,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    /// approve, but execution only after `delay` seconds from review
    Hold { delay: i64, reason: Reason },
    Reject(Reason),
    /// could not interpret → fail-closed reject, recorded separately from Reject
    Unverifiable(Reason),
}

impl Verdict {
    pub fn code(&self) -> u8 {
        match self {
            Verdict::Allow => 0,
            Verdict::Hold { .. } => 1,
            Verdict::Reject(_) => 2,
            Verdict::Unverifiable(_) => 3,
        }
    }
    pub fn reason(&self) -> Reason {
        match self {
            Verdict::Allow => Reason::None,
            Verdict::Hold { reason, .. } | Verdict::Reject(reason) | Verdict::Unverifiable(reason) => *reason,
        }
    }
    pub fn approves(&self) -> bool {
        matches!(self, Verdict::Allow | Verdict::Hold { .. })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub verdict: Verdict,
    /// violations seen by modules in Observe mode (recorded, not enforced)
    pub observed: Vec<Reason>,
    pub outflow_total: u64,
    pub outflows: Vec<(Key, u64)>,
    /// SPL token transfers: (destination token account, amount)
    pub token_outflows: Vec<(Key, u64)>,
    /// a registered protocol withdrawal of unknown size: needs the attester proof
    pub needs_proof: bool,
}

/// Stateless content decision for a vault transaction. `actions == None` means ALT present.
pub fn decide_vault(actions: Option<&[Action]>, p: &Policy) -> Decision {
    let mut observed = Vec::new();
    let mut outflows: Vec<(Key, u64)> = Vec::new();
    let mut total: u64 = 0;
    let mut token_outflows: Vec<(Key, u64)> = Vec::new();
    let mut needs_proof = false;
    let Some(actions) = actions else {
        return Decision { verdict: Verdict::Unverifiable(Reason::AddressLookupTable), observed, outflow_total: 0, outflows, token_outflows, needs_proof };
    };
    // strictest wins: Unverifiable > Reject > Hold > Allow
    let mut verdict = Verdict::Allow;
    let raise = |v: Verdict, cur: &mut Verdict| {
        let rank = |x: &Verdict| match x {
            Verdict::Allow => 0,
            Verdict::Hold { .. } => 1,
            Verdict::Reject(_) => 2,
            Verdict::Unverifiable(_) => 3,
        };
        if rank(&v) > rank(cur) {
            *cur = v;
        }
    };
    let apply = |mode: Mode, v: Verdict, cur: &mut Verdict, observed: &mut Vec<Reason>| match mode {
        Mode::Off => {}
        Mode::Observe => observed.push(v.reason()),
        Mode::Enforce => raise(v, cur),
    };
    for a in actions {
        match a {
            Action::Benign => {}
            Action::Outflow { to, lamports, .. } => {
                total = total.saturating_add(*lamports);
                match outflows.iter_mut().find(|(k, _)| k == to) {
                    Some((_, v)) => *v = v.saturating_add(*lamports),
                    None => outflows.push((*to, *lamports)),
                }
            }
            Action::TokenOutflow { to, amount, .. } => match token_outflows.iter_mut().find(|(k, _)| k == to) {
                Some((_, v)) => *v = v.saturating_add(*amount),
                None => token_outflows.push((*to, *amount)),
            },
            Action::ProtocolWithdrawUnknown { to } => {
                needs_proof = true;
                if !outflows.iter().any(|(k, _)| k == to) {
                    outflows.push((*to, 0));
                }
            }
            Action::TokenAuth { kind, .. } => {
                let v = match kind {
                    crate::classify::TokenAuthKind::Delegate => Verdict::Reject(Reason::TokenDelegate),
                    crate::classify::TokenAuthKind::SetAuthority | crate::classify::TokenAuthKind::CloseToOther => Verdict::Reject(Reason::TokenAuthority),
                    // minting is a normal job for some treasuries: follows the auth response
                    crate::classify::TokenAuthKind::Mint => match p.auth_response {
                        AuthResponse::Reject => Verdict::Reject(Reason::TokenMint),
                        AuthResponse::Delay | AuthResponse::RegisteredRotation => Verdict::Hold { delay: p.delay_secs, reason: Reason::TokenMint },
                    },
                };
                apply(p.m_token, v, &mut verdict, &mut observed);
            }
            Action::Auth { kind, .. } => {
                let v = match (p.auth_response, kind) {
                    // closing a program is never "delayed": irreversible
                    (_, AuthKind::ProgramClose) => Verdict::Reject(Reason::AuthChange),
                    (AuthResponse::RegisteredRotation, AuthKind::ProgramSetAuthority) if actions.len() == 1 =>
                        Verdict::Hold { delay: p.delay_secs, reason: Reason::RotationApprovalRequired },
                    (AuthResponse::RegisteredRotation, _) => Verdict::Reject(Reason::AuthChange),
                    (crate::decide::AuthResponse::Reject, _) => Verdict::Reject(Reason::AuthChange),
                    (crate::decide::AuthResponse::Delay, _) => Verdict::Hold { delay: p.delay_secs, reason: Reason::AuthChange },
                };
                apply(p.m_auth, v, &mut verdict, &mut observed);
            }
            Action::OwnerChange { .. } => apply(p.m_owner, Verdict::Reject(Reason::OwnerChange), &mut verdict, &mut observed),
            // not module-gated: structural fail-closed
            Action::CallsGuard => raise(Verdict::Unverifiable(Reason::CallsGuard), &mut verdict),
            Action::CallsSquads => raise(Verdict::Unverifiable(Reason::CallsSquads), &mut verdict),
            Action::Unknown { why, .. } => {
                let r = match why {
                    crate::classify::UnknownWhy::UnknownProgram => Reason::UnknownProgram,
                    crate::classify::UnknownWhy::UnknownInstruction => Reason::UnknownInstruction,
                    crate::classify::UnknownWhy::Malformed => Reason::Malformed,
                };
                raise(Verdict::Unverifiable(r), &mut verdict)
            }
        }
    }
    Decision { verdict, observed, outflow_total: total, outflows, token_outflows, needs_proof }
}

/// Rolling cap state kept in the guard config.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CapState {
    pub window_start: i64,
    pub spent: u64,
    pub spent_new_dest: u64,
}

/// Execute-time state rules: proof requirement and caps. Returns the new cap state or a reason.
/// `seen(k)` tells whether a destination was paid before by this guard.
pub fn check_execute(
    d: &Decision,
    p: &Policy,
    now: i64,
    cap: CapState,
    seen: &dyn Fn(&Key) -> bool,
    proof_ok: Option<bool>,
    observed: &mut Vec<Reason>,
) -> Result<CapState, Reason> {
    check_execute_fp(d, p, now, cap, seen, &|_| false, proof_ok, observed)
}

/// Same as `check_execute`, plus M-LOOKALIKE: `looks_like_seen(k)` tells whether an
/// unseen destination shows the same first/last 4 characters as a destination paid before.
#[allow(clippy::too_many_arguments)]
pub fn check_execute_fp(
    d: &Decision,
    p: &Policy,
    now: i64,
    cap: CapState,
    seen: &dyn Fn(&Key) -> bool,
    looks_like_seen: &dyn Fn(&Key) -> bool,
    proof_ok: Option<bool>,
    observed: &mut Vec<Reason>,
) -> Result<CapState, Reason> {
    check_execute_split(d, p, now, cap, seen, seen, looks_like_seen, proof_ok, observed)
}

/// Same as `check_execute_fp`, with separate "paid before" lists for SOL destinations
/// (wallets) and token destinations (token accounts). A SOL payment to X must not make
/// a later token transfer to X skip the M-TOKEN proof (V1 H3).
#[allow(clippy::too_many_arguments)]
pub fn check_execute_split(
    d: &Decision,
    p: &Policy,
    now: i64,
    cap: CapState,
    seen_sol: &dyn Fn(&Key) -> bool,
    seen_token: &dyn Fn(&Key) -> bool,
    looks_like_seen: &dyn Fn(&Key) -> bool,
    proof_ok: Option<bool>,
    observed: &mut Vec<Reason>,
) -> Result<CapState, Reason> {
    let gate = |mode: Mode, r: Reason, observed: &mut Vec<Reason>| -> Result<(), Reason> {
        match mode {
            Mode::Enforce => Err(r),
            Mode::Observe => {
                observed.push(r);
                Ok(())
            }
            Mode::Off => Ok(()),
        }
    };
    // M-LOOKALIKE (address poisoning): checked first, a proof must not launder it
    let unseen = d.outflows.iter().filter(|(k, _)| !seen_sol(k)).chain(d.token_outflows.iter().filter(|(k, _)| !seen_token(k)));
    for (k, _) in unseen {
        if looks_like_seen(k) {
            gate(p.m_lookalike, Reason::Lookalike, observed)?;
        }
    }
    // M-TOKEN: token transfers to a token account never paid tokens before need the attester proof
    if d.token_outflows.iter().any(|(k, _)| !seen_token(k)) && proof_ok != Some(true) {
        gate(p.m_token, Reason::TokenNewDestNoProof, observed)?;
    }
    // M-PROOF (a protocol withdrawal of unknown size always counts as "above the threshold")
    if d.outflow_total > p.proof_threshold || d.needs_proof {
        let r = match proof_ok {
            None => Some(Reason::ProofMissing),
            Some(false) => Some(Reason::ProofInvalid),
            Some(true) => None,
        };
        if let Some(r) = r {
            match p.m_proof {
                Mode::Enforce => return Err(r),
                Mode::Observe => observed.push(r),
                Mode::Off => {}
            }
        }
    }
    // M-CAP
    let mut c = cap;
    if now.saturating_sub(c.window_start) >= p.cap_window_secs {
        c = CapState { window_start: now, spent: 0, spent_new_dest: 0 };
    }
    // A payment that needed the attester proof (M-PROOF) and passed it is exempt from the
    // new-destination cap, and its amount is not added to the new-destination total
    // (user decision 12-03 "증명이면 면제"). The hourly total cap still applies. A proof
    // attached to an amount below the proof threshold exempts nothing (M7(a) stays closed).
    let proven = (d.outflow_total > p.proof_threshold || d.needs_proof) && proof_ok == Some(true);
    let new_dest: u64 = if proven {
        0
    } else {
        d.outflows.iter().filter(|(k, _)| !seen_sol(k)).map(|(_, v)| *v).fold(0u64, |a, b| a.saturating_add(b))
    };
    let spent = c.spent.saturating_add(d.outflow_total);
    let spent_new = c.spent_new_dest.saturating_add(new_dest);
    let cap_violation = if spent > p.cap_lamports {
        Some(Reason::CapExceeded)
    } else if spent_new > p.new_dest_cap_lamports {
        Some(Reason::NewDestCapExceeded)
    } else {
        None
    };
    if let Some(r) = cap_violation {
        match p.m_cap {
            Mode::Enforce => return Err(r),
            Mode::Observe => observed.push(r),
            Mode::Off => {}
        }
    }
    c.spent = spent;
    c.spent_new_dest = spent_new;
    Ok(c)
}

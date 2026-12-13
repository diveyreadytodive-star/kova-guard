//! Structure B invariants (outer 2-of-2: customer multisig vault + guard, guard sole executor)
//! and decisions for config transactions on the outer multisig.

use crate::decide::{Mode, Policy, Reason, Verdict};
use crate::squads::{ConfigAction, Member, Multisig, PERM_EXECUTE, PERM_INITIATE, PERM_VOTE};
use crate::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallError {
    /// config_authority set: authority alone changes members/threshold (Squads multisig_config.rs)
    Controlled,
    GuardNotMember,
    GuardLacksVote,
    GuardLacksExecute,
    /// guard must not be able to start proposals on its own
    GuardCanInitiate,
    /// someone else can execute → executions could skip the guard
    OtherExecutor,
    /// others can reach threshold without the guard → a guard reject has no effect
    GuardNotRequired,
}

pub fn check_outer(ms: &Multisig, guard: &Key) -> Result<(), InstallError> {
    check_members(ms.is_autonomous(), ms.threshold, &ms.members, guard)
}

fn check_members(autonomous: bool, threshold: u16, members: &[Member], guard: &Key) -> Result<(), InstallError> {
    if !autonomous {
        return Err(InstallError::Controlled);
    }
    let g = members.iter().find(|m| &m.key == guard).ok_or(InstallError::GuardNotMember)?;
    if g.mask & PERM_VOTE == 0 {
        return Err(InstallError::GuardLacksVote);
    }
    if g.mask & PERM_EXECUTE == 0 {
        return Err(InstallError::GuardLacksExecute);
    }
    if g.mask & PERM_INITIATE != 0 {
        return Err(InstallError::GuardCanInitiate);
    }
    if members.iter().any(|m| &m.key != guard && m.mask & PERM_EXECUTE != 0) {
        return Err(InstallError::OtherExecutor);
    }
    let other_voters = members.iter().filter(|m| &m.key != guard && m.mask & PERM_VOTE != 0).count();
    if other_voters >= threshold as usize {
        return Err(InstallError::GuardNotRequired);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitError {
    /// the config transaction does not take the guard out of the multisig
    NotRemovingGuard,
    /// only member / threshold / time_lock changes are allowed on the exit path
    UnsupportedAction,
    /// the multisig left behind could not operate (Squads invariant: a proposer, an
    /// executor, a voter, 1 <= threshold <= voters) → funds would stay locked
    NotOperable,
    /// the exit would bring in a key that was not a member before (V1 M3, 12-03): leaving
    /// hands the multisig back to its existing members, never to a new key
    AddsNewMember,
}

/// Exit path (user decision 2026-12-01: immutable guard + permissionless exit).
/// Deliberately independent of every module, the classifier, caps and proofs, so a bug
/// in those cannot block leaving. Only checks that the guard is removed and that the
/// multisig left behind can still run on its own.
pub fn check_exit(ms: &Multisig, actions: &[ConfigAction], guard: &Key) -> Result<(), ExitError> {
    let mut members = ms.members.clone();
    let mut threshold = ms.threshold;
    let mut removes_guard = false;
    for a in actions {
        match a {
            ConfigAction::AddMember(m) => {
                if &m.key == guard {
                    return Err(ExitError::NotRemovingGuard);
                }
                // re-adding an existing member (to change its permissions) is fine
                if ms.member(&m.key).is_none() {
                    return Err(ExitError::AddsNewMember);
                }
                members.retain(|x| x.key != m.key);
                members.push(m.clone());
            }
            ConfigAction::RemoveMember(k) => {
                if k == guard {
                    removes_guard = true;
                }
                members.retain(|x| &x.key != k);
            }
            ConfigAction::ChangeThreshold(t) => threshold = *t,
            ConfigAction::SetTimeLock(_) => {}
            _ => return Err(ExitError::UnsupportedAction),
        }
    }
    if !removes_guard || members.iter().any(|m| &m.key == guard) {
        return Err(ExitError::NotRemovingGuard);
    }
    let voters = members.iter().filter(|m| m.mask & PERM_VOTE != 0).count();
    let proposers = members.iter().filter(|m| m.mask & PERM_INITIATE != 0).count();
    let executors = members.iter().filter(|m| m.mask & PERM_EXECUTE != 0).count();
    if threshold == 0 || threshold as usize > voters || proposers == 0 || executors == 0 {
        return Err(ExitError::NotOperable);
    }
    Ok(())
}

/// Decide on a config transaction against the outer multisig by simulating its actions.
pub fn decide_config(ms: &Multisig, actions: &[ConfigAction], guard: &Key, p: &Policy) -> (Verdict, Vec<Reason>) {
    let mut observed = Vec::new();
    let mut members = ms.members.clone();
    let mut threshold = ms.threshold;
    let mut removes_guard = false;
    let mut needs_hold = false;
    // who controls the multisig or receives its rent: waits the exit delay (V1 M5, V2-20, 12-03)
    let mut hands_over = false;
    let mut hard: Option<Reason> = None;

    for a in actions {
        match a {
            ConfigAction::AddMember(m) => {
                if m.mask & PERM_EXECUTE != 0 && &m.key != guard {
                    hard.get_or_insert(Reason::ConfigAddsExecutor);
                }
                members.retain(|x| x.key != m.key);
                members.push(m.clone());
                needs_hold = true;
            }
            ConfigAction::RemoveMember(k) => {
                if k == guard {
                    removes_guard = true;
                }
                members.retain(|x| &x.key != k);
                needs_hold = true;
            }
            ConfigAction::ChangeThreshold(t) => {
                if *t < threshold {
                    needs_hold = true;
                }
                threshold = *t;
            }
            // F4 (12-12): the exit path approves and executes in one instruction, which Squads
            // refuses while time_lock > 0. So the outer multisig keeps time_lock 0 (initialize
            // requires it) and a proposal raising it is refused in every mode: it would lock
            // the customer in. Lowering (an older install) waits like a weaker setting.
            // `min_time_lock` no longer applies (kept in the policy layout).
            ConfigAction::SetTimeLock(t) => {
                if *t > ms.time_lock {
                    hard.get_or_insert(Reason::TimeLockRaise);
                } else if *t < ms.time_lock {
                    needs_hold = true;
                }
            }
            // spending limits skip threshold and time_lock entirely (spending_limit_use.rs)
            ConfigAction::AddSpendingLimit { .. } => {
                hard.get_or_insert(Reason::ConfigSpendingLimit);
            }
            ConfigAction::RemoveSpendingLimit(_) => {}
            ConfigAction::SetRentCollector(k) => {
                if k.is_some() {
                    hands_over = true;
                }
            }
        }
    }
    // A change of the member set (a key added or removed, guard aside) hands control to
    // other keys, like an exit to a new key. It waits the exit delay, not the policy delay
    // (V1 M5: swapping the customer member took only 60 s). Permission changes of the same
    // keys keep the policy delay.
    let keys = |ms: &[Member]| {
        let mut v: Vec<Key> = ms.iter().filter(|m| &m.key != guard).map(|m| m.key).collect();
        v.sort();
        v
    };
    if keys(&ms.members) != keys(&members) {
        hands_over = true;
    }

    // Exit path: removing the guard is allowed only after the long exit delay (availability).
    if removes_guard && hard.is_none() {
        return (Verdict::Hold { delay: p.exit_delay_secs, reason: Reason::ConfigRemovesGuardRequirement }, observed);
    }
    if hard.is_none() && check_members(true, threshold, &members, guard).is_err() {
        hard = Some(Reason::ConfigRemovesGuardRequirement);
    }
    let v = if let Some(r) = hard {
        Verdict::Reject(r)
    } else if hands_over {
        Verdict::Hold { delay: p.exit_delay_secs.max(p.delay_secs), reason: Reason::AuthChange }
    } else if needs_hold {
        Verdict::Hold { delay: p.delay_secs, reason: Reason::AuthChange }
    } else {
        Verdict::Allow
    };
    // In every mode (V1b B-H1, 12-03): never approve a change that removes the guard's own
    // requirement or adds another executor. Either would let executions skip the guard and
    // silently disable every other module. Observe used to approve them (weaker than Off).
    // F4 (12-12): nor one that raises time_lock (it would break the exit path for good).
    // F16 (12-12): nor a spending limit. It lets a key spend without any proposal, so it
    // skips the guard like another executor. Before F16 the guard's config CPI had no rent
    // payer, so Squads could not create the limit account and Observe was safe by accident.
    if matches!(v, Verdict::Reject(Reason::ConfigRemovesGuardRequirement) | Verdict::Reject(Reason::ConfigAddsExecutor) | Verdict::Reject(Reason::TimeLockRaise) | Verdict::Reject(Reason::ConfigSpendingLimit)) {
        return (v, observed);
    }
    // In every mode (V1b B-M1): handing the multisig or its rent to other keys waits the exit
    // delay. Otherwise loosening M-CONFIG (policy delay only) would undo the M5 and V2-20 fix.
    let floor = if hands_over { Verdict::Hold { delay: p.exit_delay_secs.max(p.delay_secs), reason: Reason::AuthChange } } else { Verdict::Allow };
    match p.m_config {
        Mode::Enforce => (v, observed),
        Mode::Observe => {
            if v != Verdict::Allow && v != floor {
                observed.push(v.reason());
            }
            (floor, observed)
        }
        Mode::Off => (floor, observed),
    }
}

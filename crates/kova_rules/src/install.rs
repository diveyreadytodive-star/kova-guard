//! Install readiness (12-04), kept apart from the score.
//!
//! The score says which incident types a setup is open to. This says whether the KOVA
//! guard can be installed on this very multisig right now, using the same conditions the
//! guard's `initialize` checks (structure B, a customer Vote member, transaction_index 0)
//! plus the CLI's required step (no spending limit, confirmed by a successful lookup).
//! A lookup that failed never counts as "nothing there": the answer is then Unknown.
//!
//! Off-chain only: not compiled into the guard program.

use crate::config::{check_outer, InstallError};
use crate::scorer::{Report, Severity};
use crate::squads::{Multisig, PERM_VOTE};
use crate::Key;

/// Outcome of one required lookup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lookup {
    Checked,
    Failed,
}

/// What the reader saw about the guard on this multisig.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardSeen {
    /// the guard signer PDA is not a member
    NotMember,
    /// the guard signer PDA is a member, its config account does not exist (yet)
    ConfigMissing,
    /// member and config account owned by the guard program
    Installed,
    /// member, but reading the config account failed
    Unknown,
}

impl GuardSeen {
    pub fn as_str(self) -> &'static str {
        match self {
            GuardSeen::NotMember => "not_member",
            GuardSeen::ConfigMissing => "config_missing",
            GuardSeen::Installed => "installed",
            GuardSeen::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallState {
    /// the guard's `initialize` can run on this multisig now
    Ready,
    /// a guard is installed and nothing found blocks it
    Installed,
    /// something found blocks a direct install (or defeats an installed guard)
    Blocked,
    /// a required lookup failed; nothing found blocks it, but it cannot be judged
    Unknown,
}

impl InstallState {
    pub fn as_str(self) -> &'static str {
        match self {
            InstallState::Ready => "ready",
            InstallState::Installed => "installed",
            InstallState::Blocked => "blocked",
            InstallState::Unknown => "unknown",
        }
    }
    /// true for the states that end `kova score` with exit code 0
    pub fn ok(self) -> bool {
        matches!(self, InstallState::Ready | InstallState::Installed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallReason {
    /// a Critical scorer rule fired (S-CTRL, S-SPEND)
    Critical,
    /// structure B invariant fails (same check as `initialize`, error 6000 InstallInvariant)
    NotStructureB(InstallError),
    /// the multisig already made proposals: `initialize` refuses with 6015 NotFresh
    NotFresh(u64),
    /// no Vote member other than the guard: `initialize` refuses with 6014 NotCustomer
    NoCustomer,
    /// time_lock above 0 (F4, 12-12): `initialize` refuses with TimeLockNotZero, since the
    /// guard's exit path cannot run on such a multisig
    TimeLockNotZero(u32),
    /// the spending limit lookup failed
    SpendingLimitUnknown,
    /// the guard config lookup failed
    GuardUnknown,
}

impl InstallReason {
    pub fn code(self) -> &'static str {
        match self {
            InstallReason::Critical => "critical",
            InstallReason::NotStructureB(_) => "not_structure_b",
            InstallReason::NotFresh(_) => "not_fresh",
            InstallReason::NoCustomer => "no_customer",
            InstallReason::TimeLockNotZero(_) => "time_lock_not_zero",
            InstallReason::SpendingLimitUnknown => "spending_limit_unknown",
            InstallReason::GuardUnknown => "guard_unknown",
        }
    }

    pub fn text(self) -> String {
        match self {
            InstallReason::Critical => "치명 항목이 있어요. 먼저 고쳐야 해요.".into(),
            InstallReason::NotStructureB(InstallError::GuardNotMember) => {
                "가드 서명자가 이 멀티시그의 멤버가 아니에요. 이 계정에는 바로 설치할 수 없고, 가드를 멤버로 넣은 새 멀티시그가 필요해요.".into()
            }
            InstallReason::NotStructureB(InstallError::Controlled) => "config_authority가 있어 구조 B가 아니에요.".into(),
            InstallReason::NotStructureB(e) => format!("구조 B 조건을 만족하지 않아요 ({e:?}). 가드 initialize가 거부해요."),
            InstallReason::NotFresh(n) => format!(
                "안건 기록이 있어요(transaction_index {n}). 가드 initialize가 6015(NotFresh)로 거부해요. 새 멀티시그를 만들어 자산을 옮긴 뒤 설치하세요."
            ),
            InstallReason::NoCustomer => "가드 말고 투표 권한을 가진 고객 멤버가 없어요. 가드 initialize가 6014(NotCustomer)로 거부해요.".into(),
            InstallReason::TimeLockNotZero(t) => format!(
                "time_lock이 {t}초예요. 가드의 탈출은 승인과 실행을 한 명령에서 하므로 time_lock 0이 필요해요. 가드 initialize가 TimeLockNotZero로 거부해요."
            ),
            InstallReason::SpendingLimitUnknown => {
                "지출 한도(spending limit)를 확인하지 못해 설치 가능 여부를 판단할 수 없어요. 다시 시도하거나 다른 RPC를 쓰세요.".into()
            }
            InstallReason::GuardUnknown => "가드 설정 계정을 읽지 못해 가드 설치 여부를 확인하지 못했어요.".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallCheck {
    pub state: InstallState,
    /// every reason found, blocking ones first
    pub reasons: Vec<InstallReason>,
}

/// `report` must come from `scorer::score` on the same snapshot.
pub fn install_check(ms: &Multisig, guard_signer: &Key, report: &Report, guard: GuardSeen, spending_limits: Lookup) -> InstallCheck {
    let mut blocked = Vec::new();
    let mut unknown = Vec::new();
    if report.findings.iter().any(|f| f.rule.severity == Severity::Critical) {
        blocked.push(InstallReason::Critical);
    }
    if let Err(e) = check_outer(ms, guard_signer) {
        blocked.push(InstallReason::NotStructureB(e));
    }
    // initialize-only conditions: they matter only while no guard is installed. With the
    // guard state unknown, an existing proposal is not by itself a blocker.
    if matches!(guard, GuardSeen::NotMember | GuardSeen::ConfigMissing) {
        if ms.transaction_index > 0 {
            blocked.push(InstallReason::NotFresh(ms.transaction_index));
        }
        let customer = ms.members.iter().any(|m| &m.key != guard_signer && m.mask & PERM_VOTE != 0);
        if !customer {
            blocked.push(InstallReason::NoCustomer);
        }
        if ms.time_lock > 0 {
            blocked.push(InstallReason::TimeLockNotZero(ms.time_lock));
        }
    }
    if spending_limits == Lookup::Failed {
        unknown.push(InstallReason::SpendingLimitUnknown);
    }
    if guard == GuardSeen::Unknown {
        unknown.push(InstallReason::GuardUnknown);
    }
    let state = if !blocked.is_empty() {
        InstallState::Blocked
    } else if !unknown.is_empty() {
        InstallState::Unknown
    } else if guard == GuardSeen::Installed {
        InstallState::Installed
    } else {
        InstallState::Ready
    };
    blocked.extend(unknown);
    InstallCheck { state, reasons: blocked }
}

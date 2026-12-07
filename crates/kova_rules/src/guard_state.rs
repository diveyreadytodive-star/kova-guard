//! Read-only views of the guard's own accounts (GuardConfig, ReviewRecord) for monitoring
//! tools (`kova watch`, 12-03). The layout follows `programs/kova_guard/src/lib.rs` as of the
//! 12-03 fixes; an account of another build has another size and is reported as such.

use crate::borsh::{ParseError, Reader};
use crate::Key;

/// sha256("account:GuardConfig")[..8]
pub const DISC_GUARD_CONFIG: [u8; 8] = [0x5f, 0xaf, 0x76, 0x32, 0xc1, 0x71, 0x25, 0xfa];
/// sha256("account:ReviewRecord")[..8]
pub const DISC_REVIEW_RECORD: [u8; 8] = [0x62, 0xa5, 0xa3, 0x1f, 0xc6, 0xf8, 0x8f, 0x67];
/// account sizes of this layout (8 + InitSpace)
pub const GUARD_CONFIG_LEN: usize = 1842;
pub const REVIEW_RECORD_LEN: usize = 133;

const SEEN_LEN: usize = 16;
const GONE_LEN: usize = 48;
const MAX_PROTOCOLS: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyView {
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
}

fn policy(r: &mut Reader) -> Result<PolicyView, ParseError> {
    Ok(PolicyView {
        m_auth: r.u8()?,
        auth_response: r.u8()?,
        m_owner: r.u8()?,
        m_config: r.u8()?,
        m_proof: r.u8()?,
        m_cap: r.u8()?,
        delay_secs: r.i64()?,
        exit_delay_secs: r.i64()?,
        min_time_lock: r.u32()?,
        proof_threshold: r.u64()?,
        cap_window_secs: r.i64()?,
        cap_lamports: r.u64()?,
        new_dest_cap_lamports: r.u64()?,
        m_token: r.u8()?,
        m_lookalike: r.u8()?,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardView {
    pub multisig: Key,
    pub policy_authority: Key,
    pub attester: Key,
    pub policy: PolicyView,
    /// (pending policy, unix time from which `apply_policy` may run)
    pub pending: Option<(PolicyView, i64)>,
    pub cap_window_start: i64,
    pub cap_spent: u64,
    pub cap_spent_new_dest: u64,
    pub record_seq: u64,
    pub record_hash: [u8; 32],
    /// 0 = no exit requested; otherwise unix time from which `exit` may run
    pub exit_ready_at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewError {
    /// not a guard account of this layout (other size: another guard build)
    OtherLayout { len: usize },
    Parse(ParseError),
}

impl From<ParseError> for ViewError {
    fn from(e: ParseError) -> Self {
        ViewError::Parse(e)
    }
}

impl GuardView {
    pub fn parse(data: &[u8]) -> Result<Self, ViewError> {
        if data.len() != GUARD_CONFIG_LEN {
            return Err(ViewError::OtherLayout { len: data.len() });
        }
        let mut r = Reader::new(data);
        r.expect_disc(&DISC_GUARD_CONFIG)?;
        let multisig = r.key()?;
        let policy_authority = r.key()?;
        let attester = r.key()?;
        let _bump = r.u8()?;
        let _signer_bump = r.u8()?;
        let pol = policy(&mut r)?;
        let pending = if r.option_tag()? {
            let p = policy(&mut r)?;
            Some((p, r.i64()?))
        } else {
            None
        };
        let cap_window_start = r.i64()?;
        let cap_spent = r.u64()?;
        let cap_spent_new_dest = r.u64()?;
        r.take(32 * SEEN_LEN)?; // seen
        r.u8()?; // seen_next
        r.take(8 * SEEN_LEN)?; // seen_fp
        r.take(SEEN_LEN)?; // seen_kind
        r.take(8 * SEEN_LEN)?; // seen_sol_at
        r.take(12 * GONE_LEN)?; // gone
        r.u8()?; // gone_next
        r.take(43 * MAX_PROTOCOLS)?; // protocols
        r.u8()?; // protocol_count
        let record_seq = r.u64()?;
        let record_hash: [u8; 32] = r.take(32)?.try_into().unwrap();
        let exit_ready_at = r.i64()?;
        Ok(Self {
            multisig, policy_authority, attester, policy: pol, pending, cap_window_start, cap_spent,
            cap_spent_new_dest, record_seq, record_hash, exit_ready_at,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewView {
    pub config: Key,
    pub tx_index: u64,
    /// 0 vault, 1 config, 255 other
    pub kind: u8,
    pub reviewed_at: i64,
    /// 0 Allow, 1 Hold, 2 Reject, 3 Unverifiable
    pub verdict: u8,
    pub reason: u8,
    pub hold_until: i64,
    pub cancel_requested: bool,
}

impl ReviewView {
    pub fn parse(data: &[u8]) -> Result<Self, ViewError> {
        if data.len() != REVIEW_RECORD_LEN {
            return Err(ViewError::OtherLayout { len: data.len() });
        }
        let mut r = Reader::new(data);
        r.expect_disc(&DISC_REVIEW_RECORD)?;
        let config = r.key()?;
        let tx_index = r.u64()?;
        let kind = r.u8()?;
        r.take(32)?; // msg_hash
        r.take(32)?; // alt_hash
        let reviewed_at = r.i64()?;
        let verdict = r.u8()?;
        let reason = r.u8()?;
        let hold_until = r.i64()?;
        let _bump = r.u8()?;
        let cancel_requested = r.u8()? == 1;
        Ok(Self { config, tx_index, kind, reviewed_at, verdict, reason, hold_until, cancel_requested })
    }
}

/// sha256("account:RotationApproval")[..8] (12-04)
pub const DISC_ROTATION_APPROVAL: [u8; 8] = [132, 113, 214, 241, 199, 149, 174, 229];
/// 8 + msg_hash 32 + expires_at 8
pub const ROTATION_APPROVAL_LEN: usize = 48;

/// A program authority rotation receipt (`register_rotation`, 12-04). Seeds
/// `["rotation", config, tx_index]` under the guard program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RotationReceiptView {
    pub msg_hash: [u8; 32],
    pub expires_at: i64,
}

impl RotationReceiptView {
    pub fn parse(data: &[u8]) -> Result<Self, ViewError> {
        if data.len() != ROTATION_APPROVAL_LEN {
            return Err(ViewError::OtherLayout { len: data.len() });
        }
        let mut r = Reader::new(data);
        r.expect_disc(&DISC_ROTATION_APPROVAL)?;
        let msg_hash: [u8; 32] = r.take(32)?.try_into().unwrap();
        let expires_at = r.i64()?;
        Ok(Self { msg_hash, expires_at })
    }
}

/// Reason code name (decide::Reason), for display.
pub fn reason_name(r: u8) -> &'static str {
    match r {
        0 => "None",
        1 => "AuthChange",
        2 => "OwnerChange",
        3 => "UnknownProgram",
        4 => "UnknownInstruction",
        5 => "Malformed",
        6 => "AddressLookupTable",
        7 => "CallsGuard",
        8 => "CallsSquads",
        9 => "ProofMissing",
        10 => "ProofInvalid",
        11 => "CapExceeded",
        12 => "NewDestCapExceeded",
        13 => "HoldNotElapsed",
        14 => "ConfigRemovesGuardRequirement",
        15 => "ConfigAddsExecutor",
        16 => "ConfigSpendingLimit",
        17 => "ConfigTimeLockTooLow",
        18 => "ConfigUnparseable",
        19 => "ContentChanged",
        20 => "NotReviewed",
        21 => "NotApproved",
        22 => "TokenDelegate",
        23 => "TokenAuthority",
        24 => "TokenMint",
        25 => "TokenNewDestNoProof",
        26 => "Lookalike",
        27 => "ForeignSigner",
        28 => "StaleProposal",
        29 => "RotationApprovalRequired",
        _ => "?",
    }
}

pub fn verdict_name(v: u8) -> &'static str {
    match v {
        0 => "Allow",
        1 => "Hold",
        2 => "Reject",
        3 => "Unverifiable",
        _ => "?",
    }
}

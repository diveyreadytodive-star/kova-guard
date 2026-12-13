//! Read-only views of the guard's own accounts (GuardConfig, GuardBook, ReviewRecord) for
//! monitoring tools (`kova watch`, 12-03). The layout follows `programs/kova_guard/src/lib.rs`
//! as of the 12-12 fixes (layout 3); an account of another build has another size and is
//! reported as such.

use crate::borsh::{ParseError, Reader};
use crate::Key;

/// sha256("account:GuardConfig")[..8]
pub const DISC_GUARD_CONFIG: [u8; 8] = [0x5f, 0xaf, 0x76, 0x32, 0xc1, 0x71, 0x25, 0xfa];
/// sha256("account:ReviewRecord")[..8]
pub const DISC_REVIEW_RECORD: [u8; 8] = [0x62, 0xa5, 0xa3, 0x1f, 0xc6, 0xf8, 0x8f, 0x67];
/// sha256("account:GuardBook")[..8] (12-12)
pub const DISC_GUARD_BOOK: [u8; 8] = [16, 95, 149, 199, 70, 43, 86, 1];
/// account sizes of this layout (8 + InitSpace; the book is 8 + its repr(C) size)
pub const GUARD_CONFIG_LEN: usize = 2129;
pub const GUARD_BOOK_LEN: usize = 2400;
pub const REVIEW_RECORD_LEN: usize = 174;
/// sizes of the layout before 12-12 (build D and earlier): reported, not read
pub const GUARD_CONFIG_LEN_BUILD_D: usize = 1842;
pub const REVIEW_RECORD_LEN_BUILD_D: usize = 133;

const SEEN_LEN: usize = 16;
const GONE_LEN: usize = 48;
pub const MAX_PROTOCOLS: usize = 16;
const PROTOCOL_ENTRY_LEN: usize = 76;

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
    /// F8 (12-12): (mint, cap, proof threshold) in mint units
    pub token_caps: Vec<(Key, u64, u64)>,
    pub unlisted_token_proof: u8,
}

/// One PolicyData as the guard stores it (layout 3).
pub fn parse_policy(r: &mut Reader) -> Result<PolicyView, ParseError> {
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
        token_caps: {
            let mut caps = Vec::with_capacity(crate::decide::TOKEN_CAP_LEN);
            for _ in 0..crate::decide::TOKEN_CAP_LEN {
                caps.push((r.key()?, r.u64()?, r.u64()?));
            }
            let n = (r.u8()? as usize).min(crate::decide::TOKEN_CAP_LEN);
            caps.truncate(n);
            caps
        },
        unlisted_token_proof: r.u8()?,
    })
}

/// A registered protocol entry (ProtocolEntry).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolView {
    pub program: Key,
    pub disc: [u8; 8],
    pub class: u8,
    pub amount_off: u8,
    pub dest_idx: u8,
    pub unit: u8,
    pub mint: Key,
}

fn protocol(r: &mut Reader) -> Result<ProtocolView, ParseError> {
    Ok(ProtocolView {
        program: r.key()?,
        disc: r.take(8)?.try_into().unwrap(),
        class: r.u8()?,
        amount_off: r.u8()?,
        dest_idx: r.u8()?,
        unit: r.u8()?,
        mint: r.key()?,
    })
}

/// A waiting replacement (policy authority, attester) or protocol registration (F2, 12-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingChangeView {
    pub key: Key,
    pub protocol: Option<ProtocolView>,
    pub eta: i64,
    pub expires_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardView {
    pub multisig: Key,
    pub policy_authority: Key,
    pub attester: Key,
    pub policy: PolicyView,
    /// (pending policy, unix time from which `apply_policy` may run, and until which)
    pub pending: Option<(PolicyView, i64, i64)>,
    pub protocols: Vec<ProtocolView>,
    pub record_seq: u64,
    pub record_hash: [u8; 32],
    /// 0 = no exit requested; otherwise unix time from which `exit` may run
    pub exit_ready_at: i64,
    /// `exit` may run until this time (F3, 12-12)
    pub exit_expires_at: i64,
    pub pending_authority: Option<PendingChangeView>,
    pub pending_attester: Option<PendingChangeView>,
    pub pending_protocol: Option<PendingChangeView>,
    /// who paid for the install (F14)
    pub payer: Key,
    /// the guard has left (F14)
    pub exited: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewError {
    /// not a guard account of this layout (other size: another guard build; 1842 / 133
    /// bytes = build D and earlier, before 12-12)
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
        let pol = parse_policy(&mut r)?;
        let pending = if r.option_tag()? {
            let p = parse_policy(&mut r)?;
            Some((p, r.i64()?, r.i64()?))
        } else {
            None
        };
        let _book_bump = r.u8()?;
        let mut protocols = Vec::with_capacity(MAX_PROTOCOLS);
        for _ in 0..MAX_PROTOCOLS {
            protocols.push(protocol(&mut r)?);
        }
        let n = (r.u8()? as usize).min(MAX_PROTOCOLS);
        protocols.truncate(n);
        let record_seq = r.u64()?;
        let record_hash: [u8; 32] = r.take(32)?.try_into().unwrap();
        let exit_ready_at = r.i64()?;
        let exit_expires_at = r.i64()?;
        let key_change = |r: &mut Reader| -> Result<Option<PendingChangeView>, ParseError> {
            Ok(if r.option_tag()? { Some(PendingChangeView { key: r.key()?, protocol: None, eta: r.i64()?, expires_at: r.i64()? }) } else { None })
        };
        let pending_authority = key_change(&mut r)?;
        let pending_attester = key_change(&mut r)?;
        let pending_protocol = if r.option_tag()? {
            let p = protocol(&mut r)?;
            Some(PendingChangeView { key: p.program, protocol: Some(p), eta: r.i64()?, expires_at: r.i64()? })
        } else {
            None
        };
        let payer = r.key()?;
        let exited = r.u8()? == 1;
        let _ = PROTOCOL_ENTRY_LEN;
        Ok(Self {
            multisig, policy_authority, attester, policy: pol, pending, protocols, record_seq, record_hash, exit_ready_at,
            exit_expires_at, pending_authority, pending_attester, pending_protocol, payer, exited,
        })
    }
}

/// One outflow in the book's log (F7, 12-12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LogView {
    pub at: i64,
    pub asset: [u8; 8],
    pub amount: u64,
    pub new_dest: u64,
}

/// The execute-time book (12-12): outflow log and how many destinations are known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookView {
    pub log: Vec<LogView>,
    pub seen_count: usize,
    /// 12-13: the filled `seen` slots as (destination, time of the first SOL payment,
    /// SEEN_SOL / SEEN_TOKEN bits). A registered destination (address book) has time 0.
    pub seen: Vec<(Key, i64, u8)>,
}

impl BookView {
    pub fn parse(data: &[u8]) -> Result<Self, ViewError> {
        if data.len() != GUARD_BOOK_LEN {
            return Err(ViewError::OtherLayout { len: data.len() });
        }
        let mut r = Reader::new(data);
        r.expect_disc(&DISC_GUARD_BOOK)?;
        let mut log = Vec::with_capacity(crate::decide::LOG_LEN);
        for _ in 0..crate::decide::LOG_LEN {
            log.push(LogView { at: r.i64()?, asset: r.take(8)?.try_into().unwrap(), amount: r.u64()?, new_dest: r.u64()? });
        }
        let mut sol_at = [0i64; SEEN_LEN];
        for x in sol_at.iter_mut() {
            *x = r.i64()?;
        }
        let mut keys = [[0u8; 32]; SEEN_LEN];
        for k in keys.iter_mut() {
            *k = r.key()?;
        }
        r.take(8 * SEEN_LEN)?; // seen_fp
        r.take(12 * GONE_LEN)?; // gone
        let kinds = r.take(SEEN_LEN)?;
        let seen: Vec<(Key, i64, u8)> = (0..SEEN_LEN).filter(|i| keys[*i] != [0u8; 32]).map(|i| (keys[i], sol_at[i], kinds[i])).collect();
        Ok(Self { log, seen_count: seen.len(), seen })
    }

    /// (amount, new-destination amount) of an asset within the window ending `now`, as the guard counts it
    pub fn spent(&self, now: i64, window: i64, asset: &[u8; 8]) -> (u64, u64) {
        let cs = crate::decide::CapState { log: self.log.iter().map(|e| crate::decide::LogEntry { at: e.at, asset: e.asset, amount: e.amount, new_dest: e.new_dest }).collect() };
        cs.spent(now, window, asset)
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
    /// who paid for the review (F14, 12-12)
    pub payer: Key,
    /// reason of the last blocked execute, 0 = none (F15, 12-12), and when
    pub last_block_reason: u8,
    pub last_block_at: i64,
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
        let payer = r.key()?;
        let last_block_reason = r.u8()?;
        let last_block_at = r.i64()?;
        Ok(Self { config, tx_index, kind, reviewed_at, verdict, reason, hold_until, cancel_requested, payer, last_block_reason, last_block_at })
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
/// One policy field that differs between the current and the pending policy (D2, 12-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyChange {
    pub field: &'static str,
    pub now: String,
    pub pending: String,
}

fn mode_name(m: u8) -> String {
    match m {
        0 => "Off".into(),
        1 => "Observe".into(),
        2 => "Enforce".into(),
        x => format!("?{x}"),
    }
}

fn auth_response_name(m: u8) -> String {
    match m {
        0 => "Reject".into(),
        1 => "Delay".into(),
        2 => "RegisteredRotation".into(),
        x => format!("?{x}"),
    }
}

fn caps_text(c: &[(Key, u64, u64)]) -> String {
    if c.is_empty() {
        return "none".into();
    }
    c.iter().map(|(m, cap, t)| format!("{}: cap {cap}, proof above {t}", { let (b, n) = crate::classify::base58(m); String::from_utf8_lossy(&b[..n]).into_owned() })).collect::<Vec<_>>().join("; ")
}

/// Every field that differs (all of them, not only the ones a person usually looks at):
/// a pending loosening may hide in any module mode or number.
pub fn policy_diff(now: &PolicyView, pending: &PolicyView) -> Vec<PolicyChange> {
    let mut v = vec![];
    let mut push = |field: &'static str, a: String, b: String| {
        if a != b {
            v.push(PolicyChange { field, now: a, pending: b });
        }
    };
    push("m_auth", mode_name(now.m_auth), mode_name(pending.m_auth));
    push("auth_response", auth_response_name(now.auth_response), auth_response_name(pending.auth_response));
    push("m_owner", mode_name(now.m_owner), mode_name(pending.m_owner));
    push("m_config", mode_name(now.m_config), mode_name(pending.m_config));
    push("m_proof", mode_name(now.m_proof), mode_name(pending.m_proof));
    push("m_cap", mode_name(now.m_cap), mode_name(pending.m_cap));
    push("m_token", mode_name(now.m_token), mode_name(pending.m_token));
    push("m_lookalike", mode_name(now.m_lookalike), mode_name(pending.m_lookalike));
    push("delay_secs", now.delay_secs.to_string(), pending.delay_secs.to_string());
    push("exit_delay_secs", now.exit_delay_secs.to_string(), pending.exit_delay_secs.to_string());
    push("min_time_lock", now.min_time_lock.to_string(), pending.min_time_lock.to_string());
    push("proof_threshold", now.proof_threshold.to_string(), pending.proof_threshold.to_string());
    push("cap_window_secs", now.cap_window_secs.to_string(), pending.cap_window_secs.to_string());
    push("cap_lamports", now.cap_lamports.to_string(), pending.cap_lamports.to_string());
    push("new_dest_cap_lamports", now.new_dest_cap_lamports.to_string(), pending.new_dest_cap_lamports.to_string());
    push("token_caps", caps_text(&now.token_caps), caps_text(&pending.token_caps));
    push("unlisted_token_proof", now.unlisted_token_proof.to_string(), pending.unlisted_token_proof.to_string());
    v
}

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
        30 => "TimeLockRaise",
        31 => "CancelRequested",
        32 => "CapLogFull",
        33 => "TokenCapExceeded",
        34 => "TokenUnlisted",
        35 => "TokenFreeze",
        36 => "TokenBurn",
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

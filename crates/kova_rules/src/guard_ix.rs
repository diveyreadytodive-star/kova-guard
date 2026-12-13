//! Guard instruction data, layout 3 (12-12): one encoder for the CLI, the harness and the
//! byte comparison of the web install screen. The program side is
//! `programs/kova_guard/src/lib.rs`; account lists are written next to each function.
//! Off-chain only (not compiled into the guard program).

use crate::borsh::Writer;
use crate::decide::{Mode, Policy, TOKEN_CAP_LEN};
use crate::Key;

// sha256("global:<name>")[..8]
pub const IX_INITIALIZE: [u8; 8] = [175, 175, 109, 31, 13, 152, 155, 237];
pub const IX_REVIEW: [u8; 8] = [197, 248, 119, 131, 129, 157, 250, 147];
pub const IX_EXECUTE: [u8; 8] = [130, 221, 242, 154, 13, 193, 189, 29];
pub const IX_SET_POLICY: [u8; 8] = [40, 133, 12, 157, 235, 202, 2, 132];
pub const IX_APPLY_POLICY: [u8; 8] = [255, 235, 232, 54, 183, 33, 131, 224];
pub const IX_CANCEL_POLICY: [u8; 8] = [244, 58, 241, 221, 106, 151, 94, 116];
pub const IX_REQUEST_CANCEL: [u8; 8] = [244, 78, 42, 227, 165, 174, 94, 167];
pub const IX_CANCEL_PROPOSAL: [u8; 8] = [106, 74, 128, 146, 19, 65, 39, 23];
pub const IX_REQUEST_EXIT: [u8; 8] = [121, 186, 203, 74, 138, 218, 135, 151];
pub const IX_CANCEL_EXIT: [u8; 8] = [32, 59, 254, 50, 60, 16, 49, 75];
pub const IX_EXIT: [u8; 8] = [234, 32, 12, 71, 126, 5, 219, 160];
pub const IX_REGISTER_ROTATION: [u8; 8] = [160, 33, 165, 232, 238, 233, 65, 238];
pub const IX_CLOSE_ROTATION: [u8; 8] = [252, 239, 37, 46, 170, 162, 37, 6];
pub const IX_PROPOSE_CHANGE: [u8; 8] = [167, 211, 18, 222, 93, 215, 74, 159];
pub const IX_APPLY_CHANGE: [u8; 8] = [248, 177, 9, 41, 50, 98, 255, 50];
pub const IX_CANCEL_CHANGE: [u8; 8] = [100, 30, 4, 148, 3, 244, 243, 168];
pub const IX_REMOVE_PROTOCOL: [u8; 8] = [16, 253, 112, 127, 145, 124, 14, 8];
pub const IX_CLOSE_RECORD: [u8; 8] = [111, 192, 122, 188, 38, 234, 242, 249];
pub const IX_CLOSE_CONFIG: [u8; 8] = [145, 9, 72, 157, 95, 125, 61, 85];

/// PDA seeds under the guard program: config `["guard", ms]`, book `["book", ms]`, signer
/// `["signer", ms]`, review record `["review", config, index LE]`, rotation receipt
/// `["rotation", config, index LE]`.
pub const SEED_GUARD: &[u8] = b"guard";
pub const SEED_BOOK: &[u8] = b"book";
pub const SEED_SIGNER: &[u8] = b"signer";
pub const SEED_REVIEW: &[u8] = b"review";
pub const SEED_ROTATION: &[u8] = b"rotation";

/// `propose_change` kinds (F2)
pub const CHANGE_AUTHORITY: u8 = 0;
pub const CHANGE_ATTESTER: u8 = 1;
pub const CHANGE_ADD_PROTOCOL: u8 = 2;
/// Address book (12-13): register one withdrawal destination (key = the address, protocol
/// unused). `apply_change` for it takes the book `["book", multisig]` (w) after the config.
pub const CHANGE_ADD_DEST: u8 = 3;
/// How a waiting destination sits in the `pending_protocol` slot (program = the address)
pub const PENDING_DEST_DISC: [u8; 8] = *b"KOVADEST";
pub const PENDING_DEST_CLASS: u8 = 255;

/// ProtocolEntry classes and units
pub const CLASS_ADMIN: u8 = 0;
pub const CLASS_PARAM: u8 = 1;
pub const CLASS_BENIGN: u8 = 2;
pub const CLASS_WITHDRAW: u8 = 3;
pub const UNIT_UNKNOWN: u8 = 0;
pub const UNIT_LAMPORTS: u8 = 1;
pub const UNIT_MINT: u8 = 2;

/// A registered protocol instruction (ProtocolEntry, 76 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ProtocolWire {
    pub program: Key,
    pub disc: [u8; 8],
    pub class: u8,
    /// Withdraw: byte offset of the u64 amount (255 = none, proof every time)
    pub amount_off: u8,
    pub dest_idx: u8,
    pub unit: u8,
    pub mint: Key,
}

impl ProtocolWire {
    pub fn write(&self, w: &mut Writer) {
        w.bytes(&self.program).bytes(&self.disc).u8(self.class).u8(self.amount_off).u8(self.dest_idx).u8(self.unit).bytes(&self.mint);
    }
}

fn mode(m: Mode) -> u8 {
    m as u8
}

/// PolicyData (254 bytes): six modes, the numbers, m_token, m_lookalike, four token cap
/// slots (mint, cap, proof threshold), token_cap_count, unlisted_token_proof.
pub fn write_policy(w: &mut Writer, p: &Policy) {
    w.u8(mode(p.m_auth)).u8(p.auth_response as u8).u8(mode(p.m_owner)).u8(mode(p.m_config)).u8(mode(p.m_proof)).u8(mode(p.m_cap));
    w.i64(p.delay_secs).i64(p.exit_delay_secs).u32(p.min_time_lock).u64(p.proof_threshold).i64(p.cap_window_secs).u64(p.cap_lamports).u64(p.new_dest_cap_lamports);
    w.u8(mode(p.m_token)).u8(mode(p.m_lookalike));
    for i in 0..TOKEN_CAP_LEN {
        let t = p.token_caps.get(i).copied().unwrap_or_default();
        w.bytes(&t.mint).u64(t.cap).u64(t.proof_threshold);
    }
    w.u8(p.token_caps.len().min(TOKEN_CAP_LEN) as u8).u8(p.unlisted_token_proof as u8);
}

/// `initialize`. Accounts: payer (w, s), customer (s), multisig, config (w), guard signer,
/// System program, book (w).
pub fn initialize_data(p: &Policy, authority: &Key, attester: &Key, protocols: &[ProtocolWire]) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&IX_INITIALIZE);
    write_policy(&mut w, p);
    w.bytes(authority).bytes(attester).u32(protocols.len() as u32);
    for e in protocols {
        e.write(&mut w);
    }
    w.0
}

/// `set_policy`. Accounts: policy authority (s), config (w).
pub fn set_policy_data(p: &Policy) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&IX_SET_POLICY);
    write_policy(&mut w, p);
    w.0
}

/// `review`. Accounts: payer (w, s), config (w), multisig, proposal (w), transaction, guard
/// signer (w), record (w), Squads program, System program, then lookup tables.
pub fn review_data(index: u64) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&IX_REVIEW).u64(index);
    w.0
}

/// `execute`. Accounts: config (w), multisig (w), proposal (w), transaction, record (w),
/// guard signer, Squads program, instructions sysvar, payer (w, s), System program, book (w),
/// then the accounts Squads needs (lookup tables first), then a rotation receipt if any.
pub fn execute_data(index: u64, proof: Option<([u8; 16], i64)>) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&IX_EXECUTE).u64(index);
    match proof {
        None => {
            w.u8(0);
        }
        Some((rid, exp)) => {
            w.u8(1).bytes(&rid).i64(exp);
        }
    }
    w.0
}

/// `propose_change` (F2). Accounts: policy authority (s), config (w).
pub fn propose_change_data(kind: u8, key: &Key, protocol: &ProtocolWire) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&IX_PROPOSE_CHANGE).u8(kind).bytes(key);
    protocol.write(&mut w);
    w.0
}

/// `apply_change` (anyone; accounts: config (w), and for CHANGE_ADD_DEST the book (w) too) and `cancel_change` (policy authority (s), config (w)).
pub fn apply_change_data(kind: u8) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&IX_APPLY_CHANGE).u8(kind);
    w.0
}

pub fn cancel_change_data(kind: u8) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&IX_CANCEL_CHANGE).u8(kind);
    w.0
}

/// `remove_protocol` (F2). Accounts: policy authority (s), config (w).
pub fn remove_protocol_data(program: &Key, disc: &[u8; 8]) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&IX_REMOVE_PROTOCOL).bytes(program).bytes(disc);
    w.0
}

/// `close_record` (F14). Accounts: config, multisig, proposal, record (w), record payer (w).
pub fn close_record_data(index: u64) -> Vec<u8> {
    let mut w = Writer::default();
    w.bytes(&IX_CLOSE_RECORD).u64(index);
    w.0
}

/// `close_config` (F14). Accounts: config (w), book (w), install payer (w).
pub fn close_config_data() -> Vec<u8> {
    IX_CLOSE_CONFIG.to_vec()
}

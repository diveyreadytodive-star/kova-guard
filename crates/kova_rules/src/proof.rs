//! M-PROOF: attester Ed25519 proof checked via the Ed25519 precompile instruction
//! placed in the same transaction (docs/research/03 pitfalls).
//!
//! Precompile data layout:
//!   [0] num_signatures u8, [1] padding u8,
//!   then per signature 14 bytes: sig_off u16, sig_ix u16, pk_off u16, pk_ix u16,
//!                                msg_off u16, msg_len u16, msg_ix u16
//! Pitfalls handled: num_signatures must be exactly 1 (0 passes the precompile!),
//! all *_ix must be u16::MAX (= data in this same instruction), offsets bounds-checked,
//! public key and message compared byte-for-byte. The caller must also check that the
//! instruction's program id is the Ed25519 program and that the instructions sysvar
//! account is the real one (`address = sysvar::instructions::ID`).

use crate::Key;

pub const PROOF_DOMAIN: &[u8; 16] = b"KOVA-PROOF-v1\0\0\0";
pub const PROOF_MSG_LEN: usize = 16 + 32 + 32 + 8 + 32 + 16 + 8;

/// Message the attester signs: binds the exact vault message hash, so destinations and
/// amounts cannot be swapped, and tx_index + config, so it cannot be replayed elsewhere.
pub fn proof_message(guard_config: &Key, multisig: &Key, tx_index: u64, message_hash: &[u8; 32], request_id: &[u8; 16], expiry: i64) -> [u8; PROOF_MSG_LEN] {
    let mut m = [0u8; PROOF_MSG_LEN];
    let mut o = 0;
    for part in [&PROOF_DOMAIN[..], &guard_config[..], &multisig[..], &tx_index.to_le_bytes()[..], &message_hash[..], &request_id[..], &expiry.to_le_bytes()[..]] {
        m[o..o + part.len()].copy_from_slice(part);
        o += part.len();
    }
    m
}

fn u16_at(d: &[u8], o: usize) -> Option<usize> {
    d.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize)
}

/// Returns true only if `data` (an Ed25519 precompile instruction) verifies exactly one
/// signature by `pubkey` over exactly `msg`, with all data inside this instruction.
pub fn ed25519_ix_matches(data: &[u8], pubkey: &Key, msg: &[u8]) -> bool {
    if data.len() < 2 + 14 || data[0] != 1 {
        return false;
    }
    let (Some(sig_off), Some(sig_ix), Some(pk_off), Some(pk_ix), Some(msg_off), Some(msg_len), Some(msg_ix)) = (
        u16_at(data, 2), u16_at(data, 4), u16_at(data, 6), u16_at(data, 8), u16_at(data, 10), u16_at(data, 12), u16_at(data, 14),
    ) else {
        return false;
    };
    let this = u16::MAX as usize;
    if sig_ix != this || pk_ix != this || msg_ix != this {
        return false;
    }
    if data.get(sig_off..sig_off + 64).is_none() {
        return false;
    }
    if data.get(pk_off..pk_off + 32) != Some(&pubkey[..]) {
        return false;
    }
    msg_len == msg.len() && data.get(msg_off..msg_off + msg_len) == Some(msg)
}

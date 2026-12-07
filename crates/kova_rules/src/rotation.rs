use crate::{decide::Reason, squads::VaultMessage, Key};

/// A single loader SetAuthority with an explicit successor. No closure, buffer,
/// companion instruction or lookup table can inherit the registration.
pub fn matches_order(msg: &VaultMessage, loader: &Key, program_data: &Key, current: &Key, successor: &Key) -> bool {
    let [ix] = msg.instructions.as_slice() else { return false };
    if !msg.address_table_lookups.is_empty() || current == successor ||
        !(ix.data == 4u32.to_le_bytes() || ix.data == 7u32.to_le_bytes()) {
        return false;
    }
    let [data, from, to] = ix.account_indexes.as_slice() else { return false };
    let key = |i: u8| msg.account_keys.get(usize::from(i));
    key(ix.program_id_index) == Some(loader) && key(*data) == Some(program_data) &&
        key(*from) == Some(current) && key(*to) == Some(successor)
}

/// The caller authenticates the receipt PDA for this config and proposal index.
/// Retain the original review requirement even when policy subsequently changes.
pub fn check_execution(review_reason: u8, active_reason: Reason, message_hash: &Key,
                       receipt: Option<(&Key, i64)>, now: i64) -> Result<(), Reason> {
    if review_reason == Reason::RotationApprovalRequired as u8 || active_reason == Reason::RotationApprovalRequired {
        if !receipt.is_some_and(|(hash, expiry)| hash == message_hash && now < expiry) {
            return Err(Reason::RotationApprovalRequired);
        }
    }
    Ok(())
}

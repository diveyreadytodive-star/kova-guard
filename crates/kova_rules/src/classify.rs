//! Classify each instruction inside a Squads vault transaction message.
//! Native encodings: System / Stake / BPF Loader Upgradeable use a u32 LE tag (bincode).

use crate::squads::VaultMessage;
use crate::Key;

/// Program ids the guard knows, passed in by the caller (keeps this crate dependency-free).
#[derive(Clone, Debug)]
pub struct Known {
    pub system: Key,
    pub stake: Key,
    pub loader_upgradeable: Key,
    pub compute_budget: Key,
    pub squads: Key,
    pub guard: Key,
    /// SPL Token, Token-2022, Associated Token Account programs (M-TOKEN)
    pub token: Key,
    pub token_2022: Key,
    pub ata: Key,
    /// Protocols the customer registered: (program, 8-byte ix discriminator, class).
    pub protocols: Vec<ProtocolIx>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolIx {
    pub program: Key,
    pub disc: [u8; 8],
    pub class: ProtocolClass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolClass {
    /// e.g. Drift UpdateAdmin
    AdminChange,
    /// e.g. listing / parameter change by admin
    ParamChange,
    Benign,
    /// Protocol-specific withdrawal (Pump.fun withdraw, Raydium WithdrawPnl, Infini redeem).
    /// `amount_off`: byte offset of a u64 amount in the instruction data, or None when the
    /// instruction carries no amount (then every call needs the attester proof).
    /// `dest_idx`: which instruction account receives the funds.
    /// `unit` (F9, 12-12): what the amount counts in. Lamports join the SOL caps, a mint
    /// joins that token's cap; an unknown unit needs the attester proof every time.
    Withdraw { amount_off: Option<u8>, dest_idx: u8, unit: Unit },
}

/// F9 (12-12): unit of a registered protocol withdrawal amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Unknown,
    Lamports,
    Mint(Key),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthKind {
    StakeAuthorize,
    StakeLockup,
    ProgramSetAuthority,
    ProgramUpgrade,
    ProgramClose,
    /// F10 (12-12): ExtendProgram grows a program's data account: part of the upgrade family
    ProgramExtend,
    ProtocolAdmin,
    ProtocolParam,
}

/// Token-account authority changes. Incident shapes: approve injection (BadgerDAO 2021,
/// wallet drainers), token-account owner phishing via SetAuthority, unlimited mint
/// (Cashio 2022, Wormhole 2022).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenAuthKind {
    /// Approve / ApproveChecked: a delegate may move the vault's tokens later
    Delegate,
    /// SetAuthority: owner / close / mint / freeze authority handed over
    SetAuthority,
    /// MintTo / MintToChecked with the vault as mint authority
    Mint,
    /// CloseAccount sending the rent to someone other than the vault
    CloseToOther,
    /// F11 (12-12): FreezeAccount / ThawAccount with the vault as freeze authority
    FreezeThaw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutflowKind {
    SystemTransfer,
    StakeWithdraw,
    ProtocolWithdraw,
    /// F12 (12-12): CreateAccount / CreateAccountWithSeed funded by the vault
    CreateAccount,
    /// F10 (12-12): rent the vault pays for ExtendProgram
    ProgramRent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Benign,
    Outflow { kind: OutflowKind, to: Key, lamports: u64 },
    /// SPL token Transfer / TransferChecked: `to` is the destination token account;
    /// amounts are in mint units (decimals differ per mint, so lamport caps do not apply).
    /// `source`: the source token account of a plain Transfer (its mint is read at execute).
    TokenOutflow { to: Key, amount: u64, mint: Option<Key>, source: Option<Key> },
    /// F11 (12-12): SPL token Burn / BurnChecked of the vault's tokens (mint units)
    TokenBurn { mint: Key, amount: u64 },
    TokenAuth { kind: TokenAuthKind, program: Key },
    /// registered protocol withdrawal whose amount the guard cannot read
    ProtocolWithdrawUnknown { to: Key },
    Auth { kind: AuthKind, program: Key },
    /// system Assign / AssignWithSeed: account owner change (owner phishing pattern)
    OwnerChange { account: Key },
    /// vault calls KOVA guard itself (policy change must not ride through execute: reentrancy)
    CallsGuard,
    /// vault calls Squads (e.g. reconfigure another multisig) — not interpreted in MVP
    CallsSquads,
    Unknown { program: Key, why: UnknownWhy },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnknownWhy {
    UnknownProgram,
    UnknownInstruction,
    Malformed,
}

fn tag_u32(data: &[u8]) -> Option<u32> {
    data.get(0..4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
}
fn u64_at(data: &[u8], off: usize) -> Option<u64> {
    data.get(off..off + 8).map(|b| u64::from_le_bytes(b.try_into().unwrap()))
}

/// Returns None if the message uses address lookup tables (keys can't all be resolved → caller rejects).
/// With the tables at hand, use `resolve_lookups` + `classify_resolved` instead.
pub fn classify_message(msg: &VaultMessage, known: &Known) -> Option<Vec<Action>> {
    if !msg.address_table_lookups.is_empty() {
        return None;
    }
    Some(classify_keys(msg, &msg.account_keys, known, &msg.account_keys.first().copied().unwrap_or([0; 32])))
}

/// Same as `classify_message`, with the transaction's real vault PDA. "Message key 0" is
/// not always the vault: a Squads ephemeral signer can be key 0 (V1b B-L2), so a token
/// CloseAccount counts as harmless only when its rent goes to `vault` itself.
pub fn classify_message_for(msg: &VaultMessage, known: &Known, vault: &Key) -> Option<Vec<Action>> {
    if !msg.address_table_lookups.is_empty() {
        return None;
    }
    Some(classify_keys(msg, &msg.account_keys, known, vault))
}

/// Classify a message that uses lookup tables, given the keys loaded from them
/// (`resolve_lookups`). Instruction account indexes run over: static keys, then all loaded
/// writable keys, then all loaded readonly keys (Squads `get_account_by_index`, Solana v0).
pub fn classify_resolved(msg: &VaultMessage, loaded: &[Key], known: &Known) -> Vec<Action> {
    classify_resolved_for(msg, loaded, known, &msg.account_keys.first().copied().unwrap_or([0; 32]))
}

/// `classify_resolved` with the transaction's real vault PDA (see `classify_message_for`).
pub fn classify_resolved_for(msg: &VaultMessage, loaded: &[Key], known: &Known, vault: &Key) -> Vec<Action> {
    let mut keys = Vec::with_capacity(msg.account_keys.len() + loaded.len());
    keys.extend_from_slice(&msg.account_keys);
    keys.extend_from_slice(loaded);
    classify_keys(msg, &keys, known, vault)
}

/// Address lookup table account layout (Solana address-lookup-table program): a 56-byte
/// meta (u32 state tag, 1 = LookupTable) followed by 32-byte addresses.
pub const ALT_META_SIZE: usize = 56;

/// The address list of an initialized lookup table account, or None.
pub fn alt_addresses(data: &[u8]) -> Option<&[u8]> {
    let tag = data.get(0..4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))?;
    if tag != 1 || data.len() < ALT_META_SIZE || (data.len() - ALT_META_SIZE) % 32 != 0 {
        return None;
    }
    Some(&data[ALT_META_SIZE..])
}

/// Keys loaded from the lookup tables, in index order: every lookup's writable entries
/// (lookups in message order), then every lookup's readonly entries. `tables[i]` is the
/// address list of `msg.address_table_lookups[i]` (`alt_addresses`). None if an index is
/// past the end of its table (Squads fails such a message too).
pub fn resolve_lookups(msg: &VaultMessage, tables: &[&[u8]]) -> Option<Vec<Key>> {
    if tables.len() != msg.address_table_lookups.len() {
        return None;
    }
    let at = |t: &[u8], i: u8| t.get(i as usize * 32..i as usize * 32 + 32).map(|b| -> Key { b.try_into().unwrap() });
    let mut out = Vec::new();
    for (l, t) in msg.address_table_lookups.iter().zip(tables) {
        for &i in &l.writable_indexes {
            out.push(at(t, i)?);
        }
    }
    for (l, t) in msg.address_table_lookups.iter().zip(tables) {
        for &i in &l.readonly_indexes {
            out.push(at(t, i)?);
        }
    }
    Some(out)
}

fn classify_keys(msg: &VaultMessage, keys: &[Key], known: &Known, vault: &Key) -> Vec<Action> {
    let acct = |ix_accts: &[u8], i: usize| -> Option<Key> {
        ix_accts.get(i).and_then(|&k| keys.get(k as usize)).copied()
    };
    let mut out = Vec::with_capacity(msg.instructions.len());
    for ix in &msg.instructions {
        let Some(program) = keys.get(ix.program_id_index as usize).copied() else {
            out.push(Action::Unknown { program: [0; 32], why: UnknownWhy::Malformed });
            continue;
        };
        let d = &ix.data[..];
        let a = &ix.account_indexes[..];
        let mut extra: Option<Action> = None;
        let action = if program == known.system {
            match tag_u32(d) {
                // F12 (12-12): CreateAccount [funding, new]: lamports leave for the new account
                Some(0) => match (u64_at(d, 4), acct(a, 1)) {
                    (Some(lamports), Some(to)) => Action::Outflow { kind: OutflowKind::CreateAccount, to, lamports },
                    _ => Action::Unknown { program, why: UnknownWhy::Malformed },
                },
                // CreateAccountWithSeed [funding, created, base]: base 32, seed (u64 len + bytes), lamports
                Some(3) => match (u64_at(d, 36).and_then(|n| usize::try_from(n).ok()).and_then(|n| u64_at(d, 44usize.checked_add(n)?)), acct(a, 1)) {
                    (Some(lamports), Some(to)) => Action::Outflow { kind: OutflowKind::CreateAccount, to, lamports },
                    _ => Action::Unknown { program, why: UnknownWhy::Malformed },
                },
                Some(2) => match (u64_at(d, 4), acct(a, 1)) {
                    (Some(lamports), Some(to)) => Action::Outflow { kind: OutflowKind::SystemTransfer, to, lamports },
                    _ => Action::Unknown { program, why: UnknownWhy::Malformed },
                },
                // Assign=1, AssignWithSeed=10
                Some(1) | Some(10) => match acct(a, 0) {
                    Some(account) => Action::OwnerChange { account },
                    None => Action::Unknown { program, why: UnknownWhy::Malformed },
                },
                // TransferWithSeed (11) moves funds from a derived account: treat as outflow to acct[2]
                Some(11) => match (u64_at(d, 4), acct(a, 2)) {
                    (Some(lamports), Some(to)) => Action::Outflow { kind: OutflowKind::SystemTransfer, to, lamports },
                    _ => Action::Unknown { program, why: UnknownWhy::Malformed },
                },
                _ => Action::Unknown { program, why: UnknownWhy::UnknownInstruction },
            }
        } else if program == known.stake {
            match tag_u32(d) {
                // Authorize, AuthorizeWithSeed, AuthorizeChecked, AuthorizeCheckedWithSeed
                Some(1) | Some(8) | Some(10) | Some(11) => Action::Auth { kind: AuthKind::StakeAuthorize, program },
                // SetLockup, SetLockupChecked (custodian can bypass lockup)
                Some(6) | Some(12) => Action::Auth { kind: AuthKind::StakeLockup, program },
                Some(4) => match (u64_at(d, 4), acct(a, 1)) {
                    (Some(lamports), Some(to)) => Action::Outflow { kind: OutflowKind::StakeWithdraw, to, lamports },
                    _ => Action::Unknown { program, why: UnknownWhy::Malformed },
                },
                // DelegateStake, Split, Deactivate, Merge: authorities unchanged
                Some(2) | Some(3) | Some(5) | Some(7) => Action::Benign,
                _ => Action::Unknown { program, why: UnknownWhy::UnknownInstruction },
            }
        } else if program == known.loader_upgradeable {
            match tag_u32(d) {
                Some(3) => Action::Auth { kind: AuthKind::ProgramUpgrade, program },
                Some(4) | Some(7) => Action::Auth { kind: AuthKind::ProgramSetAuthority, program },
                Some(5) => Action::Auth { kind: AuthKind::ProgramClose, program },
                // F10 (12-12): ExtendProgram [programdata, program, system, payer] and
                // ExtendProgramChecked [programdata, program, authority, system, payer]: an
                // upgrade-family change, and the payer's rent for the new bytes leaves as SOL
                Some(6) | Some(9) => {
                    let payer = if tag_u32(d) == Some(6) { 3 } else { 4 };
                    match (d.get(4..8).map(|b| u32::from_le_bytes(b.try_into().unwrap())), acct(a, 0)) {
                        (Some(bytes), Some(pd)) => {
                            if acct(a, payer).is_some() {
                                extra = Some(Action::Outflow { kind: OutflowKind::ProgramRent, to: pd, lamports: (bytes as u64).saturating_mul(RENT_PER_BYTE) });
                            }
                            Action::Auth { kind: AuthKind::ProgramExtend, program }
                        }
                        _ => Action::Unknown { program, why: UnknownWhy::Malformed },
                    }
                }
                _ => Action::Unknown { program, why: UnknownWhy::UnknownInstruction },
            }
        } else if program == known.token || program == known.token_2022 {
            classify_token(program, d, a, &acct, vault)
        } else if program == known.ata {
            match d.first() {
                // Create, CreateIdempotent, RecoverNested
                None | Some(0) | Some(1) | Some(2) => Action::Benign,
                _ => Action::Unknown { program, why: UnknownWhy::UnknownInstruction },
            }
        } else if program == known.compute_budget {
            Action::Benign
        } else if program == known.guard {
            Action::CallsGuard
        } else if program == known.squads {
            Action::CallsSquads
        } else if let Some(p) = known
            .protocols
            .iter()
            .find(|p| p.program == program && d.get(0..8) == Some(&p.disc[..]))
        {
            match p.class {
                ProtocolClass::AdminChange => Action::Auth { kind: AuthKind::ProtocolAdmin, program },
                ProtocolClass::ParamChange => Action::Auth { kind: AuthKind::ProtocolParam, program },
                ProtocolClass::Benign => Action::Benign,
                ProtocolClass::Withdraw { amount_off, dest_idx, unit } => match (acct(a, dest_idx as usize), amount_off, unit) {
                    (None, _, _) => Action::Unknown { program, why: UnknownWhy::Malformed },
                    // F9: an amount in an unknown unit is not added to the lamports
                    (Some(to), None, _) | (Some(to), Some(_), Unit::Unknown) => Action::ProtocolWithdrawUnknown { to },
                    (Some(to), Some(off), Unit::Lamports) => match u64_at(d, off as usize) {
                        Some(lamports) => Action::Outflow { kind: OutflowKind::ProtocolWithdraw, to, lamports },
                        None => Action::Unknown { program, why: UnknownWhy::Malformed },
                    },
                    (Some(to), Some(off), Unit::Mint(mint)) => match u64_at(d, off as usize) {
                        Some(amount) => Action::TokenOutflow { to, amount, mint: Some(mint), source: None },
                        None => Action::Unknown { program, why: UnknownWhy::Malformed },
                    },
                },
            }
        } else if known.protocols.iter().any(|p| p.program == program) {
            Action::Unknown { program, why: UnknownWhy::UnknownInstruction }
        } else {
            Action::Unknown { program, why: UnknownWhy::UnknownProgram }
        };
        out.push(action);
        if let Some(x) = extra {
            out.push(x);
        }
    }
    out
}

/// Lamports per byte for rent exemption at the default rent (3,480 per byte-year, 2 years).
/// F10: the rent ExtendProgram takes from its payer is counted with it.
pub const RENT_PER_BYTE: u64 = 6_960;

/// First message signer that is not in `allowed` (the vault PDA and the Squads ephemeral
/// signer PDAs, which Squads signs itself). Squads accepts any other signer that the
/// outer transaction passes in, so such a message spends a signature that is not the
/// vault's: the executing wallet's (V2-05), the guard PDA's (V2-04(b)), or one the
/// attacker adds (V1 M1).
pub fn foreign_signer(msg: &VaultMessage, allowed: &[Key]) -> Option<Key> {
    msg.account_keys.iter().take(msg.num_signers as usize).find(|k| !allowed.contains(k)).copied()
}

/// SPL Token / Token-2022 (u8 tag). Token-2022 extension instructions (tag >= 25) are not
/// interpreted and stay fail-closed.
fn classify_token(program: Key, d: &[u8], a: &[u8], acct: &dyn Fn(&[u8], usize) -> Option<Key>, vault: &Key) -> Action {
    let amount = || d.get(1..9).map(|b| u64::from_le_bytes(b.try_into().unwrap()));
    let malformed = Action::Unknown { program, why: UnknownWhy::Malformed };
    match d.first() {
        // Transfer: [source, destination, owner]
        Some(3) => match (amount(), acct(a, 1), acct(a, 0)) {
            (Some(amount), Some(to), Some(src)) => Action::TokenOutflow { to, amount, mint: None, source: Some(src) },
            _ => malformed,
        },
        // TransferChecked: [source, mint, destination, owner]
        Some(12) => match (amount(), acct(a, 2), acct(a, 1), acct(a, 0)) {
            (Some(amount), Some(to), Some(mint), Some(src)) => Action::TokenOutflow { to, amount, mint: Some(mint), source: Some(src) },
            _ => malformed,
        },
        // F11 (12-12): Burn / BurnChecked [account, mint, owner]: the tokens leave for good
        Some(8) | Some(15) => match (amount(), acct(a, 1)) {
            (Some(amount), Some(mint)) => Action::TokenBurn { mint, amount },
            _ => malformed,
        },
        // F11: FreezeAccount / ThawAccount [account, mint, authority]
        Some(10) | Some(11) => Action::TokenAuth { kind: TokenAuthKind::FreezeThaw, program },
        Some(4) | Some(13) => Action::TokenAuth { kind: TokenAuthKind::Delegate, program },
        Some(6) => Action::TokenAuth { kind: TokenAuthKind::SetAuthority, program },
        Some(7) | Some(14) => Action::TokenAuth { kind: TokenAuthKind::Mint, program },
        // CloseAccount: [account, destination, owner]
        Some(9) => match acct(a, 1) {
            Some(dest) if &dest == vault => Action::Benign,
            Some(_) => Action::TokenAuth { kind: TokenAuthKind::CloseToOther, program },
            None => malformed,
        },
        // InitializeMint/Account/Multisig(0,1,2), Revoke(5), InitializeAccount2/3(16,18),
        // SyncNative(17), InitializeMultisig2(19), InitializeMint2(20), GetAccountDataSize(21),
        // InitializeImmutableOwner(22), AmountToUiAmount(23), UiAmountToAmount(24): no
        // authority handed out, no outflow
        Some(0..=2) | Some(5) | Some(16..=24) => Action::Benign,
        _ => Action::Unknown { program, why: UnknownWhy::UnknownInstruction },
    }
}

/// Base58 of a 32-byte key (no allocation beyond a fixed buffer). Used by M-LOOKALIKE.
pub fn base58(key: &Key) -> ([u8; 44], usize) {
    const ALPHA: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let mut digits = [0u8; 44];
    let mut len = 0usize;
    for &byte in key.iter() {
        let mut carry = byte as u32;
        for d in digits[..len].iter_mut() {
            carry += (*d as u32) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits[len] = (carry % 58) as u8;
            len += 1;
            carry /= 58;
        }
    }
    let zeros = key.iter().take_while(|b| **b == 0).count();
    let mut out = [0u8; 44];
    let mut n = 0;
    for _ in 0..zeros {
        out[n] = b'1';
        n += 1;
    }
    for i in (0..len).rev() {
        out[n] = ALPHA[digits[i] as usize];
        n += 1;
    }
    (out, n)
}

/// F13 (12-12): two fingerprints look alike when at least 6 of their 8 characters match
/// in place (first 4 + last 4). An exact 4 + 4 match is the classic poisoning grind; 3 + 3,
/// 4 + 2 and one-character slips are cheaper grinds a glance still misses. Two unrelated
/// keys match like this with odds of about 1 in 10^9.
pub fn fp_similar(a: &[u8; 8], b: &[u8; 8]) -> bool {
    a.iter().zip(b.iter()).filter(|(x, y)| x == y).count() >= 6
}

/// What a wallet shows for an address: first 4 and last 4 base58 characters.
/// Address poisoning grinds a key that matches exactly this.
pub fn fingerprint(key: &Key) -> [u8; 8] {
    let (s, n) = base58(key);
    let mut f = [0u8; 8];
    f[..4].copy_from_slice(&s[..4]);
    f[4..].copy_from_slice(&s[n - 4..n]);
    f
}

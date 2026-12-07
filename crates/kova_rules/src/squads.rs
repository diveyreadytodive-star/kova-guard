//! Squads v4 account parsing (layout read from Squads-Protocol/v4 main 3a39735,
//! programs/squads_multisig_program/src/state/*.rs). Borsh, read sequentially.
//! Fixed offsets are NOT used: `rent_collector: Option<Pubkey>` is 1 byte when None.

use crate::borsh::{Reader, ParseError};
use crate::Key;

pub const DISC_MULTISIG: [u8; 8] = [0xe0, 0x74, 0x79, 0xba, 0x44, 0xa1, 0x4f, 0xec];
pub const DISC_PROPOSAL: [u8; 8] = [0x1a, 0x5e, 0xbd, 0xbb, 0x74, 0x88, 0x35, 0x21];
pub const DISC_VAULT_TX: [u8; 8] = [0xa8, 0xfa, 0xa2, 0x64, 0x51, 0x0e, 0xa2, 0xcf];
pub const DISC_CONFIG_TX: [u8; 8] = [0x5e, 0x08, 0x04, 0x23, 0x71, 0x8b, 0x8b, 0x70];

/// Instruction discriminators = sha256("global:<name>")[..8]
pub const IX_PROPOSAL_APPROVE: [u8; 8] = [0x90, 0x25, 0xa4, 0x88, 0xbc, 0xd8, 0x2a, 0xf8];
pub const IX_PROPOSAL_REJECT: [u8; 8] = [0xf3, 0x3e, 0x86, 0x9c, 0xe6, 0x6a, 0xf6, 0x87];
pub const IX_PROPOSAL_CANCEL: [u8; 8] = [0x1b, 0x2a, 0x7f, 0xed, 0x26, 0xa3, 0x54, 0xcb];
pub const IX_VAULT_TX_EXECUTE: [u8; 8] = [0xc2, 0x08, 0xa1, 0x57, 0x99, 0xa4, 0x19, 0xab];
pub const IX_CONFIG_TX_EXECUTE: [u8; 8] = [0x72, 0x92, 0xf4, 0xbd, 0xfc, 0x8c, 0x24, 0x28];

pub const PERM_INITIATE: u8 = 1;
pub const PERM_VOTE: u8 = 2;
pub const PERM_EXECUTE: u8 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub key: Key,
    pub mask: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Multisig {
    pub create_key: Key,
    pub config_authority: Key,
    pub threshold: u16,
    pub time_lock: u32,
    pub transaction_index: u64,
    pub stale_transaction_index: u64,
    pub rent_collector: Option<Key>,
    pub bump: u8,
    pub members: Vec<Member>,
}

impl Multisig {
    pub fn parse(data: &[u8]) -> Result<Self, ParseError> {
        let mut r = Reader::new(data);
        r.expect_disc(&DISC_MULTISIG)?;
        let create_key = r.key()?;
        let config_authority = r.key()?;
        let threshold = r.u16()?;
        let time_lock = r.u32()?;
        let transaction_index = r.u64()?;
        let stale_transaction_index = r.u64()?;
        let rent_collector = if r.option_tag()? { Some(r.key()?) } else { None };
        let bump = r.u8()?;
        let n = r.vec_len()?;
        let mut members = Vec::with_capacity(n);
        for _ in 0..n {
            members.push(Member { key: r.key()?, mask: r.u8()? });
        }
        Ok(Self {
            create_key, config_authority, threshold, time_lock, transaction_index,
            stale_transaction_index, rent_collector, bump, members,
        })
    }

    pub fn is_autonomous(&self) -> bool {
        self.config_authority == [0u8; 32]
    }

    pub fn voters(&self) -> usize {
        self.members.iter().filter(|m| m.mask & PERM_VOTE != 0).count()
    }

    pub fn member(&self, k: &Key) -> Option<&Member> {
        self.members.iter().find(|m| &m.key == k)
    }

    /// Squads `cutoff()`: rejections needed to reject = voters - threshold + 1
    pub fn cutoff(&self) -> usize {
        self.voters().saturating_sub(self.threshold as usize) + 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposalStatus {
    Draft(i64),
    Active(i64),
    Rejected(i64),
    Approved(i64),
    Executing,
    Executed(i64),
    Cancelled(i64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub multisig: Key,
    pub transaction_index: u64,
    pub status: ProposalStatus,
    pub bump: u8,
    pub approved: Vec<Key>,
    pub rejected: Vec<Key>,
    pub cancelled: Vec<Key>,
}

impl Proposal {
    pub fn parse(data: &[u8]) -> Result<Self, ParseError> {
        let mut r = Reader::new(data);
        r.expect_disc(&DISC_PROPOSAL)?;
        let multisig = r.key()?;
        let transaction_index = r.u64()?;
        let tag = r.u8()?;
        let status = match tag {
            0 => ProposalStatus::Draft(r.i64()?),
            1 => ProposalStatus::Active(r.i64()?),
            2 => ProposalStatus::Rejected(r.i64()?),
            3 => ProposalStatus::Approved(r.i64()?),
            4 => ProposalStatus::Executing,
            5 => ProposalStatus::Executed(r.i64()?),
            6 => ProposalStatus::Cancelled(r.i64()?),
            _ => return Err(ParseError::BadTag),
        };
        let bump = r.u8()?;
        let approved = r.vec_keys()?;
        let rejected = r.vec_keys()?;
        let cancelled = r.vec_keys()?;
        Ok(Self { multisig, transaction_index, status, bump, approved, rejected, cancelled })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledIx {
    pub program_id_index: u8,
    pub account_indexes: Vec<u8>,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lookup {
    pub account_key: Key,
    pub writable_indexes: Vec<u8>,
    pub readonly_indexes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultMessage {
    pub num_signers: u8,
    pub num_writable_signers: u8,
    pub num_writable_non_signers: u8,
    pub account_keys: Vec<Key>,
    pub instructions: Vec<CompiledIx>,
    pub address_table_lookups: Vec<Lookup>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultTransaction {
    pub multisig: Key,
    pub creator: Key,
    pub index: u64,
    pub bump: u8,
    pub vault_index: u8,
    pub vault_bump: u8,
    pub ephemeral_signer_bumps: Vec<u8>,
    pub message: VaultMessage,
    /// byte offset where `message` starts (for hashing exactly the message bytes)
    pub message_offset: usize,
    /// byte offset right after `message`
    pub message_end: usize,
}

impl VaultTransaction {
    pub fn parse(data: &[u8]) -> Result<Self, ParseError> {
        let mut r = Reader::new(data);
        r.expect_disc(&DISC_VAULT_TX)?;
        let multisig = r.key()?;
        let creator = r.key()?;
        let index = r.u64()?;
        let bump = r.u8()?;
        let vault_index = r.u8()?;
        let vault_bump = r.u8()?;
        let ephemeral_signer_bumps = r.vec_u8()?;
        let message_offset = r.pos();
        let num_signers = r.u8()?;
        let num_writable_signers = r.u8()?;
        let num_writable_non_signers = r.u8()?;
        let account_keys = r.vec_keys()?;
        let n = r.vec_len()?;
        let mut instructions = Vec::with_capacity(n);
        for _ in 0..n {
            instructions.push(CompiledIx {
                program_id_index: r.u8()?,
                account_indexes: r.vec_u8()?,
                data: r.vec_u8()?,
            });
        }
        let n = r.vec_len()?;
        let mut address_table_lookups = Vec::with_capacity(n);
        for _ in 0..n {
            address_table_lookups.push(Lookup {
                account_key: r.key()?,
                writable_indexes: r.vec_u8()?,
                readonly_indexes: r.vec_u8()?,
            });
        }
        let message_end = r.pos();
        Ok(Self {
            multisig, creator, index, bump, vault_index, vault_bump, ephemeral_signer_bumps,
            message: VaultMessage {
                num_signers, num_writable_signers, num_writable_non_signers,
                account_keys, instructions, address_table_lookups,
            },
            message_offset, message_end,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigAction {
    AddMember(Member),
    RemoveMember(Key),
    ChangeThreshold(u16),
    SetTimeLock(u32),
    AddSpendingLimit { destinations_empty: bool, amount: u64, mint: Key },
    RemoveSpendingLimit(Key),
    SetRentCollector(Option<Key>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigTransaction {
    pub multisig: Key,
    pub creator: Key,
    pub index: u64,
    pub bump: u8,
    pub actions: Vec<ConfigAction>,
}

impl ConfigTransaction {
    pub fn parse(data: &[u8]) -> Result<Self, ParseError> {
        let mut r = Reader::new(data);
        r.expect_disc(&DISC_CONFIG_TX)?;
        let multisig = r.key()?;
        let creator = r.key()?;
        let index = r.u64()?;
        let bump = r.u8()?;
        let n = r.vec_len()?;
        let mut actions = Vec::with_capacity(n);
        for _ in 0..n {
            let a = match r.u8()? {
                0 => ConfigAction::AddMember(Member { key: r.key()?, mask: r.u8()? }),
                1 => ConfigAction::RemoveMember(r.key()?),
                2 => ConfigAction::ChangeThreshold(r.u16()?),
                3 => ConfigAction::SetTimeLock(r.u32()?),
                4 => {
                    let _create_key = r.key()?;
                    let _vault_index = r.u8()?;
                    let mint = r.key()?;
                    let amount = r.u64()?;
                    let period = r.u8()?;
                    if period > 3 { return Err(ParseError::BadTag); }
                    let _members = r.vec_keys()?;
                    let destinations = r.vec_keys()?;
                    ConfigAction::AddSpendingLimit { destinations_empty: destinations.is_empty(), amount, mint }
                }
                5 => ConfigAction::RemoveSpendingLimit(r.key()?),
                6 => ConfigAction::SetRentCollector(if r.option_tag()? { Some(r.key()?) } else { None }),
                // `#[non_exhaustive]` upstream: unknown variant => cannot verify
                _ => return Err(ParseError::BadTag),
            };
            actions.push(a);
        }
        Ok(Self { multisig, creator, index, bump, actions })
    }
}

// ---------- PDA seeds (Squads) ----------
pub const SEED_PREFIX: &[u8] = b"multisig";
pub const SEED_TRANSACTION: &[u8] = b"transaction";
pub const SEED_PROPOSAL: &[u8] = b"proposal";
pub const SEED_VAULT: &[u8] = b"vault";

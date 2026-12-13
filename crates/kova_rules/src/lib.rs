//! KOVA guard rules (spec: docs/dev-spec-v0.2.md).
//! Dependency-free so the same logic is unit-tested on the host and compiled into the
//! SBF guard program.

pub mod borsh;
pub mod classify;
pub mod config;
pub mod decide;
pub mod rotation;
pub mod guard_state;
#[cfg(not(target_os = "solana"))]
pub mod guard_ix;
#[cfg(not(target_os = "solana"))]
pub mod install;
pub mod proof;
pub mod scorer;
pub mod squads;

pub type Key = [u8; 32];

#[cfg(test)]
mod tests;

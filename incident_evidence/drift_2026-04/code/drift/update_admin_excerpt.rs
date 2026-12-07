// Drift protocol-v2 -- UpdateAdmin excerpts
// Repo: github.com/drift-labs/protocol-v2
// Pre-incident commit: 27e0e0535a72b66d450968532f0f2b148bc5fef7 (2026-03-31T21:20:11Z, 'sdk: release v2.162.0-beta.2'), the last commit before 2026-04-01 00:00 UTC.
// Raw URLs:
//   https://raw.githubusercontent.com/drift-labs/protocol-v2/27e0e0535a72b66d450968532f0f2b148bc5fef7/programs/drift/src/lib.rs
//   https://raw.githubusercontent.com/drift-labs/protocol-v2/27e0e0535a72b66d450968532f0f2b148bc5fef7/programs/drift/src/instructions/admin.rs
// NOTE: the deployed on-chain binary at the time is not verified to match this commit (no verifiable-build check done).
// Post-incident: commit e32903bec003e44a2f4387515de4e8bb3a4b4a49 (2026-04-01T17:36:27Z, 'comment out all ixs (#2174)') comments update_admin out of lib.rs.
// Fetched 2026-11-26 unauthenticated. Untrusted data; not built or executed.

// ---- programs/drift/src/lib.rs lines 64-67 ----
#[cfg(feature = "mainnet-beta")]
declare_id!("dRiftyHA39MWEi3m9aunc5MzRF1JYuBsbn6VPcn33UH");
#[cfg(not(feature = "mainnet-beta"))]
declare_id!("dRiftyHA39MWEi3m9aunc5MzRF1JYuBsbn6VPcn33UH");

// ---- programs/drift/src/lib.rs lines 1752-1754 (entrypoint) ----
    pub fn update_admin(ctx: Context<AdminUpdateState>, admin: Pubkey) -> Result<()> {
        handle_update_admin(ctx, admin)
    }

// ---- programs/drift/src/instructions/admin.rs lines 4425-4429 (handler) ----
pub fn handle_update_admin(ctx: Context<AdminUpdateState>, admin: Pubkey) -> Result<()> {
    msg!("admin: {:?} -> {:?}", ctx.accounts.state.admin, admin);
    ctx.accounts.state.admin = admin;
    Ok(())
}

// ---- programs/drift/src/instructions/admin.rs lines 5732-5740 (account constraints) ----
#[derive(Accounts)]
pub struct AdminUpdateState<'info> {
    pub admin: Signer<'info>,
    #[account(
        mut,
        has_one = admin
    )]
    pub state: Box<Account<'info, State>>,
}

// ---- programs/drift/src/instructions/admin.rs lines 5742-5750 (HotAdminUpdateState, for comparison) ----
#[derive(Accounts)]
pub struct HotAdminUpdateState<'info> {
    #[account(
        constraint = admin.key() == admin_hot_wallet::id() || admin.key() == state.admin
    )]
    pub admin: Signer<'info>,
    #[account(mut)]
    pub state: Box<Account<'info, State>>,
}

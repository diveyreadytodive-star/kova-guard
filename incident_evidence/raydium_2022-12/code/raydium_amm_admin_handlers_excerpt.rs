// EXCERPTS (verbatim, unmodified lines) from raydium-io/raydium-amm, fetched unauthenticated 2026-11-26
// Repo: https://github.com/raydium-io/raydium-amm
// Commit: b186b06df99f40a679264eb8937aa124eacaa679  ("Fix: add source code", 2023-12-25 -- FIRST public source commit, ~1 year AFTER the 2022-12-16 exploit)
// Raw base: https://raw.githubusercontent.com/raydium-io/raydium-amm/b186b06df99f40a679264eb8937aa124eacaa679/program/src/
// CAVEAT: this is the post-incident source. Raydium said it upgraded the program to remove the exploited admin control.
//   The exploit tx 3iyVof... calls SetParams (tag 6) with param=19 and only 3 accounts [amm, amm_authority, owner];
//   that param/branch does not exist in this code. The deployed Dec-2022 code is not publicly available here.
//   withdrawpnl's log strings in the exploit tx ("withdrawpnl need_take_coin:..., need_take_pc:...") match the msg! below,
//   so process_withdrawpnl logic is substantially the same as what ran on 2022-12-16.
// Downloaded files treated as untrusted data; not built or executed.

// ===== program/src/state.rs lines 353-375: AmmParams enum (SetParams param ids). NOTE: max id is 17; exploit tx used param 19, absent here.
// https://github.com/raydium-io/raydium-amm/blob/b186b06df99f40a679264eb8937aa124eacaa679/program/src/state.rs#L353-L375
#[cfg_attr(feature = "client", derive(Debug))]
#[derive(Copy, Clone)]
#[repr(u64)]
pub enum AmmParams {
    Status = 0u64,
    State = 1u64,
    OrderNum = 2u64,
    Depth = 3u64,
    AmountWave = 4u64,
    MinPriceMultiplier = 5u64,
    MaxPriceMultiplier = 6u64,
    MinSize = 7u64,
    VolMaxCutRatio = 8u64,
    Fees = 9u64,
    AmmOwner = 10u64,
    SetOpenTime = 11u64,
    LastOrderDistance = 12u64,
    InitOrderDepth = 13u64,
    SetSwitchTime = 14u64,
    ClearOpenTime = 15u64,
    Seperate = 16u64,
    UpdateOpenOrder = 17u64,
}

// ===== program/src/state.rs lines 567-596: StateData.need_take_pnl_coin / need_take_pnl_pc (the values the attacker set)
// https://github.com/raydium-io/raydium-amm/blob/b186b06df99f40a679264eb8937aa124eacaa679/program/src/state.rs#L567-L596
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateData {
    /// delay to take pnl coin
    pub need_take_pnl_coin: u64,
    /// delay to take pnl pc
    pub need_take_pnl_pc: u64,
    /// total pnl pc
    pub total_pnl_pc: u64,
    /// total pnl coin
    pub total_pnl_coin: u64,
    /// ido pool open time
    pub pool_open_time: u64,
    /// padding for future updates
    pub padding: [u64; 2],
    /// switch from orderbookonly to init
    pub orderbook_to_init_time: u64,

    /// swap coin in amount
    pub swap_coin_in_amount: u128,
    /// swap pc out amount
    pub swap_pc_out_amount: u128,
    /// charge pc as swap fee while swap pc to coin
    pub swap_acc_pc_fee: u64,

    /// swap pc in amount
    pub swap_pc_in_amount: u128,
    /// swap coin out amount
    pub swap_coin_out_amount: u128,
    /// charge coin as swap fee while swap coin to pc

// ===== program/src/processor.rs lines 89-101: config_feature (mainnet) amm_owner id in published source = GThUX1Atko4tqhN2NaiTazWSeFWMuiUvfFnyJyUghFMJ (post-incident owner; the compromised 2022 owner was HggGrUeg4ReGvpPMLJMFKV69NTXL1r4wQ9Pk9Ljutwyv)
// https://github.com/raydium-io/raydium-amm/blob/b186b06df99f40a679264eb8937aa124eacaa679/program/src/processor.rs#L89-L101
}
#[cfg(not(any(feature = "localnet", feature = "devnet")))]
pub mod config_feature {
    pub mod amm_owner {
        solana_program::declare_id!("GThUX1Atko4tqhN2NaiTazWSeFWMuiUvfFnyJyUghFMJ");
    }
    pub mod openbook_program {
        solana_program::declare_id!("srmqPvymJeFKQ4zGQed1GFppgkRHL9kaELCbyksJtPX");
    }
    pub mod referrer_pc_wallet {
        solana_program::declare_id!("FCxGKqGSVeV1d3WsmAXt45A5iQdCS6kKCeJy3EUBigMG");
    }
    pub mod create_pool_fee_address {

// ===== program/src/instruction.rs lines 405-486: AmmInstruction::unpack - tag 6 = SetParams (param u8 + payload), tag 7 = WithdrawPnl
// https://github.com/raydium-io/raydium-amm/blob/b186b06df99f40a679264eb8937aa124eacaa679/program/src/instruction.rs#L405-L486
            3 => {
                let (max_coin_amount, rest) = Self::unpack_u64(rest)?;
                let (max_pc_amount, rest) = Self::unpack_u64(rest)?;
                let (base_side, _rest) = Self::unpack_u64(rest)?;
                Self::Deposit(DepositInstruction {
                    max_coin_amount,
                    max_pc_amount,
                    base_side,
                })
            }
            4 => {
                let (amount, _rest) = Self::unpack_u64(rest)?;
                Self::Withdraw(WithdrawInstruction { amount })
            }
            5 => Self::MigrateToOpenBook,
            6 => {
                let (param, rest) = Self::unpack_u8(rest)?;
                match AmmParams::from_u64(param as u64) {
                    AmmParams::AmmOwner => {
                        if rest.len() >= 32 {
                            let new_pubkey = array_ref![rest, 0, 32];
                            Self::SetParams(SetParamsInstruction {
                                param,
                                value: None,
                                new_pubkey: Some(Pubkey::new_from_array(*new_pubkey)),
                                fees: None,
                                last_order_distance: None,
                            })
                        } else {
                            return Err(ProgramError::InvalidInstructionData.into());
                        }
                    }
                    AmmParams::Fees => {
                        if rest.len() >= Fees::LEN {
                            let (fees, _rest) = rest.split_at(Fees::LEN);
                            let fees = Fees::unpack_from_slice(fees)?;
                            Self::SetParams(SetParamsInstruction {
                                param,
                                value: None,
                                new_pubkey: None,
                                fees: Some(fees),
                                last_order_distance: None,
                            })
                        } else {
                            return Err(ProgramError::InvalidInstructionData.into());
                        }
                    }
                    AmmParams::LastOrderDistance => {
                        if rest.len() >= 16 {
                            let (last_order_numerator, rest) = Self::unpack_u64(rest)?;
                            let (last_order_denominator, _rest) = Self::unpack_u64(rest)?;
                            Self::SetParams(SetParamsInstruction {
                                param,
                                value: None,
                                new_pubkey: None,
                                fees: None,
                                last_order_distance: Some(LastOrderDistance {
                                    last_order_numerator,
                                    last_order_denominator,
                                }),
                            })
                        } else {
                            return Err(ProgramError::InvalidInstructionData.into());
                        }
                    }
                    _ => {
                        if rest.len() >= 8 {
                            let (value, _rest) = Self::unpack_u64(rest)?;
                            Self::SetParams(SetParamsInstruction {
                                param,
                                value: Some(value),
                                new_pubkey: None,
                                fees: None,
                                last_order_distance: None,
                            })
                        } else {
                            return Err(ProgramError::InvalidInstructionData.into());
                        }
                    }
                }
            }
            7 => Self::WithdrawPnl,

// ===== program/src/processor.rs lines 1524-1802: process_withdrawpnl - transfers need_take_pnl_coin/pc from pool vaults to the signer-chosen pnl accounts, then zeroes them
// https://github.com/raydium-io/raydium-amm/blob/b186b06df99f40a679264eb8937aa124eacaa679/program/src/processor.rs#L1524-L1802
    pub fn process_withdrawpnl(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
        const ACCOUNT_LEN: usize = 17;
        let input_account_len = accounts.len();
        if input_account_len != ACCOUNT_LEN && input_account_len != ACCOUNT_LEN + 1 {
            return Err(AmmError::WrongAccountsNumber.into());
        }
        let account_info_iter = &mut accounts.iter();
        let token_program_info = next_account_info(account_info_iter)?;

        let amm_info = next_account_info(account_info_iter)?;
        let amm_config_info = next_account_info(account_info_iter)?;
        let amm_authority_info = next_account_info(account_info_iter)?;
        let amm_open_orders_info = next_account_info(account_info_iter)?;
        let amm_coin_vault_info = next_account_info(account_info_iter)?;
        let amm_pc_vault_info = next_account_info(account_info_iter)?;
        let user_pnl_coin_info = next_account_info(account_info_iter)?;
        let user_pnl_pc_info = next_account_info(account_info_iter)?;
        let pnl_owner_info = next_account_info(account_info_iter)?;
        let amm_target_orders_info = next_account_info(account_info_iter)?;

        let market_program_info = next_account_info(account_info_iter)?;
        let market_info = next_account_info(account_info_iter)?;
        let market_event_queue_info = next_account_info(account_info_iter)?;
        let market_coin_vault_info = next_account_info(account_info_iter)?;
        let market_pc_vault_info = next_account_info(account_info_iter)?;
        let market_vault_signer = next_account_info(account_info_iter)?;
        let mut referrer_pc_wallet = None;
        if input_account_len == ACCOUNT_LEN + 1 {
            referrer_pc_wallet = Some(next_account_info(account_info_iter)?);
            let referrer_pc_token =
                Self::unpack_token_account(&referrer_pc_wallet.unwrap(), token_program_info.key)?;
            check_assert_eq!(
                referrer_pc_token.owner,
                config_feature::referrer_pc_wallet::id(),
                "referrer_pc_owner",
                AmmError::InvalidOwner
            );
        }

        let mut amm = AmmInfo::load_mut_checked(&amm_info, program_id)?;
        if *amm_authority_info.key
            != Self::authority_id(program_id, AUTHORITY_AMM, amm.nonce as u8)?
        {
            return Err(AmmError::InvalidProgramAddress.into());
        }
        if amm_info.owner != program_id {
            return Err(AmmError::InvalidOwner.into());
        }

        let (pda, _) = Pubkey::find_program_address(&[&AMM_CONFIG_SEED], program_id);
        if pda != *amm_config_info.key || amm_config_info.owner != program_id {
            return Err(AmmError::InvalidConfigAccount.into());
        }
        let amm_config = AmmConfig::load_checked(&amm_config_info, program_id)?;

        if !pnl_owner_info.is_signer
            || (*pnl_owner_info.key != config_feature::amm_owner::ID
                && *pnl_owner_info.key != amm_config.pnl_owner)
        {
            return Err(AmmError::InvalidSignAccount.into());
        }
        // withdrawpnl in all status except Uninitialized
        if amm.status == AmmStatus::Uninitialized.into_u64() {
            msg!(&format!("withdrawpnl: status {}", amm.status));
            return Err(AmmError::InvalidStatus.into());
        }
        check_assert_eq!(
            *market_info.key,
            amm.market,
            "market",
            AmmError::InvalidMarket
        );
        check_assert_eq!(
            *amm_coin_vault_info.key,
            amm.coin_vault,
            "coin_vault",
            AmmError::InvalidCoinVault
        );
        check_assert_eq!(
            *amm_pc_vault_info.key,
            amm.pc_vault,
            "pc_vault",
            AmmError::InvalidPCVault
        );
        check_assert_eq!(
            *token_program_info.key,
            spl_token::id(),
            "spl_token_program",
            AmmError::InvalidSplTokenProgram
        );
        let spl_token_program_id = token_program_info.key;
        check_assert_eq!(
            *market_program_info.key,
            amm.market_program,
            "market_program",
            AmmError::InvalidMarketProgram
        );
        check_assert_eq!(
            *amm_open_orders_info.key,
            amm.open_orders,
            "open_orders",
            AmmError::InvalidOpenOrders
        );
        check_assert_eq!(
            *amm_target_orders_info.key,
            amm.target_orders,
            "target_orders",
            AmmError::InvalidTargetOrders
        );
        let amm_coin_vault =
            Self::unpack_token_account(&amm_coin_vault_info, spl_token_program_id)?;
        let amm_pc_vault = Self::unpack_token_account(&amm_pc_vault_info, spl_token_program_id)?;
        let user_pnl_coin = Self::unpack_token_account(&user_pnl_coin_info, spl_token_program_id)?;
        let user_pnl_pc = Self::unpack_token_account(&user_pnl_pc_info, spl_token_program_id)?;
        let mut target_orders =
            TargetOrders::load_mut_checked(&amm_target_orders_info, program_id, amm_info.key)?;
        if amm_coin_vault.mint != amm.coin_vault_mint || user_pnl_coin.mint != amm.coin_vault_mint {
            return Err(AmmError::InvalidCoinMint.into());
        }
        if amm_pc_vault.mint != amm.pc_vault_mint || user_pnl_pc.mint != amm.pc_vault_mint {
            return Err(AmmError::InvalidPCMint.into());
        }

        let (market_state, open_orders) = Self::load_serum_market_order(
            market_info,
            amm_open_orders_info,
            amm_authority_info,
            &amm,
            false,
        )?;

        msg!(arrform!(
            LOG_SIZE,
            "withdrawpnl need_take_coin:{}, need_take_pc:{}",
            amm.state_data.need_take_pnl_coin,
            amm.state_data.need_take_pnl_pc
        )
        .as_str());

        let (mut total_pc_without_take_pnl, mut total_coin_without_take_pnl) =
            Calculator::calc_total_without_take_pnl(
                amm_pc_vault.amount,
                amm_coin_vault.amount,
                &open_orders,
                &amm,
                &market_state,
                &market_event_queue_info,
                &amm_open_orders_info,
            )?;
        let x1 = Calculator::normalize_decimal_v2(
            total_pc_without_take_pnl,
            amm.pc_decimals,
            amm.sys_decimal_value,
        );
        let y1 = Calculator::normalize_decimal_v2(
            total_coin_without_take_pnl,
            amm.coin_decimals,
            amm.sys_decimal_value,
        );
        msg!(arrform!(
            LOG_SIZE,
            "withdrawpnl total_pc:{}, total_pc:{}, x:{}, y:{}",
            total_pc_without_take_pnl,
            total_coin_without_take_pnl,
            x1,
            y1
        )
        .as_str());

        // calc and update pnl
        let (delta_x, delta_y) = Self::calc_take_pnl(
            &target_orders,
            &mut amm,
            &mut total_pc_without_take_pnl,
            &mut total_coin_without_take_pnl,
            x1.as_u128().into(),
            y1.as_u128().into(),
        )?;
        msg!(arrform!(LOG_SIZE, "withdrawpnl total_pc:{}, total_pc:{}, delta_x:{}, delta_y:{}, need_take_coin:{}, need_take_pc:{}",total_pc_without_take_pnl, total_coin_without_take_pnl, delta_x, delta_y, amm.state_data.need_take_pnl_coin, amm.state_data.need_take_pnl_pc).as_str());

        if amm.state_data.need_take_pnl_coin <= amm_coin_vault.amount
            && amm.state_data.need_take_pnl_pc <= amm_pc_vault.amount
        {
            // coin & pc is enough, transfer directly
            Invokers::token_transfer_with_authority(
                token_program_info.clone(),
                amm_coin_vault_info.clone(),
                user_pnl_coin_info.clone(),
                amm_authority_info.clone(),
                AUTHORITY_AMM,
                amm.nonce as u8,
                amm.state_data.need_take_pnl_coin,
            )?;
            Invokers::token_transfer_with_authority(
                token_program_info.clone(),
                amm_pc_vault_info.clone(),
                user_pnl_pc_info.clone(),
                amm_authority_info.clone(),
                AUTHORITY_AMM,
                amm.nonce as u8,
                amm.state_data.need_take_pnl_pc,
            )?;
            // clear need take pnl
            amm.state_data.need_take_pnl_coin = 0u64;
            amm.state_data.need_take_pnl_pc = 0u64;
            // update target_orders.calc_pnl_x & target_orders.calc_pnl_y
            target_orders.calc_pnl_x = x1.checked_sub(U128::from(delta_x)).unwrap().as_u128();
            target_orders.calc_pnl_y = y1.checked_sub(U128::from(delta_y)).unwrap().as_u128();
        } else if amm.state_data.need_take_pnl_coin
            <= amm_coin_vault
                .amount
                .checked_add(open_orders.native_coin_free)
                .unwrap()
            && amm.state_data.need_take_pnl_pc
                <= amm_pc_vault
                    .amount
                    .checked_add(open_orders.native_pc_free)
                    .unwrap()
        {
            // settle & transfer
            Invokers::invoke_dex_settle_funds(
                market_program_info.clone(),
                market_info.clone(),
                amm_open_orders_info.clone(),
                amm_authority_info.clone(),
                market_coin_vault_info.clone(),
                market_pc_vault_info.clone(),
                amm_coin_vault_info.clone(),
                amm_pc_vault_info.clone(),
                market_vault_signer.clone(),
                token_program_info.clone(),
                referrer_pc_wallet.clone(),
                AUTHORITY_AMM,
                amm.nonce as u8,
            )?;
            Invokers::token_transfer_with_authority(
                token_program_info.clone(),
                amm_coin_vault_info.clone(),
                user_pnl_coin_info.clone(),
                amm_authority_info.clone(),
                AUTHORITY_AMM,
                amm.nonce as u8,
                amm.state_data.need_take_pnl_coin,
            )?;
            Invokers::token_transfer_with_authority(
                token_program_info.clone(),
                amm_pc_vault_info.clone(),
                user_pnl_pc_info.clone(),
                amm_authority_info.clone(),
                AUTHORITY_AMM,
                amm.nonce as u8,
                amm.state_data.need_take_pnl_pc,
            )?;
            // clear need take pnl
            amm.state_data.need_take_pnl_coin = 0u64;
            amm.state_data.need_take_pnl_pc = 0u64;
            // update target_orders.calc_pnl_x & target_orders.calc_pnl_y
            target_orders.calc_pnl_x = x1.checked_sub(U128::from(delta_x)).unwrap().as_u128();
            target_orders.calc_pnl_y = y1.checked_sub(U128::from(delta_y)).unwrap().as_u128();
        } else if amm.state_data.need_take_pnl_coin
            >= amm_coin_vault
                .amount
                .checked_add(open_orders.native_coin_total)
                .unwrap()
            || amm.state_data.need_take_pnl_pc
                >= amm_pc_vault
                    .amount
                    .checked_add(open_orders.native_pc_total)
                    .unwrap()
        {
            // calc error need to disable
            amm.state = AmmState::CancelAllOrdersState.into_u64();
            amm.status = AmmStatus::Disabled.into_u64();
        }

        Ok(())
    }

    /// Processes an [Withdraw](enum.Instruction.html).

// ===== program/src/processor.rs lines 5150-5410: process_set_params - published (post-fix) version: requires 16 accounts, owner = config_feature::amm_owner; no param 19 branch
// https://github.com/raydium-io/raydium-amm/blob/b186b06df99f40a679264eb8937aa124eacaa679/program/src/processor.rs#L5150-L5410
    pub fn process_set_params(
        program_id: &Pubkey,
        accounts: &[AccountInfo],
        setparams: SetParamsInstruction,
    ) -> ProgramResult {
        let account_info_iter = &mut accounts.iter();
        let token_program_info = next_account_info(account_info_iter)?;

        let amm_info = next_account_info(account_info_iter)?;
        let amm_authority_info = next_account_info(account_info_iter)?;
        let amm_open_orders_info = next_account_info(account_info_iter)?;
        let amm_target_orders_info = next_account_info(account_info_iter)?;
        let amm_coin_vault_info = next_account_info(account_info_iter)?;
        let amm_pc_vault_info = next_account_info(account_info_iter)?;

        let market_program_info = next_account_info(account_info_iter)?;
        let market_info = next_account_info(account_info_iter)?;
        let market_coin_vault_info = next_account_info(account_info_iter)?;
        let market_pc_vault_info = next_account_info(account_info_iter)?;
        let market_vault_signer = next_account_info(account_info_iter)?;
        let market_event_q_info = next_account_info(account_info_iter)?;
        let market_bids_info = next_account_info(account_info_iter)?;
        let market_asks_info = next_account_info(account_info_iter)?;

        let amm_owner_info = next_account_info(account_info_iter)?;

        if *token_program_info.key != spl_token::ID {
            return Err(AmmError::InvalidSplTokenProgram.into());
        }
        let mut amm = AmmInfo::load_mut_checked(&amm_info, program_id)?;
        if *amm_authority_info.key
            != Self::authority_id(program_id, AUTHORITY_AMM, amm.nonce as u8)?
        {
            return Err(AmmError::InvalidProgramAddress.into());
        }
        if amm_info.owner != program_id {
            return Err(AmmError::InvalidOwner.into());
        }
        if !amm_owner_info.is_signer || *amm_owner_info.key != config_feature::amm_owner::ID {
            return Err(AmmError::InvalidSignAccount.into());
        }
        if *market_program_info.key != amm.market_program {
            return Err(AmmError::InvalidMarketProgram.into());
        }
        if *market_info.key != amm.market {
            return Err(AmmError::InvalidMarket.into());
        }
        if *amm_open_orders_info.key != amm.open_orders {
            return Err(AmmError::InvalidOpenOrders.into());
        }
        if amm.coin_vault != *amm_coin_vault_info.key {
            return Err(AmmError::InvalidCoinVault.into());
        }
        if amm.pc_vault != *amm_pc_vault_info.key {
            return Err(AmmError::InvalidPCVault.into());
        }
        if amm.target_orders != *amm_target_orders_info.key {
            return Err(AmmError::InvalidTargetOrders.into());
        }
        // cancel amm orders in openbook
        Self::do_cancel_amm_orders(
            &amm,
            amm_authority_info,
            amm_open_orders_info,
            market_program_info,
            market_info,
            market_bids_info,
            market_asks_info,
            market_event_q_info,
            AUTHORITY_AMM,
        )?;
        Invokers::invoke_dex_settle_funds(
            market_program_info.clone(),
            market_info.clone(),
            amm_open_orders_info.clone(),
            amm_authority_info.clone(),
            market_coin_vault_info.clone(),
            market_pc_vault_info.clone(),
            amm_coin_vault_info.clone(),
            amm_pc_vault_info.clone(),
            market_vault_signer.clone(),
            token_program_info.clone(),
            None,
            AUTHORITY_AMM,
            amm.nonce as u8,
        )?;

        let param = setparams.param;
        let mut set_valid = false;
        match AmmParams::from_u64(param as u64) {
            AmmParams::Status => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                if AmmStatus::valid_status(value) {
                    amm.status = value as u64;
                    set_valid = true;
                }
            }
            AmmParams::State => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                if AmmState::valid_state(value) {
                    amm.state = value as u64;
                    set_valid = true;
                }
            }
            AmmParams::OrderNum => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                if value > MAX_ORDER_LIMIT as u64 {
                    return Err(AmmError::InvalidInput.into());
                }
                amm.order_num = value as u64;
                set_valid = true;
            }
            AmmParams::Depth => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                if value > 0 && value < 100 {
                    amm.depth = value as u64;
                    set_valid = true;
                }
            }
            AmmParams::AmountWave => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                amm.amount_wave = value;
                set_valid = true;
            }
            AmmParams::MinPriceMultiplier => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                if value < amm.max_price_multiplier {
                    amm.min_price_multiplier = value;
                    set_valid = true;
                }
            }
            AmmParams::MaxPriceMultiplier => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                if value > amm.max_price_multiplier {
                    amm.max_price_multiplier = value;
                    set_valid = true;
                }
            }
            AmmParams::VolMaxCutRatio => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                if value <= TEN_THOUSAND {
                    amm.vol_max_cut_ratio = value;
                    set_valid = true;
                }
            }
            AmmParams::Seperate => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                if value <= TEN_THOUSAND {
                    amm.fees.min_separate_numerator = value;
                    set_valid = true;
                }
            }
            AmmParams::Fees => {
                let fees = match setparams.fees {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                fees.validate()?;
                amm.fees = fees;
                set_valid = true;
            }
            AmmParams::AmmOwner => {
                let new_pubkey = match setparams.new_pubkey {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                amm.amm_owner = new_pubkey;
                set_valid = true;
            }
            AmmParams::SetOpenTime => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                amm.state_data.pool_open_time = value as u64;
                set_valid = true;
            }
            AmmParams::LastOrderDistance => {
                let mut target = TargetOrders::load_mut_checked(
                    &amm_target_orders_info,
                    program_id,
                    amm_info.key,
                )?;
                let distance = match setparams.last_order_distance {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                target.last_order_numerator = distance.last_order_numerator;
                target.last_order_denominator = distance.last_order_denominator;
                set_valid = true;
            }
            AmmParams::InitOrderDepth => {
                amm.order_num = 7u64;
                amm.depth = 3u64;
                set_valid = true;
            }
            AmmParams::SetSwitchTime => {
                let value = match setparams.value {
                    Some(a) => a,
                    None => return Err(AmmError::InvalidInput.into()),
                };
                amm.state_data.orderbook_to_init_time = value as u64;
                set_valid = true;
            }
            AmmParams::ClearOpenTime => {
                amm.state_data.pool_open_time = 0;
                amm.state_data.orderbook_to_init_time = 0;
                set_valid = true;
            }
            AmmParams::UpdateOpenOrder => {
                let new_open_orders_info = next_account_info(account_info_iter)?;
                amm.open_orders = *new_open_orders_info.key;
                let (_market_state, _open_orders) = Processor::load_serum_market_order(
                    market_info,
                    new_open_orders_info,
                    amm_authority_info,
                    &amm,
                    false,
                )?;
                set_valid = true;
            }
            _ => {
                return Err(AmmError::InvalidInput.into());
            }
        }
        if set_valid {
            amm.state = AmmState::CancelAllOrdersState.into_u64();
            amm.reset_flag = AmmResetFlag::ResetYes.into_u64();
        } else {
            return Err(AmmError::InvalidParamsSet.into());
        }
        Ok(())
    }


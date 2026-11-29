//! Global account for the Pump.fun Solana Program
//!
//! This module contains the definition for the global configuration account.
//!
//! # Global Account
//!
//! The global account is used to store the global configuration for the Pump.fun program.
//!
//! # Fields
//!
//! - `discriminator`: Unique identifier for the global account
//! - `initialized`: Whether the global account has been initialized
//! - `authority`: Authority pubkey that can modify settings
//! - `fee_recipient`: Account that receives fees
//! - `initial_virtual_token_reserves`: Initial virtual token reserves for price calculations
//! - `initial_virtual_sol_reserves`: Initial virtual SOL reserves for price calculations
//! - `initial_real_token_reserves`: Initial actual token reserves available for trading
//! - `token_total_supply`: Total supply of tokens
//! - `fee_basis_points`: Fee in basis points (1/100th of a percent)
//! - `withdraw_authority`: Authority that can withdraw fees
//! - `enable_migrate`: Whether migration is enabled
//! - `pool_migration_fee`: Fee for pool migration
//! - `creator_fee`: Fee for creators
//! - `fee_recipients`: Array of fee recipient accounts

use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;

use crate::instruction::utils::pumpfun::global_constants::{
    AUTHORITY, CREATOR_FEE, ENABLE_MIGRATE, FEE_BASIS_POINTS, FEE_RECIPIENT, GLOBAL_ACCOUNT,
    INITIAL_REAL_TOKEN_RESERVES, INITIAL_VIRTUAL_SOL_RESERVES, INITIAL_VIRTUAL_TOKEN_RESERVES,
    POOL_MIGRATION_FEE, PUMPFUN_AMM_FEE_1, PUMPFUN_AMM_FEE_2, PUMPFUN_AMM_FEE_3, PUMPFUN_AMM_FEE_4,
    PUMPFUN_AMM_FEE_5, PUMPFUN_AMM_FEE_6, PUMPFUN_AMM_FEE_7, TOKEN_TOTAL_SUPPLY,
    WITHDRAW_AUTHORITY,
};

/// Represents the global configuration account for token pricing and fees
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalAccount {
    /// Unique identifier for the global account
    pub discriminator: u64,
    /// Pubkey of the global account  
    pub account: Pubkey,
    /// Whether the global account has been initialized
    pub initialized: bool,
    /// Authority that can modify global settings
    pub authority: Pubkey,
    /// Account that receives fees
    pub fee_recipient: Pubkey,
    /// Initial virtual token reserves for price calculations
    pub initial_virtual_token_reserves: u64,
    /// Initial virtual SOL reserves for price calculations
    pub initial_virtual_sol_reserves: u64,
    /// Initial actual token reserves available for trading
    pub initial_real_token_reserves: u64,
    /// Total supply of tokens
    pub token_total_supply: u64,
    /// Fee in basis points (1/100th of a percent)
    pub fee_basis_points: u64,
    /// Authority that can withdraw fees
    pub withdraw_authority: Pubkey,
    /// Whether migration is enabled
    pub enable_migrate: bool,
    /// Fee for pool migration
    pub pool_migration_fee: u64,
    /// Fee for creators
    pub creator_fee: u64,
    /// Array of fee recipient accounts
    pub fee_recipients: [Pubkey; 7],
}

impl GlobalAccount {
    /// Creates a new global account instance
    pub fn new() -> Self {
        Self {
            discriminator: 0,
            account: GLOBAL_ACCOUNT,
            initialized: true,
            authority: AUTHORITY,
            fee_recipient: FEE_RECIPIENT,
            initial_virtual_token_reserves: INITIAL_VIRTUAL_TOKEN_RESERVES,
            initial_virtual_sol_reserves: INITIAL_VIRTUAL_SOL_RESERVES,
            initial_real_token_reserves: INITIAL_REAL_TOKEN_RESERVES,
            token_total_supply: TOKEN_TOTAL_SUPPLY,
            fee_basis_points: FEE_BASIS_POINTS,
            withdraw_authority: WITHDRAW_AUTHORITY,
            enable_migrate: ENABLE_MIGRATE,
            pool_migration_fee: POOL_MIGRATION_FEE,
            creator_fee: CREATOR_FEE,
            fee_recipients: [
                PUMPFUN_AMM_FEE_1,
                PUMPFUN_AMM_FEE_2,
                PUMPFUN_AMM_FEE_3,
                PUMPFUN_AMM_FEE_4,
                PUMPFUN_AMM_FEE_5,
                PUMPFUN_AMM_FEE_6,
                PUMPFUN_AMM_FEE_7,
            ],
        }
    }

    /// Calculates the initial amount of tokens received for a given SOL amount
    ///
    /// # Arguments
    /// * `amount` - Amount of SOL to spend
    ///
    /// # Returns
    /// Amount of tokens that would be received
    pub fn get_initial_buy_price(&self, amount: u64) -> u64 {
        if amount == 0 {
            return 0;
        }

        let n: u128 = (self.initial_virtual_sol_reserves as u128)
            * (self.initial_virtual_token_reserves as u128);
        let i: u128 = (self.initial_virtual_sol_reserves as u128) + (amount as u128);
        let r: u128 = n / i + 1;
        let s: u128 = (self.initial_virtual_token_reserves as u128) - r;

        if s < (self.initial_real_token_reserves as u128) {
            s as u64
        } else {
            self.initial_real_token_reserves
        }
    }
}


/// Caller-owned block0 quote context. Refresh Global through an account subscription
/// or a cold RPC read, and update current_slot before quoting; never fetch on the hot path.
#[derive(Debug, Clone, Copy)]
pub struct PumpBlock0Fee {
    pub block0_tax_bps: u64,
    pub current_slot: u64,
}

impl PumpBlock0Fee {
    /// Decode the full Pump Global account, including its discriminator.
    /// Legacy 1096-byte accounts have no tax; truncated new tails are rejected.
    pub fn from_global_account_data(data: &[u8], current_slot: u64) -> Option<Self> {
        use crate::instruction::utils::pumpfun::GLOBAL_ACCOUNT_DISCRIMINATOR;
        if data.get(..8)? != GLOBAL_ACCOUNT_DISCRIMINATOR || data.len() < 1096 {
            return None;
        }
        let block0_tax_bps = if data.len() == 1096 {
            0
        } else {
            u64::from_le_bytes(data.get(1096..1104)?.try_into().ok()?)
        };
        Some(Self { block0_tax_bps, current_slot })
    }

    #[inline]
    pub fn effective_bps(&self, curve: &crate::common::bonding_curve::BondingCurveAccount, user: &Pubkey) -> u64 {
        if curve.created_at_slot != 0
            && self.current_slot <= curve.created_at_slot
            && *user != curve.tax_exempt_creator
        {
            self.block0_tax_bps
        } else {
            0
        }
    }
}

#[cfg(test)]
mod block0_tests {
    use super::*;
    use crate::common::bonding_curve::BondingCurveAccount;

    #[test]
    fn block0_decodes_global_and_rejects_truncated_or_wrong_accounts() {
        let mut data = vec![0; 1104];
        data[..8].copy_from_slice(&crate::instruction::utils::pumpfun::GLOBAL_ACCOUNT_DISCRIMINATOR);
        data[1096..1104].copy_from_slice(&250u64.to_le_bytes());
        assert_eq!(PumpBlock0Fee::from_global_account_data(&data, 100).unwrap().block0_tax_bps, 250);
        assert_eq!(PumpBlock0Fee::from_global_account_data(&data[..1096], 100).unwrap().block0_tax_bps, 0);
        for len in 1097..1104 {
            assert!(PumpBlock0Fee::from_global_account_data(&data[..len], 100).is_none());
        }
        data[0] ^= 1;
        assert!(PumpBlock0Fee::from_global_account_data(&data, 100).is_none());
    }

    #[test]
    fn block0_curve_offsets_and_immutable_creator_exemption() {
        let exempt = Pubkey::new_unique();
        let other = Pubkey::new_unique();
        let mut body = vec![0; 198];
        body[41..73].copy_from_slice(other.as_ref()); // holder rewards PDA / changed creator
        body[158..166].copy_from_slice(&100u64.to_le_bytes());
        body[166..198].copy_from_slice(exempt.as_ref());
        let curve = BondingCurveAccount::decode_body(&body).unwrap();
        assert_eq!(curve.created_at_slot, 100);
        assert_eq!(curve.tax_exempt_creator, exempt);
        for slot in [99, 100, 101] {
            let fee = PumpBlock0Fee { block0_tax_bps: 250, current_slot: slot };
            assert_eq!(fee.effective_bps(&curve, &exempt), 0);
            assert_eq!(fee.effective_bps(&curve, &other), if slot <= 100 { 250 } else { 0 });
        }
        let legacy = BondingCurveAccount::decode_body(&body[..158]).unwrap();
        assert_eq!(legacy.created_at_slot, 0);
        assert_eq!(legacy.tax_exempt_creator, Pubkey::default());
        assert_eq!(PumpBlock0Fee { block0_tax_bps: 250, current_slot: 0 }.effective_bps(&legacy, &other), 0);
        for len in 159..198 {
            assert!(BondingCurveAccount::decode_body(&body[..len]).is_none());
        }
        assert_eq!(PumpBlock0Fee { block0_tax_bps: 0, current_slot: 100 }.effective_bps(&curve, &other), 0);
    }
}

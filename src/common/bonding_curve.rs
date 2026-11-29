//! Bonding curve account for the Pump.fun Solana Program
//!
//! This module contains the definition for the bonding curve account.
//!
//! # Bonding Curve Account
//!
//! The bonding curve account is used to manage token pricing and liquidity.
//!
//! # Fields
//!
//! - `discriminator`: Unique identifier for the bonding curve
//! - `virtual_token_reserves`: Virtual token reserves used for price calculations
//! - `virtual_sol_reserves`: Virtual SOL reserves used for price calculations
//! - `real_token_reserves`: Actual token reserves available for trading
//! - `real_sol_reserves`: Actual SOL reserves available for trading
//! - `token_total_supply`: Total supply of tokens
//! - `complete`: Whether the bonding curve is complete/finalized
//!
//! # Methods
//!
//! - `new`: Creates a new bonding curve instance
//! - `get_buy_price`: Calculates the amount of tokens received for a given SOL amount
//! - `get_sell_price`: Calculates the amount of SOL received for selling tokens
//! - `get_market_cap_sol`: Calculates the current market cap in SOL
//! - `get_final_market_cap_sol`: Calculates the final market cap in SOL after all tokens are sold
//! - `get_buy_out_price`: Calculates the price to buy out all remaining tokens

use borsh::BorshDeserialize;
use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;

use crate::instruction::utils::pumpfun::global_constants::{
    INITIAL_REAL_TOKEN_RESERVES, INITIAL_VIRTUAL_SOL_RESERVES, INITIAL_VIRTUAL_TOKEN_RESERVES,
    INITIAL_VIRTUAL_USDC_RESERVES, TOKEN_TOTAL_SUPPLY,
};
use crate::instruction::utils::pumpfun::{get_bonding_curve_pda, get_creator_vault_pda};

/// Represents the global configuration account for token pricing and fees
#[derive(Debug, Clone, Serialize, Deserialize, Default, BorshDeserialize)]
pub struct BondingCurveAccount {
    /// Immutable creation slot; zero for pre-block0 curves.
    #[borsh(skip)]
    #[serde(default)]
    pub created_at_slot: u64,
    /// Creation-time exempt wallet, not the mutable creator or holder rewards PDA.
    #[borsh(skip)]
    #[serde(default)]
    pub tax_exempt_creator: Pubkey,
    #[borsh(skip)]
    #[serde(default)]
    pub creator_fee_bps: u64,
    #[borsh(skip)]
    #[serde(default)]
    pub can_edit_creator_fee: bool,
    #[borsh(skip)]
    #[serde(default)]
    pub is_holder_reward: bool,
    #[borsh(skip)]
    #[serde(default)]
    pub creator_fee: u64,
    #[borsh(skip)]
    #[serde(default)]
    pub protocol_fees: u64,
    #[borsh(skip)]
    #[serde(default)]
    pub depth: u8,
    #[borsh(skip)]
    #[serde(default)]
    pub initial_virtual_quote_reserves: u64,
    #[borsh(skip)]
    #[serde(default)]
    pub post_complete_base_out: u64,
    #[borsh(skip)]
    #[serde(default)]
    pub post_complete_quote_in: u64,
    /// Unique identifier for the bonding curve
    #[borsh(skip)]
    pub discriminator: u64,
    /// Account address
    #[borsh(skip)]
    pub account: Pubkey,
    /// Virtual token reserves used for price calculations
    pub virtual_token_reserves: u64,
    /// Virtual SOL reserves used for price calculations
    pub virtual_sol_reserves: u64,
    /// Actual token reserves available for trading
    pub real_token_reserves: u64,
    /// Actual SOL reserves available for trading
    pub real_sol_reserves: u64,
    /// Total supply of tokens
    pub token_total_supply: u64,
    /// Whether the bonding curve is complete/finalized
    pub complete: bool,
    /// Creator of the bonding curve
    pub creator: Pubkey,
    /// Whether this is a mayhem mode token (Token2022)
    pub is_mayhem_mode: bool,
    /// Whether this coin has cashback enabled (creator fee redirected to users)
    pub is_cashback_coin: bool,
    /// Quote mint for V2 curves. Defaults to WSOL for legacy/event payloads that do not expose it.
    pub quote_mint: Pubkey,
}

impl BondingCurveAccount {
    /// Decode a discriminator-free curve body, retaining appended state and accepting legacy tails.
    pub fn decode_body(data: &[u8]) -> Option<Self> {
        if data.len() < 75 || (data.len() > 75 && data.len() < 107) {
            return None;
        }
        if [40, 73, 74].iter().any(|i| data[*i] > 1) {
            return None;
        }
        let mut prefix = data[..data.len().min(107)].to_vec();
        prefix.resize(107, 0);
        let mut curve = <Self as BorshDeserialize>::deserialize(&mut prefix.as_slice()).ok()?;
        curve.creator_fee_bps =
            data.get(107..115).map(|v| u64::from_le_bytes(v.try_into().unwrap())).unwrap_or(0);
        curve.can_edit_creator_fee = data.get(115).copied().unwrap_or(0) != 0;
        curve.is_holder_reward = data.get(116).copied().unwrap_or(0) != 0;
        curve.creator_fee =
            data.get(117..125).map(|v| u64::from_le_bytes(v.try_into().unwrap())).unwrap_or(0);
        curve.protocol_fees =
            data.get(125..133).map(|v| u64::from_le_bytes(v.try_into().unwrap())).unwrap_or(0);
        curve.depth = data.get(133).copied().unwrap_or(0);
        curve.initial_virtual_quote_reserves =
            data.get(134..142).map(|v| u64::from_le_bytes(v.try_into().unwrap())).unwrap_or(0);
        curve.post_complete_base_out =
            data.get(142..150).map(|v| u64::from_le_bytes(v.try_into().unwrap())).unwrap_or(0);
        curve.post_complete_quote_in =
            data.get(150..158).map(|v| u64::from_le_bytes(v.try_into().unwrap())).unwrap_or(0);
        // Offsets below exclude the eight-byte account discriminator.
        if data.len() > 158 && data.len() < 198 {
            return None;
        }
        curve.created_at_slot =
            data.get(158..166).map(|v| u64::from_le_bytes(v.try_into().unwrap())).unwrap_or(0);
        curve.tax_exempt_creator =
            data.get(166..198).map(|v| Pubkey::new_from_array(v.try_into().unwrap())).unwrap_or_default();
        Some(curve)
    }

    #[inline]
    pub fn normalize_quote_mint(quote_mint: Pubkey) -> Pubkey {
        if quote_mint == Pubkey::default() || quote_mint == crate::constants::SOL_TOKEN_ACCOUNT {
            crate::constants::WSOL_TOKEN_ACCOUNT
        } else {
            quote_mint
        }
    }

    #[inline]
    pub fn effective_quote_mint(&self) -> Pubkey {
        Self::normalize_quote_mint(self.quote_mint)
    }

    #[inline]
    pub fn initial_virtual_quote_reserves_for_quote_mint(quote_mint: &Pubkey) -> u64 {
        if *quote_mint == crate::constants::USDC_TOKEN_ACCOUNT {
            INITIAL_VIRTUAL_USDC_RESERVES
        } else {
            INITIAL_VIRTUAL_SOL_RESERVES
        }
    }

    #[inline]
    pub fn virtual_quote_reserves(&self) -> u64 {
        self.virtual_sol_reserves
    }

    #[inline]
    pub fn real_quote_reserves(&self) -> u64 {
        self.real_sol_reserves
    }

    #[inline]
    pub fn with_quote_mint(mut self, quote_mint: Pubkey) -> Self {
        let quote_mint = Self::normalize_quote_mint(quote_mint);
        let old_initial =
            Self::initial_virtual_quote_reserves_for_quote_mint(&self.effective_quote_mint());
        let new_initial = Self::initial_virtual_quote_reserves_for_quote_mint(&quote_mint);
        if self.virtual_sol_reserves == old_initial.saturating_add(self.real_sol_reserves) {
            self.virtual_sol_reserves = new_initial.saturating_add(self.real_sol_reserves);
        }
        self.quote_mint = quote_mint;
        self
    }

    /// When building from event/parser data (e.g. sol-parser-sdk), pass the token's cashback flag
    /// so that sell instructions include the correct remaining accounts. From RPC use `from_mint_by_rpc` instead.
    pub fn from_dev_trade(
        bonding_curve: Pubkey,
        mint: &Pubkey,
        dev_token_amount: u64,
        dev_sol_amount: u64,
        creator: Pubkey,
        is_mayhem_mode: bool,
        is_cashback_coin: bool,
    ) -> Self {
        Self::from_dev_trade_with_quote_mint(
            bonding_curve,
            mint,
            dev_token_amount,
            dev_sol_amount,
            creator,
            is_mayhem_mode,
            is_cashback_coin,
            crate::constants::WSOL_TOKEN_ACCOUNT,
        )
    }

    /// Same as [`Self::from_dev_trade`], but quote-aware for V2 pools such as USDC.
    pub fn from_dev_trade_with_quote_mint(
        bonding_curve: Pubkey,
        mint: &Pubkey,
        dev_token_amount: u64,
        dev_quote_amount: u64,
        creator: Pubkey,
        is_mayhem_mode: bool,
        is_cashback_coin: bool,
        quote_mint: Pubkey,
    ) -> Self {
        let account = if bonding_curve != Pubkey::default() {
            bonding_curve
        } else {
            get_bonding_curve_pda(&mint).unwrap()
        };
        let quote_mint = Self::normalize_quote_mint(quote_mint);
        Self {
            discriminator: 0,
            account: account,
            virtual_token_reserves: INITIAL_VIRTUAL_TOKEN_RESERVES - dev_token_amount,
            virtual_sol_reserves: Self::initial_virtual_quote_reserves_for_quote_mint(&quote_mint)
                + dev_quote_amount,
            real_token_reserves: INITIAL_REAL_TOKEN_RESERVES - dev_token_amount,
            real_sol_reserves: dev_quote_amount,
            token_total_supply: TOKEN_TOTAL_SUPPLY,
            complete: false,
            creator: creator,
            is_mayhem_mode: is_mayhem_mode,
            is_cashback_coin,
            quote_mint,
            ..Default::default()
        }
    }

    /// When building from event/parser data (e.g. sol-parser-sdk), pass the token's cashback flag
    /// so that sell instructions include the correct remaining accounts. From RPC use `from_mint_by_rpc` instead.
    pub fn from_trade(
        bonding_curve: Pubkey,
        mint: Pubkey,
        creator: Pubkey,
        virtual_token_reserves: u64,
        virtual_sol_reserves: u64,
        real_token_reserves: u64,
        real_sol_reserves: u64,
        is_mayhem_mode: bool,
        is_cashback_coin: bool,
    ) -> Self {
        Self::from_trade_with_quote_mint(
            bonding_curve,
            mint,
            creator,
            virtual_token_reserves,
            virtual_sol_reserves,
            real_token_reserves,
            real_sol_reserves,
            is_mayhem_mode,
            is_cashback_coin,
            crate::constants::WSOL_TOKEN_ACCOUNT,
        )
    }

    /// Same as [`Self::from_trade`], but carries the V2 quote mint alongside quote reserves.
    pub fn from_trade_with_quote_mint(
        bonding_curve: Pubkey,
        mint: Pubkey,
        creator: Pubkey,
        virtual_token_reserves: u64,
        virtual_quote_reserves: u64,
        real_token_reserves: u64,
        real_quote_reserves: u64,
        is_mayhem_mode: bool,
        is_cashback_coin: bool,
        quote_mint: Pubkey,
    ) -> Self {
        let account = if bonding_curve != Pubkey::default() {
            bonding_curve
        } else {
            get_bonding_curve_pda(&mint).unwrap()
        };
        let quote_mint = Self::normalize_quote_mint(quote_mint);
        Self {
            discriminator: 0,
            account: account,
            virtual_token_reserves: virtual_token_reserves,
            virtual_sol_reserves: virtual_quote_reserves,
            real_token_reserves: real_token_reserves,
            real_sol_reserves: real_quote_reserves,
            token_total_supply: TOKEN_TOTAL_SUPPLY,
            complete: false,
            creator: creator,
            is_mayhem_mode: is_mayhem_mode,
            is_cashback_coin,
            quote_mint,
            ..Default::default()
        }
    }

    pub fn get_creator_vault_pda(&self) -> Pubkey {
        get_creator_vault_pda(&self.creator).unwrap()
    }

    /// Calculates the amount of tokens received for a given SOL amount
    ///
    /// # Arguments
    /// * `amount` - Amount of SOL to spend
    ///
    /// # Returns
    /// * `Ok(u64)` - Amount of tokens that would be received
    /// * `Err(&str)` - Error message if curve is complete
    pub fn get_buy_price(&self, amount: u64) -> Result<u64, &'static str> {
        if self.complete {
            return Err("Curve is complete");
        }

        if amount == 0 {
            return Ok(0);
        }

        // Calculate the product of virtual reserves using u128 to avoid overflow
        let n: u128 = (self.virtual_sol_reserves as u128) * (self.virtual_token_reserves as u128);

        // Calculate the new virtual sol reserves after the purchase
        let i: u128 = (self.virtual_sol_reserves as u128) + (amount as u128);

        // Calculate the new virtual token reserves after the purchase
        let r: u128 = n / i + 1;

        // Calculate the amount of tokens to be purchased
        let s: u128 = (self.virtual_token_reserves as u128) - r;

        // Convert back to u64 and return the minimum of calculated tokens and real reserves
        let s_u64 = s as u64;
        Ok(if s_u64 < self.real_token_reserves { s_u64 } else { self.real_token_reserves })
    }

    /// Calculates the amount of SOL received for selling tokens
    ///
    /// # Arguments
    /// * `amount` - Amount of tokens to sell
    /// * `fee_basis_points` - Fee in basis points (1/100th of a percent)
    ///
    /// # Returns
    /// * `Ok(u64)` - Amount of SOL that would be received after fees
    /// * `Err(&str)` - Error message if curve is complete
    pub fn get_sell_price(&self, amount: u64, fee_basis_points: u64) -> Result<u64, &'static str> {
        if self.complete {
            return Err("Curve is complete");
        }

        if amount == 0 {
            return Ok(0);
        }

        // Calculate the proportional amount of virtual sol reserves to be received using u128
        let n: u128 = ((amount as u128) * (self.virtual_sol_reserves as u128))
            / ((self.virtual_token_reserves as u128) + (amount as u128));

        // Calculate the fee amount in the same units
        let a: u128 = (n * (fee_basis_points as u128)) / 10000;

        // Return the net amount after deducting the fee, converting back to u64
        Ok((n - a) as u64)
    }

    /// Calculates the current market cap in SOL
    pub fn get_market_cap_sol(&self) -> u64 {
        if self.virtual_token_reserves == 0 {
            return 0;
        }

        ((self.token_total_supply as u128) * (self.virtual_sol_reserves as u128)
            / (self.virtual_token_reserves as u128)) as u64
    }

    /// Calculates the final market cap in SOL after all tokens are sold
    ///
    /// # Arguments
    /// * `fee_basis_points` - Fee in basis points (1/100th of a percent)
    pub fn get_final_market_cap_sol(&self, fee_basis_points: u64) -> u64 {
        let total_sell_value: u128 =
            self.get_buy_out_price(self.real_token_reserves, fee_basis_points) as u128;
        let total_virtual_value: u128 = (self.virtual_sol_reserves as u128) + total_sell_value;
        let total_virtual_tokens: u128 =
            (self.virtual_token_reserves as u128) - (self.real_token_reserves as u128);

        if total_virtual_tokens == 0 {
            return 0;
        }

        ((self.token_total_supply as u128) * total_virtual_value / total_virtual_tokens) as u64
    }

    /// Calculates the price to buy out all remaining tokens
    ///
    /// # Arguments
    /// * `amount` - Amount of tokens to buy
    /// * `fee_basis_points` - Fee in basis points (1/100th of a percent)
    pub fn get_buy_out_price(&self, amount: u64, fee_basis_points: u64) -> u64 {
        // Get the effective amount of sol tokens
        let sol_tokens: u128 = if amount < self.real_sol_reserves {
            self.real_sol_reserves as u128
        } else {
            amount as u128
        };

        // Calculate total sell value
        let total_sell_value: u128 = (sol_tokens * (self.virtual_sol_reserves as u128))
            / ((self.virtual_token_reserves as u128) - sol_tokens)
            + 1;

        // Calculate fee
        let fee: u128 = (total_sell_value * (fee_basis_points as u128)) / 10000;

        // Return total including fee, converting back to u64
        (total_sell_value + fee) as u64
    }

    pub fn get_token_price(&self) -> f64 {
        let v_sol = self.virtual_sol_reserves as f64 / 100_000_000.0;
        let v_tokens = self.virtual_token_reserves as f64 / 100_000.0;
        let token_price = v_sol / v_tokens;
        token_price
    }
}

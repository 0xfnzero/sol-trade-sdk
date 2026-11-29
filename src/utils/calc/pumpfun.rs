use solana_sdk::pubkey::Pubkey;

use crate::{
    instruction::utils::pumpfun::global_constants::{CREATOR_FEE, FEE_BASIS_POINTS},
    utils::calc::common::compute_fee,
};

/// Calculates the amount of tokens that can be purchased with a given SOL amount
/// using the bonding curve formula.
///
/// # Arguments
/// * `virtual_token_reserves` - Virtual token reserves in the bonding curve
/// * `virtual_sol_reserves` - Virtual SOL reserves in the bonding curve
/// * `real_token_reserves` - Actual token reserves available for purchase
/// * `creator` - Creator's public key (affects fee calculation)
/// * `amount` - SOL amount to spend (in lamports)
///
/// # Returns
/// The amount of tokens that will be received (in token's smallest unit)
#[inline]
pub fn get_buy_token_amount_from_sol_amount(
    virtual_token_reserves: u128,
    virtual_sol_reserves: u128,
    real_token_reserves: u128,
    creator: Pubkey,
    amount: u64,
) -> u64 {
    get_buy_token_amount_from_sol_amount_with_block0_fee(virtual_token_reserves, virtual_sol_reserves, real_token_reserves, creator, amount, 0)
}

/// Quote including the applicable block0 protocol fee, in basis points.
#[inline]
pub fn get_buy_token_amount_from_sol_amount_with_block0_fee(
    virtual_token_reserves: u128,
    virtual_sol_reserves: u128,
    real_token_reserves: u128,
    creator: Pubkey,
    amount: u64,
    block0_fee_bps: u64,
) -> u64 {
    if amount == 0 {
        return 0;
    }

    if virtual_token_reserves == 0 {
        return 0;
    }

    let total_fee_basis_points =
        FEE_BASIS_POINTS as u128 + block0_fee_bps as u128
        + if creator != Pubkey::default() { CREATOR_FEE as u128 } else { 0 };

    // Convert to u128 to prevent overflow
    let amount_128 = amount as u128;
    let total_fee_basis_points_128 = total_fee_basis_points as u128;

    let input_amount = amount_128
        .checked_mul(10_000)
        .and_then(|v| v.checked_div(total_fee_basis_points_128 + 10_000))
        .unwrap_or(0);

    // Official IDL `buy_exact_sol_in`: constant-product uses (net_sol - 1).
    let curve_in = input_amount.saturating_sub(1);
    if curve_in == 0 {
        return 0;
    }

    let Some(denominator) = virtual_sol_reserves.checked_add(curve_in) else { return 0 };
    if denominator == 0 {
        return 0;
    }

    let tokens_received = curve_in
        .checked_mul(virtual_token_reserves)
        .and_then(|v| v.checked_div(denominator))
        .unwrap_or(0)
        .min(real_token_reserves);

    tokens_received.min(u64::MAX as u128) as u64
}

/// Calculates the amount of SOL that will be received when selling a given token amount
/// using the bonding curve formula with transaction fees deducted.
///
/// # Arguments
/// * `virtual_token_reserves` - Virtual token reserves in the bonding curve
/// * `virtual_sol_reserves` - Virtual SOL reserves in the bonding curve
/// * `creator` - Creator's public key (affects fee calculation)
/// * `amount` - Token amount to sell (in token's smallest unit)
///
/// # Returns
/// The amount of SOL that will be received after fees (in lamports)
#[inline]
pub fn get_sell_sol_amount_from_token_amount(
    virtual_token_reserves: u128,
    virtual_sol_reserves: u128,
    creator: Pubkey,
    amount: u64,
) -> u64 {
    get_sell_sol_amount_from_token_amount_with_block0_fee(virtual_token_reserves, virtual_sol_reserves, creator, amount, 0)
}

/// Quote including the applicable block0 protocol fee, in basis points.
#[inline]
pub fn get_sell_sol_amount_from_token_amount_with_block0_fee(
    virtual_token_reserves: u128,
    virtual_sol_reserves: u128,
    creator: Pubkey,
    amount: u64,
    block0_fee_bps: u64,
) -> u64 {
    if amount == 0 {
        return 0;
    }

    // migrated bonding curve
    if virtual_token_reserves == 0 {
        return 0;
    }

    let amount_128 = amount as u128;

    // Calculate SOL amount received from selling tokens using constant product formula
    let Some(numerator) = amount_128.checked_mul(virtual_sol_reserves) else {
        return u64::MAX;
    };
    let denominator = virtual_token_reserves.checked_add(amount_128).unwrap_or(1);

    let sol_cost = numerator.checked_div(denominator).unwrap_or(0);

    let total_fee_basis_points =
        FEE_BASIS_POINTS as u128 + block0_fee_bps as u128
        + if creator != Pubkey::default() { CREATOR_FEE as u128 } else { 0 };
    let total_fee_basis_points_128 = total_fee_basis_points as u128;

    // Calculate transaction fee
    let fee = compute_fee(sol_cost, total_fee_basis_points_128);

    sol_cost.saturating_sub(fee).min(u64::MAX as u128) as u64
}

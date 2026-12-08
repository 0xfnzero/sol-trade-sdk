# 📋 Trading Parameters Reference

This document provides a comprehensive reference for all trading parameters used in the Sol Trade SDK.

## 📋 Table of Contents

- [SimpleBuyParams / SimpleSellParams](#simplebuyparams--simplesellparams)
- [TradeBuyParams](#tradebuyparams)
- [TradeSellParams](#tradesellparams)
- [Parameter Categories](#parameter-categories)
- [Important Notes](#important-notes)

## SimpleBuyParams / SimpleSellParams

Use `SimpleBuyParams` and `SimpleSellParams` for new integrations. They keep the public API focused on trading intent and map to the lower-level `TradeBuyParams` / `TradeSellParams` internally.

### SimpleBuyParams

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `dex_type` | `DexType` | ✅ | Protocol to trade through, for example `DexType::PumpFun`. |
| `pay_with` | `TradeTokenType` | ✅ | Quote token used to pay for the buy. Use `SOL` when the wallet spends native SOL. For PumpFun V2 SOL/WSOL quote pools, still use `SOL` if you want native SOL settlement. |
| `mint` | `Pubkey` | ✅ | Mint of the token being bought. |
| `amount` | `BuyAmount` | ✅ | Buy sizing intent. Choose one enum variant instead of combining low-level amount flags. |
| `extension_params` | `DexParamEnum` | ✅ | Protocol state from parser/RPC cache, such as `DexParamEnum::PumpFun(PumpFunParams::from_trade(...))`. |
| `recent_blockhash` | `Hash` | ✅ for `new` | Cached recent blockhash for non-nonce transactions. The SDK does not fetch this on the hot path. |
| `gas_fee_strategy` | `GasFeeStrategy` | ✅ | Compute unit price/limit and relay tip configuration. |
| `slippage_basis_points` | `Option<u64>` | ❌ | Optional slippage override. `100` means 1%. |
| `account_policy` | `AccountPolicy` | ❌ | ATA creation/close behavior. Default is `Auto`. |
| `address_lookup_table_accounts` | `Vec<AddressLookupTableAccount>` | ❌ | Optional ALT list. Pass one element for a single ALT or multiple elements for multi-ALT to reduce transaction size. |
| `wait_tx_confirmed` | `bool` | ❌ | Whether to wait for chain confirmation before returning. Default is `false`. |
| `wait_for_all_submits` | `bool` | ❌ | Wait for every SWQoS lane response and return submitted signatures; useful for poll-any confirmation or external monitoring. Recent-blockhash route variants are not mutually exclusive; durable nonce variants are. |
| `durable_nonce` | `Option<DurableNonceInfo>` | ❌ | Durable nonce info. Use `.durable_nonce(nonce_info)` or `SimpleBuyParams::with_durable_nonce(...)`; do not combine with `recent_blockhash`. |
| `simulate` | `bool` | ❌ | Build and simulate instead of submitting. Default is `false`. |
| `grpc_recv_us` | `Option<i64>` | ❌ | Upstream receive timestamp in microseconds for latency tracing. |

### SimpleSellParams

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `dex_type` | `DexType` | ✅ | Protocol to trade through, for example `DexType::PumpFun`. |
| `receive_as` | `TradeTokenType` | ✅ | Quote token to receive from the sell. Use `SOL` when you want native SOL output. |
| `mint` | `Pubkey` | ✅ | Mint of the token being sold. |
| `amount` | `SellAmount` | ✅ | Sell sizing intent. |
| `extension_params` | `DexParamEnum` | ✅ | Protocol state from parser/RPC cache. |
| `recent_blockhash` | `Hash` | ✅ for `new` | Cached recent blockhash for non-nonce transactions. |
| `gas_fee_strategy` | `GasFeeStrategy` | ✅ | Compute unit price/limit and relay tip configuration. |
| `slippage_basis_points` | `Option<u64>` | ❌ | Optional slippage override. `100` means 1%. |
| `account_policy` | `AccountPolicy` | ❌ | ATA creation/close behavior. Default is `Auto`. |
| `address_lookup_table_accounts` | `Vec<AddressLookupTableAccount>` | ❌ | Optional ALT list. Pass one element for a single ALT or multiple elements for multi-ALT to reduce transaction size. |
| `wait_tx_confirmed` | `bool` | ❌ | Whether to wait for chain confirmation before returning. Default is `false`. |
| `wait_for_all_submits` | `bool` | ❌ | Wait for every SWQoS lane response and return submitted signatures; useful for poll-any confirmation or external monitoring. Recent-blockhash route variants are not mutually exclusive; durable nonce variants are. |
| `durable_nonce` | `Option<DurableNonceInfo>` | ❌ | Durable nonce info. Use `.durable_nonce(nonce_info)` or `SimpleSellParams::with_durable_nonce(...)`; do not combine with `recent_blockhash`. |
| `simulate` | `bool` | ❌ | Build and simulate instead of submitting. Default is `false`. |
| `with_tip` | `bool` | ❌ | Whether sells include relay tips. Default is `true`; set with `.with_tip(false)`. |
| `grpc_recv_us` | `Option<i64>` | ❌ | Upstream receive timestamp in microseconds for latency tracing. |

### Amount Selection

| Variant | Meaning | Low-level mapping |
|---------|---------|-------------------|
| `BuyAmount::ExactInput(amount)` | Spend exactly this quote amount; slippage protects minimum token output. | `input_token_amount = amount`, `use_exact_sol_amount = Some(true)` |
| `BuyAmount::WithMaxInput { quote_amount }` | Regular PumpFun/PumpSwap buy. The SDK estimates output and applies slippage to max quote cost. | `input_token_amount = quote_amount`, `use_exact_sol_amount = Some(false)` |
| `BuyAmount::ExactOutput { output_amount, max_input_amount }` | Buy an exact token amount while limiting max quote input. | `fixed_output_token_amount = Some(output_amount)`, `input_token_amount = max_input_amount` |
| `SellAmount::ExactInput(amount)` | Sell exactly this token amount; slippage protects minimum quote output. | `input_token_amount = amount` |
| `SellAmount::ExactOutput { output_amount, max_input_amount }` | Receive an exact quote amount while limiting token input, where supported. | `fixed_output_token_amount = Some(output_amount)`, `input_token_amount = max_input_amount` |

### AccountPolicy

| Variant | Behavior | Use when |
|---------|----------|----------|
| `Auto` | SDK creates practical ATAs when needed. Buy creates the target mint ATA; sell creates the output ATA for non-SOL outputs. For `StonkFunViaSol`: buys also create and keep WSOL / stock-quote ATAs; sells to SOL unwrap WSOL back to native SOL while keeping the stock-quote ATA. | Normal apps and manual trading tools. |
| `HotPathMinimal` | No ATA create/close instructions in the trade transaction. | Bots, sniping, arbitrage, and any path sensitive to transaction size. |
| `CreateMissing` | Include ATA creation where possible. | Convenience matters more than smallest transaction size. |
| `AssumePrepared` | Do not create or close token accounts; caller prepared everything. | Advanced deterministic flows. |

### StonkFun pay-with-SOL (stock-quote two-hop)

Many StonkFun pools are priced in a stock quote. When the wallet only holds SOL, use the first-class helpers instead of wiring both legs by hand:

```rust
use sol_trade_sdk::{
    BuyAmount, SellAmount, SimpleBuyParams, SimpleSellParams, StonkFunViaSolParams,
};

// Inner curve
let via = StonkFunViaSolParams::curve_with_cpmm(curve_params, wsol_stock_cpmm);
// Or graduated: StonkFunViaSolParams::graduated_with_cpmm(graduated_cpmm, wsol_stock_cpmm);

let buy = SimpleBuyParams::stonkfun_with_sol(
    meme_mint,
    BuyAmount::ExactInput(100_000_000), // 0.1 SOL
    via.clone(),
    recent_blockhash,
    gas_fee_strategy.clone(),
);

let sell = SimpleSellParams::stonkfun_to_sol(
    meme_mint,
    SellAmount::ExactInput(token_amount),
    via,
    recent_blockhash,
    gas_fee_strategy,
);

// Bot hot path: pre-create WSOL + common stock-quote ATAs, then:
// buy.account_policy(AccountPolicy::HotPathMinimal)
```

### Durable Nonce With Simple Params

`fetch_nonce_info` and `DurableNonceInfo` are re-exported from the crate root:

```rust
use sol_trade_sdk::{fetch_nonce_info, SimpleBuyParams};

let nonce_info = fetch_nonce_info(&client.infrastructure.rpc, nonce_account)
    .await
    .expect("nonce account must be initialized");

let buy_params = SimpleBuyParams::new(
    dex_type,
    pay_with,
    mint,
    amount,
    extension_params,
    recent_blockhash,
    gas_fee_strategy,
)
.durable_nonce(nonce_info);
```

Calling `.durable_nonce(...)` clears `recent_blockhash`; nonce transactions use the nonce value as the transaction blockhash.

## TradeBuyParams

`TradeBuyParams` is the advanced low-level buy API. New integrations should prefer `SimpleBuyParams` unless they need direct control over individual ATA flags.

### Basic Trading Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `dex_type` | `DexType` | ✅ | The trading protocol to use (PumpFun, PumpSwap, Bonk, RaydiumCpmm, RaydiumAmmV4, MeteoraDammV2) |
| `input_token_type` | `TradeTokenType` | ✅ | The type of input token to use (SOL, WSOL, USD1) |
| `mint` | `Pubkey` | ✅ | The public key of the token mint to purchase |
| `input_token_amount` | `u64` | ✅ | Amount of input token to spend (in smallest token units) |
| `slippage_basis_points` | `Option<u64>` | ❌ | Slippage tolerance in basis points (e.g., 100 = 1%, 500 = 5%) |
| `recent_blockhash` | `Option<Hash>` | ❌ | Recent blockhash for transaction validity |
| `extension_params` | `Box<dyn ProtocolParams>` | ✅ | Protocol-specific parameters (PumpFunParams, PumpSwapParams, etc.) |

### Advanced Configuration Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `wait_tx_confirmed` | `bool` | ✅ | Whether to wait for transaction confirmation |
| `create_input_token_ata` | `bool` | ✅ | Whether to create input token Associated Token Account |
| `close_input_token_ata` | `bool` | ✅ | Whether to close input token ATA after transaction |
| `create_mint_ata` | `bool` | ✅ | Whether to create token mint ATA |
| `durable_nonce` | `Option<DurableNonceInfo>` | ❌ | Durable nonce information containing nonce account and current nonce value |
| `fixed_output_token_amount` | `Option<u64>` | ❌ | Optional fixed output token amount. On exact-out capable DEXes, this uses the exact-out instruction and treats input_token_amount as the max input budget (required for Meteora DAMM V2) |
| `gas_fee_strategy` | `GasFeeStrategy` | ✅ | Gas fee strategy instance for controlling transaction fees and priorities |
| `simulate` | `bool` | ✅ | Whether to simulate the transaction instead of executing it. When true, the transaction will be simulated via RPC to validate and show detailed logs, compute units consumed, and potential errors without actually submitting to the blockchain |


## TradeSellParams

The `TradeSellParams` struct contains all parameters required for executing sell orders across different DEX protocols.

### Basic Trading Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `dex_type` | `DexType` | ✅ | The trading protocol to use (PumpFun, PumpSwap, Bonk, RaydiumCpmm, RaydiumAmmV4, MeteoraDammV2) |
| `output_token_type` | `TradeTokenType` | ✅ | The type of output token to receive (SOL, WSOL, USD1) |
| `mint` | `Pubkey` | ✅ | The public key of the token mint to sell |
| `input_token_amount` | `u64` | ✅ | Amount of tokens to sell (in smallest token units) |
| `slippage_basis_points` | `Option<u64>` | ❌ | Slippage tolerance in basis points (e.g., 100 = 1%, 500 = 5%) |
| `recent_blockhash` | `Option<Hash>` | ❌ | Recent blockhash for transaction validity |
| `with_tip` | `bool` | ✅ | Whether to include tip in the transaction |
| `extension_params` | `Box<dyn ProtocolParams>` | ✅ | Protocol-specific parameters (PumpFunParams, PumpSwapParams, etc.) |

### Advanced Configuration Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `wait_tx_confirmed` | `bool` | ✅ | Whether to wait for transaction confirmation |
| `create_output_token_ata` | `bool` | ✅ | Whether to create output token Associated Token Account |
| `close_output_token_ata` | `bool` | ✅ | Whether to close output token ATA after transaction |
| `durable_nonce` | `Option<DurableNonceInfo>` | ❌ | Durable nonce information containing nonce account and current nonce value |
| `gas_fee_strategy` | `GasFeeStrategy` | ✅ | Gas fee strategy instance for controlling transaction fees and priorities |
| `fixed_output_token_amount` | `Option<u64>` | ❌ | Optional fixed output token amount. On exact-out capable DEXes, this uses the exact-out instruction and treats input_token_amount as the max input budget (required for Meteora DAMM V2) |
| `simulate` | `bool` | ✅ | Whether to simulate the transaction instead of executing it. When true, the transaction will be simulated via RPC to validate and show detailed logs, compute units consumed, and potential errors without actually submitting to the blockchain |


## Parameter Categories

### 🎯 Core Trading Parameters

These parameters are essential for defining the basic trading operation:

- **dex_type**: Determines which protocol to use for trading
- **input_token_type** (buy) / **output_token_type** (sell): Specifies the base token type (SOL, WSOL, USD1)
- **mint**: Specifies the token to trade
- **input_token_amount**: Defines the trade size (for both buy and sell operations)
- **recent_blockhash**: Ensures transaction validity

### ⚙️ Transaction Control Parameters

These parameters control how the transaction is processed:

- **slippage_basis_points**: Controls acceptable price slippage
- **wait_tx_confirmed**: Controls whether to wait for confirmation

### 🔧 Account Management Parameters

These parameters control automatic account creation and management:

- **create_input_token_ata** (buy) / **create_output_token_ata** (sell): Automatically create token accounts for input/output tokens
- **close_input_token_ata** (buy) / **close_output_token_ata** (sell): Automatically close token accounts after trading
- **create_mint_ata**: Automatically create token accounts for the traded token

### 🚀 Optimization Parameters

These parameters enable advanced optimizations:

- **address_lookup_table_accounts**: Use one or more address lookup tables for reduced transaction size

### 🔄 Token Type Parameters

The **TradeTokenType** enum supports the following base tokens:
- **SOL**: Native Solana token (typically used with PumpFun)
- **WSOL**: Wrapped SOL token (typically used with PumpSwap, Bonk, Raydium protocols)  
- **USD1**: USD1 stablecoin (currently only supported on Bonk protocol)

### 🔄 Optional Parameters

When you need to use durable nonce, you need to fill in this parameter:
- **durable_nonce**: Durable nonce information containing nonce account and current nonce value

## Important Notes

### 🌱 Seed Optimization

Seed optimization is now configured globally in `TradeConfig` when creating the `SolanaTrade` instance:

```rust
// Enable seed optimization globally (default: true)
let trade_config = TradeConfig::new(rpc_url, swqos_configs, commitment)
    .with_wsol_ata_config(
        true,  // create_wsol_ata_on_startup: Check and create WSOL ATA on startup (default: true)
        true   // use_seed_optimize: Enable seed optimization for all ATA operations (default: true)
    );
```

When seed optimization is enabled:
- ⚠️ **Warning**: Tokens purchased with seed optimization must be sold through this SDK
- ⚠️ **Warning**: Official platform selling methods may fail
- 📝 **Note**: Use `get_associated_token_address_with_program_id_fast_use_seed` to get ATA addresses

### 💰 Token Account Management

The account management parameters provide granular control:

- **Independent Control**: Create and close operations can be controlled separately
- **Batch Operations**: Create once, trade multiple times, then close
- **Rent Optimization**: Automatic rent reclamation when closing accounts

### 🔍 Address Lookup Tables

Before using `address_lookup_table_accounts`:
- Lookup tables reduce transaction size and improve success rates
- Particularly beneficial for complex transactions with many account references

### 📊 Slippage Configuration

Recommended slippage settings:
- **Conservative**: 100-300 basis points (1-3%)
- **Moderate**: 300-500 basis points (3-5%)
- **Aggressive**: 500-1000 basis points (5-10%)

### 🎯 Protocol-Specific Parameters

Each DEX protocol requires specific `extension_params`:
- **PumpFun**: `PumpFunParams`
- **PumpSwap**: `PumpSwapParams`
- **Bonk**: `BonkParams`
- **Raydium CPMM**: `RaydiumCpmmParams`
- **Raydium AMM V4**: `RaydiumAmmV4Params`
- **Meteora DAMM V2**: `MeteoraDammV2Params`

Refer to the respective protocol documentation for detailed parameter specifications.

### 🔍 Transaction Simulation

When `simulate: true`:
- **No Blockchain Submission**: The transaction is not actually submitted to the blockchain
- **Validation**: Validates transaction construction and execution without consuming actual tokens
- **Detailed Output**: Shows comprehensive information including:
  - Transaction logs with detailed execution steps
  - Compute units consumed (useful for optimizing CU budget)
  - Potential errors and failure reasons
  - Inner instructions for debugging
- **Use Cases**:
  - Testing transaction logic before real execution
  - Debugging failed transactions
  - Estimating compute unit consumption
  - Validating transaction parameters
- 📝 **Note**: Simulation uses RPC's `simulateTransaction` method with processed commitment level


## Pump compact trades and Pump coin quotes (October 2026)

Aligned with [pump-public-docs](https://github.com/pump-fun/pump-public-docs/tree/8cda1fa30ea658b20909d8aedf002047119388d2).

- Compact trades: `instruction::pump_upgrade`. Pump v3 / PumpSwap v2 each use 17 accounts. Existing v2 / v1 APIs remain available for cashback coins.
- Account derivation: `derive_pump_v3_accounts`, `derive_pump_swap_v2_accounts`, `derive_pump_multi_hop_accounts`. Multi-hop validates continuity, one direction, canonical migration pools, Mayhem restrictions and cashback at the currency endpoint. Four or more hops require v0 + ALT.
- Pump coin creation: `instruction::pump_create_v2::build_pump_create_v2_instruction`; the coin-quote creation account helper supplies 5 roles while Q is on its curve, or 8 after migration. Supply decoded venue state, Q's depth, Global.max_curve_depth and listed quote mints. Complete Q without a migrated pool is rejected. QuoteControl decoding includes its new reserves-admin header; the initial-quote-reserves helper validates depth and graduation raise against Q's supply.
- Synthetic completing buy: `instruction::pump_v3_quote`. Supply the **actual curve base vault balance**, current resolved protocol/creator fee rates and SOL migration fee (zero for token quotes). Normal non-Mayhem v3 fees use the fixed 1e15 curve market-cap supply. Completed curves reject further trades. Mayhem uses the old capped/partial-fill behavior.
- Pool effective quote reserve is `quote_vault_amount + signed virtual_quote_reserves`; retained protocol/creator fees are not subtracted again. Fee selection distinguishes SOL, USDC and exotic/Pump coin quotes.

Account derivation accepts the native SOL zero key from decoded curve state and the SDK internal SOL selector, normalizing both to WSOL for quote accounts and route endpoints. Caller-owned parameters and hop state are preserved.

These are bare instruction builders: fetch current state and create required token accounts first. On a SOL **curve**, a single compact trade uses native SOL; on an AMM **pool**, it uses WSOL. Multi-hop requires the user's WSOL ATA even for a native SOL curve endpoint. Its buyback recipient is always the currency quote ATA; a single SOL curve trade instead takes the recipient wallet. Set a compute budget for the route and simulate the full multi-hop instruction to determine final output and slippage; do not quote each hop with all fees enabled, since protocol fees apply at the currency endpoint and creator/LP fees at the coin endpoint.

Synthetic execution emits TradeEvent, CompleteEvent and PostCompleteBuyEvent. Sum the curve and post-completion execution legs within the same invocation; neither instruction limits nor the curve TradeEvent alone represent the whole completing buy. Multi-hop emits the existing per-hop trade events, not a new aggregate log event.

### Mainnet validation on 2026-10-08

All six compact buy/sell variants executed successfully with `simulateTransaction` (`sigVerify=false`, no broadcasts). Their instruction bytes and account flags are retained as cross-language regression fixtures. Standard `create_v2` also simulated successfully.

The announced features were not all available in the tested mainnet deployment: `multi_hop_swap` returned `InstructionFallbackNotFound` (101); creating with an unlisted Pump coin quote returned `UnsupportedQuoteMint` (6063), both for curve and migrated-pool quotes; buys above the remaining curve supply returned `NotEnoughTokensToBuy` (6021). The live Global account was 1087 bytes and did not yet include `max_curve_depth`. These outcomes are recorded as unresolved deployment validation, not successful feature tests. The announced-interface builders and synthetic quote math remain opt-in; validate program availability with a fresh simulation before using them.

### Multi-hop deployment confirmed on 2026-10-25

The historical `multi_hop_swap` availability result above is superseded by the successful mainnet transaction
[`g1fC9wYK…BqxApvFZ`](https://solscan.io/tx/g1fC9wYKdndDZAyMCWkfFAqUNBCzj1brvNb3aAnRjxkrVhaSzsvELXFXz11U3DdmbM2AeFbwcaSgG86BqxApvFZ),
slot 460910106. It executes the official PumpSwap instruction followed by a Pump.fun
`multi_hop_curve_swap` CPI. The existing `derive_pump_multi_hop_accounts` and
`build_pump_amm_multi_hop_swap_instruction` APIs build this route from caller-supplied
state and accounts. Explicit quote routes now support `PumpRouteOptions` with
`Auto`, `Official` or `Sequential`; see [execution selection](PUMPFUN_STOCK_ROUTES.md#official-or-sequential-execution).
Auto requires a supported chain plus an explicit official final minimum and current
buyback recipient. This observation does not revalidate the other historical failures above.

中文：该笔真实交易已确认官方多跳在主网执行成功。SDK 已提供账户派生与指令构建接口，
显式 quote route 支持选择执行方式；调用者仍需准备最新状态、账户和官方最终滑点限制。
See the [official multi-hop example](../examples/SIMULATION.md#official-pump-multi-hop)
for current-account curve/pool buys and sells, including unsigned RPC simulation.

## Pump.fun block0 fee

The [official block0 upgrade](https://github.com/pump-fun/pump-public-docs/blob/main/docs/BLOCK0_TAX.md)
went live November 27, 2026. Mainnet Global was verified at **100 bps (1%) on December 6, 2026**
(finalized read at slot 478042831). The successful
[SetBlock0TaxBps transaction](https://solscan.io/tx/53fhiZiomaQzWsUpeQM7oqaD4tPF9Q5of3Ki9yW4kbfNsi4KRV4Re7b7YrRuSBteTKCYrAiSKKz5uqFvZhsXn6rH)
landed in slot **477516894**, December 4, 2026 at 21:00:13 UTC. This is a dated
observation, not a constant: use live Global state even if the announcement still says zero.

- Read the full Pump Global account `4wTV1YmiEkRvAtNtsSGPtUrqRYQMe5SKy2uB4Jjaxnjf`'s
  `block0_tax_bps` at bytes `1096..1104` (little-endian `u64`).
  Validate its address and owner before passing cached data to `PumpBlock0Fee::from_global_account_data`.
- `BondingCurveAccount::decode_body` takes data **without** the 8-byte discriminator and
  retains `created_at_slot` and `tax_exempt_creator`. Legacy curves default to zero/default
  and are exempt. Event-derived curves must be enriched with these fields from current
  account state or creation data; do not substitute the mutable creator or holder rewards PDA.
- Attach `PumpBlock0Fee { block0_tax_bps, current_slot }` with
  `PumpFunParams::with_block0_fee`. Refresh both the rate and intended execution slot
  through your subscriptions. A missing context preserves legacy zero-block0 behavior;
  it does **not** prove exemption. `from_trade`, `from_dev_trade`, their quote-mint
  variants and `immediate_sell` leave this context unset. Attaching the rate alone is
  insufficient if the event-derived curve still has `created_at_slot == 0`: enrich
  `params.bonding_curve` from a validated curve snapshot first. The exempt address is
  the immutable `tax_exempt_creator`, not the mutable `creator` and not necessarily
  the wallet whose trade you are following. Eligibility is checked against your payer.
- `from_mint_by_rpc` loads the rate together with the existing Global recipient read,
  retaining the response slot for cold bootstrap. This slot is a snapshot, not a guarantee
  of when your transaction will execute. Requote when state or slot changes.
- Automatic V1/V2 and native-SOL V3 quotes add the tax only when
  `created_at_slot != 0 && current_slot <= created_at_slot && payer != tax_exempt_creator`.
  Creator fees stay unchanged. Low-level quote helpers ending in `_with_block0_fee`
  accept the **applicable** tax; the original helper signatures still assume zero tax.
- Explicit minimum-output / exact-output budgets, V3 explicit parameters and route quotes
  remain caller supplied and must include tax. No extra accounts or instruction arguments
  are added. PumpSwap direct swaps are unaffected.
- Official `multi_hop_swap` crossing a taxed curve requires that curve to be the protocol-fee
  leg; otherwise the program rejects with `MultiHopBlock0TaxLegRequired` (6113).
  This SDK does not infer that leg from incomplete snapshots. Use a direct curve trade
  or requote/retry in the next slot. Do not blindly resubmit in the creation slot.
- On-chain `block0_fee` is already included in event `fee`; never add it a second time.
  Execution-event fee fields describe the observed transaction, not your next trade's
  applicable rate or exemption. Do not copy its `block0_fee` amount into `block0_tax_bps`.
- Older curves can grow from 166 to 206 bytes on their next trade; leave SOL for the
  additional rent (official estimate about 0.00028 SOL).

Rust struct literal users must add `block0_fee: None` to `PumpFunParams`, and provide the
two curve fields (or use `..Default::default()`). Defaults retain compatibility; they do
not provide a tax-aware quote. `from_mint_by_rpc` bootstraps the context; event and
immediate-sell constructors require caller enrichment. Maintain Global, curve and slot
state via subscriptions or cold RPC reads; no RPC is needed in the trading hot path.

For exact-input buys, missing the applicable tax overestimates output before slippage
is applied. A wider slippage setting can conceal the error; a tight limit can fail with
`BuySlippageBelowMinTokensOut` (6042). Do not fix this by increasing slippage: attach
fresh fee/curve context and requote. The failure threshold depends on the trade and
rounding; it is not guaranteed to be exactly 100 bps.

# sol-trade-sdk v12.0.0

Released December 2, 2026.

## Changes

Rotate the eight common Pump/PumpSwap protocol fee recipients while retaining Mayhem and buyback recipients. Support Pump bonding-curve block0 fee context, creation-slot and creator-exemption checks in quote limits. Remove Lunar Lander, Solami and NextBlock integrations and documentation. Update parser-adapter and workspace examples to sol-parser-sdk 0.12.0 and solana-streamer-sdk 7.0.0.

## Migration

Remove retired SWQoS provider variants from application configuration. Initialize new Pump curve/parameter fields or use constructors. Applications preparing cached quotes should supply current Global/slot fee context with with_block0_fee; None retains zero-block0 quote behavior. Parser-adapter consumers must use sol-parser-sdk 0.12.0. PumpSwap is not subject to the Pump bonding-curve block0 fee. This is a Rust-only major release; other language package versions and Go module paths are unchanged.

## Validation

Rust library and integration tests with parser-adapter passed (524 tests; 20 opt-in tests ignored), including block0 quotes, protocol instruction builders and local-bank regressions. Live provider subscriptions were not exercised and no transaction was broadcast.

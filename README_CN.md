<div align="center">
    <h1>🚀 Sol Trade SDK</h1>
    <h3><em>全面的 Rust SDK，用于无缝 Solana DEX 交易</em></h3>
</div>

<p align="center">
    <strong>一个面向低延迟 Solana DEX 交易机器人的高性能 Rust SDK。该 SDK 以速度和效率为核心设计，支持与 PumpFun、Pump AMM（PumpSwap）、Bonk、StonkFun、Meteora DAMM v2、Raydium AMM v4 以及 Raydium CPMM 进行无缝、高吞吐量的交互，适用于对延迟高度敏感的交易策略。</strong>
</p>

<p align="center">
    <a href="https://crates.io/crates/sol-trade-sdk">
        <img src="https://img.shields.io/crates/v/sol-trade-sdk.svg" alt="Crates.io">
    </a>
    <a href="https://docs.rs/sol-trade-sdk">
        <img src="https://docs.rs/sol-trade-sdk/badge.svg" alt="Documentation">
    </a>
    <a href="https://github.com/0xfnzero/sol-trade-sdk/blob/main/LICENSE">
        <img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License">
    </a>
    <a href="https://github.com/0xfnzero/sol-trade-sdk">
        <img src="https://img.shields.io/github/stars/0xfnzero/sol-trade-sdk?style=social" alt="GitHub stars">
    </a>
    <a href="https://github.com/0xfnzero/sol-trade-sdk/network">
        <img src="https://img.shields.io/github/forks/0xfnzero/sol-trade-sdk?style=social" alt="GitHub forks">
    </a>
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
    <img src="https://img.shields.io/badge/Solana-9945FF?style=for-the-badge&logo=solana&logoColor=white" alt="Solana">
    <img src="https://img.shields.io/badge/DEX-4B8BBE?style=for-the-badge&logo=bitcoin&logoColor=white" alt="DEX Trading">
</p>

<p align="center">
    <a href="https://github.com/0xfnzero/sol-trade-sdk/blob/main/README_CN.md">中文</a> |
    <a href="https://github.com/0xfnzero/sol-trade-sdk/blob/main/README.md">English</a> |
    <a href="https://fnzero.dev/">Website</a> |
    <a href="https://t.me/fnzero_group">Telegram</a> |
    <a href="https://discord.gg/vuazbGkqQE">Discord</a>
</p>

当前 Rust 版本：**12.0.1**。升级前请阅读 [迁移说明](RELEASE_NOTES.md)；历史变更见 [版本记录](CHANGELOG_CN.md)。

协议费收款地址轮换（2026 年 11 月 21 日公告）：当前源码已采用 Pump.fun 与 Pump AMM 共用的 8 个新普通协议费地址。构建交易时，事件、缓存或普通模式覆盖参数中的已知旧地址会在本地替换；Mayhem 和 buyback 地址不变。旧地址将于 11 月 25 日截止使用，不增加 RPC 请求。

Pump.fun block0 费用：**2026 年 12 月 6 日核验主网 Global 税率为 100 bps（1%）**，对应更新 slot 为 **477516894**。税率须实时读取，不要硬编码此快照。同创建 slot 交易时，从事件构建的 `PumpFunParams` 必须补充 `with_block0_fee` **以及**曲线的 `created_at_slot` / `tax_exempt_creator`，构造器不会自动填充这些信息。缺少上下文会高估输出，可能导致低滑点交易失败。见[配置及多跳限制](docs/TRADING_PARAMETERS.md#pumpfun-block0-fee)。

## 目录

- [相关 SDK](#related-sdks)
- [安装](#installation)
- [项目特性](#features)
- [路由与缓存报价](#routing)
- [使用示例](#usage)
- [协议说明](#protocols)
- [文档索引](#documentation)
- [项目结构](#project-structure)

<a id="related-sdks"></a>

## 相关 SDK

各仓库版本独立，依赖兼容要求以对应 SDK 的安装说明为准。

| 语言 | 仓库 | 用途 | 版本 |
|----------|------------|-------------|---------|
| Rust | [sol-parser-sdk](https://github.com/0xfnzero/sol-parser-sdk) | DEX 交易与账户事件解析 | `v0.13.0` |
| Node.js | [sol-parser-sdk-nodejs](https://github.com/0xfnzero/sol-parser-sdk-nodejs) | DEX 交易与账户事件解析 | `v0.11.0` |
| Python | [sol-parser-sdk-python](https://github.com/0xfnzero/sol-parser-sdk-python) | DEX 交易与账户事件解析 | `v0.11.0` |
| Go | [sol-parser-sdk-golang](https://github.com/0xfnzero/sol-parser-sdk-golang) | DEX 交易与账户事件解析 | `v0.11.0` |
| Rust | [sol-trade-sdk](https://github.com/0xfnzero/sol-trade-sdk) | 交易构建、签名与多通道提交 | `v12.0.1` |
| Node.js | [sol-trade-sdk-nodejs](https://github.com/0xfnzero/sol-trade-sdk-nodejs) | 交易构建、签名与多通道提交 | `v12.0.1` |
| Python | [sol-trade-sdk-python](https://github.com/0xfnzero/sol-trade-sdk-python) | 交易构建、签名与多通道提交 | `v12.0.1` |
| Go | [sol-trade-sdk-golang](https://github.com/0xfnzero/sol-trade-sdk-golang) | 交易构建、签名与多通道提交 | `v12.0.1` |
| Rust | [sol-shred-sdk](https://github.com/0xfnzero/sol-shred-sdk) | 原始 Shred 解码与 ShredStream 指令事件 | `v8.0.0` |
| Rust | [solana-streamer](https://github.com/0xfnzero/solana-streamer) | gRPC / ShredStream 订阅与事件流封装 | `v8.0.0` |
| Rust | [sol-trade-router-sdk](https://github.com/0xfnzero/sol-trade-router-sdk) | 链上多跳 Router 与客户端 SDK | `v0.5.0` |

<a id="installation"></a>

## 安装

在 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
sol-trade-sdk = "12.0.1"
```

需要将解析事件连接到缓存报价时，启用可选的 `parser-adapter`：

```toml
sol-trade-sdk = { version = "12.0.1", features = ["parser-adapter"] }
```

运行仓库中的示例：

```sh
git clone https://github.com/0xfnzero/sol-trade-sdk
cd sol-trade-sdk
cargo run --features parser-adapter --example stock_conversion_replay
```

该示例使用保存的交易离线回放，不需要私钥，也不广播交易。交易、在线订阅与模拟示例的配置要求见 [示例索引](examples/README_CN.md)。

<a id="features"></a>

## 项目特性

1. **PumpFun 交易**: SDK 侧统一为 `buy`、`sell`、`buy_exact_quote_in` 流程，native SOL 优先走 V1，USDC/非 SOL quote 或显式 WSOL 结算才走 V2
2. **PumpSwap 交易**: 支持 PumpSwap 池的交易操作
3. **LaunchLab 交易**: 提供一等通用 LaunchLab 路由，并保留 Bonk 兼容名称
4. **StonkFun 交易**: 基于 LaunchLab 提供独立 StonkFun 路由，并通过 CPMM 支持毕业后的外盘 swap，支持任意 quote mint 与 Token-2022；**钱包只需 SOL/WSOL** 时，用 `SimpleBuyParams::stonkfun_with_sol` / `SimpleSellParams::stonkfun_to_sol` 即可一键完成 `SOL ↔ quote ↔ meme` 两跳，无需预持股票代币
5. **Raydium CPMM 交易**: 支持 Raydium 恒定乘积池的交易操作
6. **Raydium AMM V4 交易**: 支持 Raydium AMM V4 (Automated Market Maker) 的交易操作
7. **Meteora DAMM V2 交易**: 支持 Meteora DAMM V2 (Dynamic AMM) 的交易操作
8. **多种 MEV 保护**: 支持 Jito、ZeroSlot、Temporal、Bloxroute、FlashBlock、BlockRazor、Astralane、Glaive、SpeedLanding 等服务
9. **并发交易**: 所有已配置的 SWQoS 通道和默认 RPC 通道都会发出提交；首个成功只影响返回，较慢通道会继续提交
10. **统一交易接口**: 使用统一的交易协议枚举进行交易操作
11. **中间件系统**: 支持自定义指令中间件，可在交易执行前对指令进行修改、添加或移除
12. **[买入前风险门](docs/PRE_BUY_RISK_GATE_CN.md)**: 在交易构建和提交前，通过本地缓存执行 mint authority、freeze authority、持仓聚类、白名单或黑名单判断
13. **共享基础设施**: 多钱包可共享同一套 RPC 与 SWQoS 客户端，降低资源占用
14. **热路径 RPC 边界**: 交易执行使用调用方传入的 blockhash 或 durable nonce，不在热路径查询 blockhash、账户或余额

<a id="routing"></a>

## 路由与缓存报价

PumpSwap 支持以任意池内 quote mint 直接买卖（含 TTWO / Token-2022），交易方向按实际输入输出币对匹配。仅持有 SOL/USDC 时，可通过 `DexParamEnum::PumpSwapQuoteRoute` 显式组合外部兑换和 PumpSwap；需要调用方提供新鲜池状态与报价。缺失或派生错误的 creator vault 会在构建前被拒绝。详见 [非 SOL 报价池与兑换路由](docs/PUMPSWAP_QUOTE_ROUTING.md)。

Pump.fun 内盘使用股票币报价时，可通过 `DexParamEnum::PumpFunQuoteRoute` 组合资金兑换与内盘买卖，见 [内盘股票报价币路由与示例](docs/PUMPFUN_STOCK_ROUTES.md)。

Pump.fun 内盘与已迁移 PumpSwap 外盘的官方 `multi_hop_swap` 买卖，
见 [pump_multi_hop 示例](examples/SIMULATION.md#official-pump-multi-hop)。

显式 quote route 支持 `PumpRouteExecution::{Auto, Official, Sequential}`。
Auto 在路径可用且提供官方最终到账下限、当前回购收款人时优先官方多跳；跨 DEX 保留逐跳原子交易。
详见[执行选择与报价边界](docs/PUMPFUN_STOCK_ROUTES.md#official-or-sequential-execution)。


Pump.fun 客户端买卖默认使用 V3，可通过 `TradeConfig::builder(...).pumpfun_version(PumpFunVersion::V2)` 切换 V2，或选择 `Legacy` 使用原生旧版。单笔显式版本优先于客户端默认值；这与 Solana 交易消息的 `transaction_version` 无关。V3 的报价要求与限制见上方文档。

订阅缓存可直接调用 `prepare_pumpswap_trade` 计算完整路径，再用 `into_buy_params` / `into_sell_params` 生成高层请求；缓存路径会校验账户时效、vault 归属和当前 epoch 的 mint 费用。兑换池由调用方选择，买卖需分别准备，当前缓存路径不支持非零转账费或缺少返现费率的 cashback 池。离线示例：`cargo run -p sol-trade-sdk --example pumpswap_cached_prepare --locked -- buy 10000`。

`PreparedPumpSwapTrade::build_transaction` 可检查报价年龄并在本地签名完整交易，复用生产构建器检查最终大小、版本与 ALT 配置，包含 nonce、CU、tip 和中间件处理，不广播交易。PumpSwap 组合路由即使启用 seed 优化也统一使用幂等标准 ATA，可重复使用已存在的中间币账户。

初始化时可通过 `TradeConfig::builder(...).pumpswap_routing(...)` 配置桥接池，随后使用 `PumpSwapAutoRoute(pool)` 自动选路。后台发布订阅快照，交易热路径只读缓存；缺失或过期直接报错，不回退 RPC。标准 ATA 幂等创建支持连续买卖。示例：`pumpswap_global_routing`（离线）与 `pumpswap_global_routing_simulate`（真实主网只读模拟）。

### 默认桥梁池与用户扩展

初始化时使用 `PumpSwapRoutingConfig::default()`，再通过
`extend_pools(custom_pools)?` 合并用户池子。按池地址去重，反向币对及 SOL/WSOL
视为等价；同地址币对冲突会报错。`PumpSwapRoutingConfig::new(pools)` 保留仅使用
自定义池的行为。默认包含 64 个池，覆盖 Backpack 与 xStocks 的 34 种官方
股票/ETF mint，并提供 WSOL/USDC 中转。入选要求流动侧储备至少 500 美元并通过
双向深度报价；历史首选标记按快照起始手续费排序，同费率优先更深的池，
其他合格池也全部保留供实时选路。
动态手续费会变化，实际交易仍按缓存净到账报价选择路径。默认配置、合并、交易准备均不调用 RPC。
深度会变化，后台仍需更新账户缓存并复核池子深度。
与 sol-parser-sdk 使用同一份 33 mint / 58 池目录及费用快照：解析订阅保留全部
合格池，交易也默认纳入全部 58 个股票池，另加 WSOL/USDC 中转池。池子手续费与代币转账税分别记录。
跨 DEX 示例：`cargo run --features parser-adapter --example stock_conversion_replay`。
回放 6 笔真实交易，逐跳提取已核验的兑换池；不按 Stonk/Pump 平台限制 DEX，
不复制历史成交金额下单，也不调用 RPC。
[筛选标准、链上样本与初始化说明](docs/PUMPSWAP_BRIDGE_DEFAULTS.md)。

已知候选兑换池时，可使用 `prepare_best_pumpswap_trade` 自动确定路径顺序和方向，并按当前输入金额选择最低保障到账量最高的路径。搜索有候选数、跳数和节点预算限制，返回选中路径及被拒绝路径的原因。完整 SOL↔TTWO↔目标币离线示例见上述文档。

### 行情接入与缓存报价示例

[四种接入方式与报价工具](docs/STREAMING_QUOTES.md)：parser/streamer 分别支持
gRPC 和 shred 交易信号；后台账户缓存独立维护。`PumpSwapRoutingFeed` 封装缓存
发布，`quote_pool_exact_in`/`quote_exact_in_with_impact` 提供统一报价入口。
完整启动快照与增量追平后调用 `confirm_bootstrap`，仅在确认完整批次后发布缓存。
连续订阅中未变更的账户不会因最后写入 slot 过旧而失效，同 slot 新写入也能发布。
通用实时示例先采集数据，接入数据源的上述保证后再启用缓存发布。
`bridge_slippage_basis_points` 和 `maximum_bridge_price_impact_basis_points`
均默认 100（1%），可在初始化时设置。它们按每个中转跳生效，并非整条路径总计 1%。

### 可重复运行的离线 PumpSwap 基准

在仓库中执行 `cargo run --release --locked --example pumpswap_hotpath_benchmark`。内置 JSON 配置默认预热 200 次、采样 1000 次、每次采样执行一笔交易；可在命令末尾传入 JSON 配置文件路径修改次数。买入和卖出分别报告路由搜索与准备、三跳指令构建、V1 交易构建与签名的 p50/p95/p99 微秒。历史账户快照、签名密钥及 blockhash 固定；仅在此基准内将 protocol/buyback 收款候选限制为快照中第一个非零地址，消除生产收款选择的随机性。计时前验证签名，并输出消息哈希与签名以便复现。

快照读取和运行时初始化不计入计时，计时循环不调用 RPC、不广播交易。这是本机 CPU 测量，不代表生产延迟，也不执行 SBF。请在空闲机器上重复运行，以相同配置和快照比较预热后的分布。执行 `cargo test --locked --lib mixed_venue_routes_match_independent_leg_builders_for_each_quote_policy`，可独立核验两个交易方向在所有 exact-quote 策略下与各 venue 直接构建器一致。

<a id="usage"></a>

## 使用示例

### 📋 交易流程

#### 1. 创建 TradingClient 实例

可参考 [示例：创建 TradingClient 实例](examples/trading_client/src/main.rs)。

**方式一：简单创建（单钱包）**
```rust
// 钱包
let payer = Keypair::from_base58_string("use_your_payer_keypair_here");
// RPC 地址
let rpc_url = "https://mainnet.helius-rpc.com/?api-key=xxxxxx".to_string();
let commitment = CommitmentConfig::processed();
// 可配置多个 SWQoS 服务
let swqos_configs: Vec<SwqosConfig> = vec![
    SwqosConfig::Default(rpc_url.clone()),
    SwqosConfig::Jito("your uuid".to_string(), SwqosRegion::Frankfurt, None, None),
    SwqosConfig::Temporal("your api_token".to_string(), SwqosRegion::Frankfurt, None, None),
    SwqosConfig::FlashBlock("your api_token".to_string(), SwqosRegion::Frankfurt, None, None),
    SwqosConfig::BlockRazor("your api_token".to_string(), SwqosRegion::Frankfurt, None),
    // Astralane：第4个参数为 AstralaneTransport — Binary（默认）、Plain（/iris）或 Quic
    SwqosConfig::Astralane("your_astralane_api_key".to_string(), SwqosRegion::Frankfurt, None, None, None), // Binary /irisb
    SwqosConfig::SpeedLanding("your api_token".to_string(), SwqosRegion::Frankfurt, None),
        SwqosRegion::Frankfurt,
        None,
        Some(SwqosTransport::Http),
    None, ),
    // Glaive：None 为 QUIC（默认，UDP/4000）；Some(Http) 为 binary HTTP
    SwqosConfig::Glaive(
        "your_glaive_uuid_v4_api_key".to_string(),
        SwqosRegion::Frankfurt,
        None,
        None,
    None, ),
];
// 创建 TradeConfig 实例
let trade_config = TradeConfig::builder(rpc_url, swqos_configs, commitment)
    // .transaction_version(TradeTransactionVersion::V1) // 默认：V0 兼容模式
    // .create_wsol_ata_on_startup(true)  // 默认: true  - 初始化时检查并创建 WSOL ATA
    // .use_seed_optimize(true)            // 默认: true  - ATA 操作启用 seed 优化
    // .log_enabled(true)                  // 默认: false - 显式开启同步 SDK 计时 / SWQOS 日志
    // .check_min_tip(false)               // 默认: false - 过滤低于最低小费的 SWQOS
    // .swqos_cores_from_end(false)        // 默认: false - 将 SWQOS 绑定到末尾 N 个 CPU 核心
    // .mev_protection(false)              // 默认: false - Astralane / BlockRazor / Glaive 的 MEV 保护
    .build();

// 创建 TradingClient
let client = TradingClient::new(Arc::new(payer), trade_config).await;
```

`TradeTransactionVersion::V0` 是默认值，并保持原有行为：没有地址查找表时使用 Legacy
消息，传入地址查找表时使用 V0。只有显式选择 `TradeTransactionVersion::V1` 才会构造
V1 消息。V1 将计算单元上限和总优先费写入交易配置，不再添加 ComputeBudget 指令，
不支持地址查找表，交易大小上限为 4096 字节。现有 `cu_price` 的单位仍是
micro-lamports/CU，SDK 会向上取整换算成总 lamports。请仅在目标集群和提交服务均支持
V1 时启用；部分提交服务可能采用更小的传输上限，Mainnet 的 V1 激活时间也可能晚于
Devnet/Testnet。

**方式二：共享基础设施（多钱包）**

多钱包场景下可先创建一份基础设施，再复用到多个钱包。参见 [示例：共享基础设施](examples/shared_infrastructure/src/main.rs)。

```rust
// 创建一次基础设施（开销较大）
let infra_config = InfrastructureConfig::new(rpc_url, swqos_configs, commitment);
let infrastructure = Arc::new(TradingInfrastructure::new(infra_config).await);

// 基于同一基础设施创建多个客户端（开销小）
let client1 = TradingClient::from_infrastructure(Arc::new(payer1), infrastructure.clone(), true)
    .with_transaction_version(TradeTransactionVersion::V1);
let client2 = TradingClient::from_infrastructure(Arc::new(payer2), infrastructure.clone(), true);
```

#### 2. 配置 Gas Fee 策略

有关 Gas Fee 策略的详细信息，请参阅 [Gas Fee 策略参考手册](docs/GAS_FEE_STRATEGY_CN.md)。

```rust
// 创建 GasFeeStrategy 实例
let gas_fee_strategy = GasFeeStrategy::new();
// 设置全局策略
gas_fee_strategy.set_global_fee_strategy(150000, 150000, 500000, 500000, 0.001, 0.001);
```

#### 3. 构建交易参数

有关所有交易参数的详细信息，请参阅 [交易参数参考手册](docs/TRADING_PARAMETERS_CN.md)。

```rust
use sol_trade_sdk::{
    AccountPolicy, BuyAmount, DexType, SimpleBuyParams, TradeTokenType,
    trading::core::params::DexParamEnum,
};

let buy_params = SimpleBuyParams::new(
    DexType::PumpFun,
    // 支付币种。PumpFun V2 的 SOL/WSOL quote 池，如果你想花原生 SOL，
    // 这里仍然传 SOL；SDK 内部会按 V2 账户布局处理。
    TradeTokenType::SOL,
    // 要买入的 meme/token mint。
    mint_pubkey,
    // 常规 PumpFun/PumpSwap buy。SDK 先估算能买到多少 token，
    // 再把滑点应用到最大 quote 成本上。
    BuyAmount::WithMaxInput { quote_amount: buy_sol_amount },
    // 协议状态参数，通常来自 parser/RPC 缓存，例如 PumpFunParams::from_trade(...)。
    DexParamEnum::PumpFun(pumpfun_params),
    // 传入外部缓存的 recent_blockhash；SDK 不在热路径里临时获取。
    recent_blockhash,
    gas_fee_strategy.clone(),
)
// 300 = 3%。
.slippage_basis_points(300)
// Bot/狙击推荐：假设 ATA 已提前准备好，交易内不创建/关闭 ATA，体积更小。
.account_policy(AccountPolicy::HotPathMinimal);
```

#### 3b. StonkFun：只用 SOL / WSOL 一步买到 meme

StonkFun 池可使用股票/ETF 代币或其他报价币，不能把所有报价币都视为股票代币。钱包只有原生 SOL（或 WSOL）时，不必先换 quote，再用 `SimpleBuyParams::stonkfun_with_sol` / `SimpleSellParams::stonkfun_to_sol` 在**同一笔交易**内完成 `SOL ↔ quote ↔ meme`：

```rust
use sol_trade_sdk::{
    BuyAmount, SellAmount, SimpleBuyParams, SimpleSellParams, StonkFunViaSolParams,
};

// 内盘曲线：curve_params + WSOL/股票 quote 的 CPMM（或 AMM v4）hop
let via = StonkFunViaSolParams::curve_with_cpmm(curve_params, wsol_stock_cpmm);
// 外盘毕业池：
// let via = StonkFunViaSolParams::graduated_with_cpmm(graduated_cpmm, wsol_stock_cpmm);

// 花 0.1 SOL，一步买到 meme（SDK 内部 wrap SOL→WSOL、换 quote、再买 meme）
let buy = SimpleBuyParams::stonkfun_with_sol(
    meme_mint,
    BuyAmount::ExactInput(100_000_000),
    via.clone(),
    recent_blockhash,
    gas_fee_strategy.clone(),
)
.slippage_basis_points(300);

client.buy_simple(buy).await?;

// 卖出 meme，一步收回原生 SOL（结束时 unwrap WSOL）
let sell = SimpleSellParams::stonkfun_to_sol(
    meme_mint,
    SellAmount::ExactInput(token_amount),
    via,
    recent_blockhash,
    gas_fee_strategy,
)
.slippage_basis_points(300);

client.sell_simple(sell).await?;
```

可跑模拟示例（不上链）：

```bash
RPC_URL=... cargo run -p stonkfun_via_sol_simulate
RPC_URL=... cargo run -p stonkfun_via_sol_simulate -- --curve
```

更细的 ATA 策略（`Auto` / `HotPathMinimal`）见 [交易参数参考手册](docs/TRADING_PARAMETERS_CN.md#stonkfun-用-sol-买卖股票-quote-两跳)。

#### 4. 执行交易

```rust
client.buy_simple(buy_params).await?;
```

### ⚡ 交易参数

新接入建议优先使用 `SimpleBuyParams` / `SimpleSellParams`。它们描述交易意图，SDK 内部处理底层 ATA 参数。多数用户只需要选择：

- `pay_with` / `receive_as`：买入时用什么 quote 支付，卖出时收什么 quote。钱包实际花/收原生 SOL 就传 `SOL`。PumpFun V2 的 SOL 配对池虽然 `quote_mint` 是 WSOL，但你想用原生 SOL 结算时这里仍传 `SOL`。
- `amount`：交易数量语义。用一个枚举表达意图，不再同时理解 `input_token_amount`、`fixed_output_token_amount`、`use_exact_sol_amount`。
- `account_policy`：账户创建策略。Bot 通常用 `HotPathMinimal`；普通应用可以保留默认 `Auto`。

| 参数 | 含义 | 推荐场景 |
|---|---|---|
| `BuyAmount::ExactInput(amount)` | 精确花费指定 quote 数量；滑点保护最小买到数量。 | 普通买入 |
| `BuyAmount::WithMaxInput { quote_amount }` | PumpFun/PumpSwap 常规 buy，滑点作用在最大 quote 成本上。 | 狙击、套利 |
| `BuyAmount::ExactOutput { output_amount, max_input_amount }` | 精确买到指定 token 数量，并限制最大 quote 成本。 | 精确输出 |
| `SellAmount::ExactInput(amount)` | 精确卖出指定 token 数量。 | 普通卖出 |
| `SellAmount::ExactOutput { output_amount, max_input_amount }` | 精确收到指定 quote 数量，并限制最多卖出多少 token；取决于 DEX 是否支持。 | 精确输出卖出 |
| `AccountPolicy::Auto` | SDK 按交易路径创建必要 ATA。 | 普通用户 |
| `AccountPolicy::HotPathMinimal` | 交易内避免创建/关闭 ATA。 | Bot、狙击、低延迟 |
| `AccountPolicy::CreateMissing` | 尽量在交易内创建缺失 ATA。 | 优先方便，不追求最小交易体积 |
| `AccountPolicy::AssumePrepared` | 调用方保证所有 ATA 已准备好。 | 高级确定性流程 |

可选 builder 方法：

| 方法 | 含义 |
|---|---|
| `.slippage_basis_points(300)` | 设置滑点。`300` 表示 3%。 |
| `.address_lookup_table_account(alt)` | 传入 ALT 以减少交易体积。PumpFun V2 交易较大时很有用。 |
| `.wait_tx_confirmed(true)` | 等链上确认后再返回。追求最快提交时通常关闭。 |
| `.wait_for_all_submits(true)` | 等待所有 SWQoS 通道返回，并拿到已提交签名。recent blockhash 多路交易不互斥；durable nonce 多路交易互斥。 |
| `.simulate(true)` | 只构建并模拟交易，不真正发送。 |
| `.grpc_recv_us(ts)` | 传入上游收到事件的微秒时间戳，用于延迟追踪。 |
| `.durable_nonce(nonce_info)` | 使用 durable nonce，并清空 `recent_blockhash`。如果你从 `SimpleBuyParams::new(...)` / `SimpleSellParams::new(...)` 开始构造，推荐用这个。 |
| `SimpleBuyParams::with_durable_nonce(...)` / `SimpleSellParams::with_durable_nonce(...)` | 直接用 durable nonce 构造参数，不使用 `recent_blockhash`。 |
| `SimpleSellParams::with_tip(false)` | 关闭卖出交易 relay tip。买入的 tip 使用 gas fee strategy 控制。 |

`TradeBuyParams` 和 `TradeSellParams` 仍保留为高级低层接口。详细说明见 [交易参数参考手册](docs/TRADING_PARAMETERS_CN.md)。

#### 关于shredstream

当你使用 shred 订阅事件时，由于 shred 的特性，你无法获取到交易事件的完整信息。
请你在使用时，确保你的交易逻辑依赖的参数，在shred中都能获取到。

客户端预热、blockhash/nonce、交易模式、事件状态新鲜度和 6040 重报价规则见 [低延迟 Bot 集成清单](docs/LOW_LATENCY_BOTS_CN.md)。

完整示例及运行方式见 [示例索引](examples/README_CN.md)。

### ⚙️ SWQoS 服务配置说明

在配置 SWQoS 服务时，需要注意不同服务的参数要求：

- **Jito**: 第一个参数为 UUID（如无 UUID 请传入空字符串 `""`）
- 其他的MEV服务，第一个参数为 API Token

#### 自定义 URL 支持

每个 SWQoS 服务现在都支持可选的自定义 URL 参数：

```rust
// 使用自定义 URL（第三个参数）
let jito_config = SwqosConfig::Jito(
    "your_uuid".to_string(),
    SwqosRegion::Frankfurt, // 这个参数仍然需要，但会被忽略
    Some("https://custom-jito-endpoint.com".to_string()) // 自定义 URL
, None);

// 使用默认区域端点（第三个参数为 None）
let temporal_config = SwqosConfig::Temporal(
    "your_api_token".to_string(),
    SwqosRegion::NewYork, // 将使用该区域的默认端点
    None // 没有自定义 URL，使用 SwqosRegion
, None);
```

**URL 优先级逻辑**：
- 如果提供了自定义 URL（`Some(url)`），将使用自定义 URL 而不是区域端点
- 如果没有提供自定义 URL（`None`），系统将使用指定 `SwqosRegion` 的默认端点
- 这提供了最大的灵活性，同时保持向后兼容性
- Glaive 自定义 QUIC 地址格式为 `host:4000`；自定义 HTTP 地址必须是完整的 `http://` 或 `https://` 基础 URL，SDK 会自动追加 `/binary` 和鉴权参数。

当使用多个 MEV 服务时，需要使用 `Durable Nonce`。先获取最新 nonce，再挂到新的 buy/sell 参数上：

```rust
use sol_trade_sdk::{fetch_nonce_info, AccountPolicy, BuyAmount, SimpleBuyParams};

let nonce_info = fetch_nonce_info(&client.infrastructure.rpc, nonce_account)
    .await
    .expect("nonce account must be initialized");

let buy_params = SimpleBuyParams::new(
    DexType::PumpFun,
    TradeTokenType::SOL,
    mint_pubkey,
    BuyAmount::WithMaxInput { quote_amount: buy_sol_amount },
    DexParamEnum::PumpFun(pumpfun_params),
    recent_blockhash, // 会被 `.durable_nonce(...)` 清空
    gas_fee_strategy.clone(),
)
.durable_nonce(nonce_info)
.account_policy(AccountPolicy::HotPathMinimal);

client.buy_simple(buy_params).await?;
```

#### Astralane（Binary / Plain / QUIC）

Astralane 支持 **Binary** HTTP（`/irisb`）、**Plain** HTTP（`/iris`）与 **QUIC**（`host:7000`，全局 `mev_protection` 为 true 时用 `:9000`）。第四个参数：`Some(AstralaneTransport::Plain)`、`Some(AstralaneTransport::Quic)`，或 `None` 表示 **Binary**（默认）。全局 `mev_protection` 会在 HTTP 上附加 `mev-protect=true`，或为 QUIC 选择 9000 端口。

```rust
use sol_trade_sdk::{SwqosConfig, SwqosRegion, AstralaneTransport};

let swqos_configs: Vec<SwqosConfig> = vec![
    SwqosConfig::Default(rpc_url.clone()),
    SwqosConfig::Astralane(
        "your_astralane_api_key".to_string(),
        SwqosRegion::Frankfurt,
        None,
        Some(AstralaneTransport::Quic),
    None, ),
];
// 然后照常使用 swqos_configs 创建 TradeConfig / TradingClient
```

- **Binary**（默认）：`None` 或 `Some(AstralaneTransport::Binary)` — `/irisb`，bincode 正文。
- **Plain**：`Some(AstralaneTransport::Plain)` — `/iris`。
- **QUIC**：`Some(AstralaneTransport::Quic)` — 按区域的 `host:7000` / `:9000`（MEV）；同一 API key。

#### FlashLand (QUIC / HTTPS)

从 [FlashLand Send 控制台](https://dash.flashland.dev/docs/api-reference/send/overview) 获取发送密钥和专属小费地址，将下面的 route 加入 SWQoS 列表。默认使用带回执的 [QUIC](https://dash.flashland.dev/docs/api-reference/send/quic) 长连接，端口为 UDP 11000。切换 HTTPS 时传入 `config.https()`。美国区域使用纽约，其余区域使用法兰克福。

```rust
use sol_trade_sdk::swqos::{FlashLandConfig, SwqosConfig, SwqosRegion};

let config = FlashLandConfig::new(
    std::env::var("SEND_API_KEY")?,
    std::env::var("FLASHLAND_TIP_ACCOUNT")?.parse()?,
    SwqosRegion::Frankfurt,
);
let route = SwqosConfig::FlashLand(config);
```

通道小费至少设置为 0.0002 SOL。SDK 会添加转账指令，避免重复添加或将收款地址放入 ALT。本实现只支持交易内小费支付，签名后的交易最多 1,232 字节。收到回执仅表示服务商已接收，成交仍需链上确认。

运行 `cargo run --example flashland` 可验证 QUIC 握手，不会发单。追加 `-- --https` 仅在本地检查 HTTPS 配置。

#### Glaive（Binary HTTP / QUIC）

Glaive 支持 binary HTTP 和持久 QUIC。Glaive 官方将 QUIC 定义为最低延迟路径，因此 SDK 默认使用 QUIC。API key 必须是 UUID v4；每笔交易至少需要 `0.0001 SOL` tip，SDK 会从 Glaive 官方公布的 6 个 tip 账户中选择一个。

```rust
use sol_trade_sdk::{
    swqos::{SwqosConfig, SwqosRegion},
    SwqosTransport,
};

let glaive_quic = SwqosConfig::Glaive(
    "your_glaive_uuid_v4_api_key".to_string(),
    SwqosRegion::Frankfurt,
    None, // fra.glaive.trade:4000
    None, // 默认 QUIC
);

let glaive_http = SwqosConfig::Glaive(
    "your_glaive_uuid_v4_api_key".to_string(),
    SwqosRegion::Frankfurt,
    None, // http://fra.glaive.trade/binary?api-key=...
    Some(SwqosTransport::Http),
None, );
```

- **QUIC（默认）**：`None` 或 `Some(SwqosTransport::Quic)`。使用 UDP `4000`、ALPN `solana-tpu`、SNI `glaive-intake`；维持一条已鉴权连接，每笔交易使用一个单向流。
- **Binary HTTP**：`Some(SwqosTransport::Http)`。把原始交易字节提交到 `/binary?api-key=...`，并通过 `/health` 保持连接池热连接。
- `Some(SwqosTransport::Grpc)` 会直接返回错误，因为 Glaive 没有提供 gRPC 提交协议。
- **MEV 保护**：`.mev_protection(true)` 会设置 QUIC 鉴权帧的 flag bit 0，或为 binary HTTP 追加 `mev-protect=true`。
- **Tip 配置**：Glaive 通道的 gas-fee strategy tip 至少应为 `0.0001 SOL`。`.check_min_tip(true)` 会在本地过滤低于该值的配置，但不会自动提高用户设置的 tip。
- **区域**：Glaive 原生 PoP 包括 Amsterdam、Frankfurt、London 和 New York；其他 `SwqosRegion` 会映射到最近的已公布端点。
- **仅主网**：Glaive 当前没有 testnet 端点。
- 内置 HTTP 地址遵循 Glaive 官方文档中的 `http://` 端点。优先使用默认 QUIC；如果 Glaive 为你分配了 HTTPS 地址，也可以通过自定义 URL 使用。

凭证、限流和协议详情请参考 [Glaive 官方文档](https://glaive.trade/docs)。

---

### 可选的通道最低小费

每个 SWQOS 通道可选配置最低小费，单位为 SOL，支持 `0.0001` 等小数（内部按最接近的整数 lamports 比较）。每条买入/卖出费用策略的小费低于配置门槛时，在构建该通道的小费指令、签名和发送交易之前直接跳过；等于门槛时正常发送。不配置则不启用此新增过滤，保留原有行为；配置为 0 不会过滤非负小费。该设置独立于现有的 `check_min_tip` / `checkMinTip`，已有的全局检查行为不变。其他符合条件的通道（包括默认 RPC）仍正常参与。

```rust
let provider = SwqosConfig::Jito(
    "your_uuid".to_string(), SwqosRegion::Frankfurt, None, Some(0.0001),
); // Minimum tip: 0.0001 SOL; use None to omit the limit.
```

### SpeedLanding 区域端点

[官方区域列表](https://speedlanding.trade/docs.html)：纽约 `ny.speedlanding.trade:17778`、法兰克福 `fra.speedlanding.trade:17778`、阿姆斯特丹 `ams.speedlanding.trade:17778`、东京 `tyo.speedlanding.trade:17778`、伦敦 `lon.speedlanding.trade:17778`、新加坡 `sgp.speedlanding.trade:17778`。选择对应的 `SwqosRegion`，自定义端点优先。Dublin 回退到伦敦，SLC/LosAngeles 回退到纽约，Default 使用法兰克福。

### 🔧 中间件系统说明

SDK 提供了强大的中间件系统，允许您在交易执行前对指令进行修改、添加或移除。中间件按照添加顺序依次执行：

```rust
let middleware_manager = MiddlewareManager::new()
    .add_middleware(Box::new(FirstMiddleware))   // 第一个执行
    .add_middleware(Box::new(SecondMiddleware))  // 第二个执行
    .add_middleware(Box::new(ThirdMiddleware));  // 最后执行
```

### 🔍 地址查找表

地址查找表 (ALT) 允许您通过将经常使用的地址存储在紧凑的表格格式中来优化交易大小并降低费用。详细信息请参阅 [地址查找表指南](docs/ADDRESS_LOOKUP_TABLE_CN.md)。

### 🔍 Durable Nonce

使用 Durable Nonce 来实现交易重放保护和优化交易处理。详细信息请参阅 [Nonce 使用指南](docs/NONCE_CACHE_CN.md)。

<a id="protocols"></a>

## 协议说明

### 💰 Cashback 支持（PumpFun / PumpSwap）

PumpFun 与 PumpSwap 支持**返现（Cashback）**：部分手续费可返还给用户。SDK **必须知道**该代币是否开启返现，才能为 buy/sell 指令传入正确的账户（例如返现代币需要把 `UserVolumeAccumulator` 作为 remaining account）。

- **参数来自 RPC 时**：使用 `PumpFunParams::from_mint_by_rpc` 或 `PumpSwapParams::from_pool_address_by_rpc` / `from_mint_by_rpc` 时，SDK 会从链上读取 `is_cashback_coin`，无需额外传入。
- **参数来自事件/解析器时**：若根据交易事件（如 [sol-parser-sdk](https://github.com/0xfnzero/sol-parser-sdk)）构建参数，**必须**把返现标志传给 SDK：
  - **PumpFun**：`PumpFunParams::from_trade(..., mint, quote_mint, creator, ..., is_cashback_coin, mayhem_mode)` 与 `PumpFunParams::from_dev_trade(..., is_cashback_coin)` 都需要传入 `is_cashback_coin`。从解析出的事件传入（如 sol-parser-sdk 的 `PumpFunTradeEvent.is_cashback_coin`）。
  - **PumpSwap**：`PumpSwapParams` 有字段 `is_cashback_coin`。手动构造参数（如从池/交易事件）时，从解析到的池或事件数据中设置该字段。
- **pumpfun_copy_trading**、**pumpfun_sniper_trading** 示例使用 sol-parser-sdk 订阅 gRPC 事件，并在构造参数时传入 `e.is_cashback_coin`。
- **领取返现**：使用 `client.claim_cashback_pumpfun()` 和 `client.claim_cashback_pumpswap(...)` 领取累计的返现。

#### PumpFun：常见错误与排错思路

实盘集成时若遇 **Anchor 2006、`NotAuthorized`(6000)、Token program 不匹配、6020/6042** 等，请参阅专门文档：**[Pump.fun 常见链上错误与处理思路（中文）](docs/PUMP_ERRORS_AND_TROUBLESHOOTING_CN.md)**。

#### PumpFun：Creator Rewards Sharing（creator_vault）

部分 PumpFun 代币启用了 **Creator Rewards Sharing**，链上 `creator_vault` 可能与默认推导结果不同。若在**卖出**时复用**买入**时缓存的 params，可能触发程序错误 **2006（seeds constraint violated）**。建议：

- **来自 gRPC/事件（无需 RPC）**：`creator` 与 `creator_vault` 均可从解析后的事件中直接拿到：
  - **sol-parser-sdk**：推送前会调用 `fill_trade_accounts`，从 buy/sell 指令账户补全 `creator_vault`（buy 索引 9，sell 索引 8）；`creator` 来自 TradeEvent 日志。用 `PumpFunParams::from_trade(..., e.creator, e.creator_vault, ...)` 或 `from_dev_trade(..., e.creator, e.creator_vault, ...)` 即可。
  - **solana-streamer**：指令解析时从 accounts[9]（buy）/ accounts[8]（sell）写入 `creator_vault`；`creator` 来自合并后的 CPI TradeEvent 日志。同样用事件的 `e.creator`、`e.creator_vault` 调用 `from_trade` / `from_dev_trade`。
- **RPC 后覆盖**：若通过 `PumpFunParams::from_mint_by_rpc` 得到 params，之后又从 gRPC 拿到更新的 `creator_vault`，在卖出前对 params 调用 `.with_creator_vault(latest_creator_vault)`。

SDK 不会在每次卖出时通过 RPC 拉取 creator_vault（以避免延迟）；请从 gRPC/事件中传入最新 vault。

#### PumpSwap：从事件拿 coin_creator_vault（无需 RPC）

**PumpSwap**（Pump AMM）的 buy/sell 指令需要 `coin_creator_vault_ata` 与 `coin_creator_vault_authority`，完整旧版指令事件可提供这些账户，无需热路径 RPC：

- **sol-parser-sdk**：指令解析从账户 17、18 写入；若事件来自日志，账户填充器也会从指令补全。用 `PumpSwapParams::from_trade(..., e.coin_creator_vault_ata, e.coin_creator_vault_authority, ...)` 即可。
- **solana-streamer**：指令解析从 `accounts.get(17)`、`accounts.get(18)` 写入。同样用事件的 `coin_creator_vault_ata`、`coin_creator_vault_authority` 调用 `from_trade`。

V2／多跳指令不适用上述固定索引；仅有成交日志的事件可能仍含默认地址。请先用经过校验的池缓存或 RPC 快照补全，再调用 `from_trade`。构建器会校验 creator authority 与 quote mint／Token Program 对应的 ATA，不能将缺失字段直接用于跟单。

### Pump.fun Bonding Curve 统一买卖入口与 v2 指令

Pump.fun 已升级 Bonding Curve 合约，推出**统一化 v2 指令**，通过固定账户布局同时支持 SOL 和 USDC 配对币。旧版 `buy`/`sell`/`buy_exact_sol_in` 仍可用于 SOL 配对币，且保持为默认选项。

SDK 侧调用入口保持统一：正常使用 `buy` / `sell` 流程即可，SDK 会根据 `quote_mint` 和买/卖的结算 mint 自动选择正确的链上 discriminator 和账户布局。能用 V1 的 native SOL 池会优先用 V1。

**v2 指令关键变化：**
- 新增 `quote_mint` 参数 — native SOL 配对可能表现为默认值、Solscan SOL sentinel（`So11111111111111111111111111111111111111111`）或 WSOL sentinel（`So11111111111111111111111111111111111111112`）；USDC/其他真实 quote mint 才选择 V2
- 27 个固定账户（buy）/ 26 个固定账户（sell）— **无可选账户**
- `buyback_fee_recipient`、`sharing_config` 和 6 个 `associated_quote_*` ATA 变为强制账户
- SOL 配对币的报价和成本与旧版一致，无额外开销

**使用方式：**

把事件里的 `quote_mint` 传给 `PumpFunParams::from_trade`。`quote_mint` 不是 PDA，它就是 quote SPL mint 或 native SOL sentinel；`Pubkey::default()`、Solscan SOL（`So11111111111111111111111111111111111111111`）和 `WSOL_TOKEN_ACCOUNT` 都表示 native SOL 配对，正常用 SOL 结算时默认走旧版 V1；USDC 表示 USDC V2：

```rust
// native SOL 池：可能是 Pubkey::default()、Solscan SOL sentinel 或 WSOL sentinel
// USDC / 非 SOL 池：就是实际 quote SPL mint
let quote_mint = e.quote_mint;

let params = PumpFunParams::from_trade(
    e.bonding_curve,
    e.associated_bonding_curve,
    e.mint,
    quote_mint,
    e.creator,
    e.creator_vault,
    e.virtual_token_reserves,
    e.virtual_quote_reserves,
    e.real_token_reserves,
    e.real_quote_reserves,
    close_token_account_when_sell,
    e.fee_recipient,
    e.token_program,
    e.is_cashback_coin,
    Some(e.mayhem_mode),
);

// 之后正常交易
client.buy(buy_params).await?;
client.sell(sell_params).await?;
```

USDC 配对币必须用 USDC 买入、卖出也结算为 USDC；SOL/WSOL 只适用于 SOL 配对的 PumpFun 曲线。SOL 配对的普通热路径请传 `SOL`，SDK 会用 V1；只有你明确传 `WSOL` 作为买入输入或卖出输出、希望通过已有 WSOL ATA 结算时，才会选择 V2。
SDK 会在提交前拒绝 USDC quote 池的 SOL 输入，避免链上 6063 失败。
消费 parser 事件时，需要把 `quoteMint`、`virtualQuoteReserves`、`realQuoteReserves` 传进 `PumpFunParams::from_trade(...)`；USDC 池初始虚拟 quote reserve 是 `4_292_000_000`。
legacy SOL 事件里如果 `quote_mint` 是默认值或 Solscan SOL，并且 quote reserve 字段缺失/为 0，应回退使用 `virtual_sol_reserves` / `real_sol_reserves`。

| quote_mint | 实际使用的指令 | 说明 |
|-----------|---------|------|
| 未设置（默认）/ `SOL_TOKEN_ACCOUNT` (`So111...11111`) / `WSOL_TOKEN_ACCOUNT` (`So111...11112`) | 优先旧版 `buy`/`sell`/`buy_exact_sol_in` | native SOL 配对；普通 SOL 结算走 V1，显式 WSOL 结算才走 V2 |
| `USDC_TOKEN_ACCOUNT` | `buy_v2`/`sell_v2`/`buy_exact_quote_in_v2` | USDC 配对（必须使用 v2） |

#### PumpSwap：虚拟 quote 储备

PumpSwap 报价必须使用 `effective_quote_reserves = pool_quote_token_account.amount + virtual_quote_reserves`。Pool 账户以及 BuyEvent/SellEvent 中的 `virtual_quote_reserves` 类型均为 `i128`。

- `PumpSwapParams::from_pool_address_by_rpc` 等 RPC 构造器会自动读取并应用 Pool 字段。
- 事件热路径必须把事件中的原始 `pool_quote_token_reserves` 和 `virtual_quote_reserves` 分别传给 `PumpSwapParams::from_trade(...)` 或 `from_trade_with_fee_basis_points(...)`，不要在调用前自行相加。
- SDK 在买入、卖出、报价和动态费率分层中统一使用有效储备；无效的有符号结果会返回错误，不会发生整数回绕。

当前手续费必须使用完整执行事件提供的费率，或用缓存中的 Pool、FeeConfig、GlobalConfig、mint supply 和有效储备调用 `compute_fee_basis_points_for_pool(...)`，再通过 `with_fee_basis_points(...)` 设置。该纯函数覆盖 SOL/USDC/其他 quote mint、自定义 creator fee 和 mayhem supply；`from_trade(...)` 保留旧默认费率，不会自动发现当前费率。

缓存调用方也可以直接使用同步的 `PumpSwapParams::from_cached_pool_snapshot(pool_address, pool, snapshot, fee_config, global_config)`，一次构建完整参数并计算当前费率。`snapshot` 使用 `PoolRpcSnapshot` 数据结构，但此构造器不调用 RPC；账户身份和快照一致性需要在写入缓存时验证。Pool 未包含 cashback bps，启用时仍需额外提供该费率。

该缓存入口会拒绝零 base 储备和空的已选动态费率表，并从传入的 GlobalConfig 选择、固定本次 protocol/mayhem 与 buyback 收款地址。配置参数为 `None` 仍保留旧兼容回退；准确使用当前费率和收款地址需要提供当前配置。可用 `with_cashback_fee_basis_points(bps)?` 补充或替换 cashback 费率，重复调用不会重复累加，溢出返回错误；cashback 账户开关仍由 Pool/事件决定。

当前 ShredStream 交易建议使用 `from_cached_pool_snapshot_strict(...)`：FeeConfig 和 GlobalConfig 必须显式传入；零 quote/effective 储备、不支持的 token program、空 protocol/mayhem 或 buyback 收款地址列表都会返回错误，不会偷偷回退到旧默认值。该入口同样不调用 RPC；账户身份、slot 一致性和缓存更新仍由调用方保证。

原始 ShredStream 只有外层指令，没有执行日志、内部 CPI、vault 余额或 Pool 虚拟储备。外层解析事件中的储备/费率默认 `0` 表示数据不可得，不能直接拿来报价。应提前通过账户订阅维护一致的 Pool/vault/配置缓存；报价和指令构建只读取缓存，不需要新增 RPC。`buy_exact_quote_in` 的 `min_base_amount_out` 是指令下限，也不是实际成交量。

### Pump depth 2 创建更新

使用 `instruction::pump_compact_accounts::derive_pump_coin_quote_create_accounts_with_chain(new_mint, quote, &chain, depth, max_depth, &listed_quote_mints)` 构建 `create_v2` 剩余账户。传入 Q 的曲线/迁移池状态，以及从近到远的祖先链；链长度等于 Q 的深度，depth 1 的 Q 可创建 depth 2 新币。原 helper 保留用于 depth 0 的 Q。

固定 16 个账户和指令参数不变。depth 2 根据 Q 与祖先是否迁移使用 6、9 或 12 个剩余账户：4 个前缀账户，加各层曲线，以及已迁移层的池和两个 vault。剩余账户仅新曲线的 quote ATA 可写。账户构建没有 RPC；状态、Global 深度限制和白名单由调用方提供。必要时使用 v0 + ALT。缺链、循环、不连续、非法底层报价币、Q mayhem、待迁移曲线和超深度会被拒绝。

已与官方 Pump SDK 4.1.0 的 12 组签名指令对比，并使用部署程序字节码在 LiteSVM 完成 12 组成功创建及 6 组错误/回滚测试。测试报价状态、白名单及深度上限为本地配置，没有广播交易或测量生产延迟。交易接口与报价逻辑不变；已有标量初始储备 helper 不负责完整嵌套链的定价。

## 🛡️ MEV 保护服务

可以通过官网申请密钥：[社区官网](https://fnzero.dev/swqos)

- **Jito**: 高性能区块空间
- **Temporal**: 时间敏感交易
- **FlashBlock**: 高速交易执行，支持 API 密钥认证
- **BlockRazor**: 高速交易执行，支持 API 密钥认证
- **Astralane**: 区块链网络加速（Binary/Plain HTTP 与 QUIC）
- **Glaive**: 持久 QUIC 与 binary HTTP 交易投递（最低 tip：0.0001 SOL）
- **SpeedLanding**: 高速交易执行，支持 API 密钥认证

<a id="documentation"></a>

## 文档索引

- [交易参数](docs/TRADING_PARAMETERS_CN.md)
- [费用策略](docs/GAS_FEE_STRATEGY_CN.md)
- [Durable Nonce 使用指南](docs/NONCE_CACHE_CN.md)
- [地址查找表](docs/ADDRESS_LOOKUP_TABLE_CN.md)
- [低延迟集成](docs/LOW_LATENCY_BOTS_CN.md)
- [买入前风险门](docs/PRE_BUY_RISK_GATE_CN.md)
- [Pump 返现](docs/PUMP_CASHBACK_README.md)
- [Pump 错误排查](docs/PUMP_ERRORS_AND_TROUBLESHOOTING_CN.md)
- [StonkFun 路由](docs/STONKFUN_ROUTES.md)
- [gRPC 缓存与交易模拟](docs/STONKFUN_GRPC_EXAMPLES.md)
- [CPMM 创建者手续费](docs/cpmm-creator-fee-share.md)
- [完整文档索引](docs/README.md)
- [缓存架构](docs/ARCHITECTURE.md)
- [PumpSwap 路由](docs/PUMPSWAP_QUOTE_ROUTING.md)
- [默认桥接池与筛选标准](docs/PUMPSWAP_BRIDGE_DEFAULTS.md)
- [订阅与缓存报价](docs/STREAMING_QUOTES.md)
- [模拟与回放](examples/SIMULATION.md)


<a id="project-structure"></a>

## 项目结构

```
src/
├── common/           # 通用功能和工具
├── constants/        # 常量定义
├── instruction/      # 指令构建
│   └── utils/        # 指令工具函数
├── swqos/            # MEV 服务客户端
├── trading/          # 统一交易引擎
│   ├── common/       # 通用交易工具
│   ├── core/         # 核心交易引擎
│   ├── middleware/   # 中间件系统
│   └── factory.rs    # 交易工厂
├── utils/            # 工具函数
│   ├── calc/         # 数量计算工具
│   └── price/        # 价格计算工具
└── lib.rs            # 主库文件
```

## ⏱️ 耗时指标（v3.5.0+）

启用 `log_enabled` 和 SDK 日志后，执行器输出 `[SDK] Buy/Sell timing(...)`。`submit` 仅计发送到 SWQoS/RPC 的耗时，`confirm` 单独统计；传入 `grpc_recv_us` 时，`start_to_submit` 从 gRPC 接收事件开始计时。它与进程内耗时的起点不同，不能直接比较。详细定义见 [低延迟集成指南](docs/LOW_LATENCY_BOTS_CN.md)。

## ⚠️ 重要注意事项

1. 在主网使用前请充分测试
2. 正确设置私钥和 API 令牌
3. 注意滑点设置避免交易失败
4. 监控余额和交易费用
5. 遵循相关法律法规

## 📄 许可证

MIT 许可证

## 💬 联系方式

- 官方网站: https://fnzero.dev/
- 项目仓库: https://github.com/0xfnzero/sol-trade-sdk
- Telegram 群组: https://t.me/fnzero_group
- Discord: https://discord.gg/vuazbGkqQE


股票池同步：33 种官方股票/ETF、58 个股票池；配置扩展、USDC 起点、缓存选路与使用边界见 [11 SDK 同步说明](docs/STOCK_BRIDGE_SYNC.md)。

//! Validate Send configuration without submitting a transaction.
use sol_trade_sdk::swqos::{FlashLandConfig, SwqosConfig, SwqosRegion};
use solana_commitment_config::CommitmentConfig;
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = FlashLandConfig::new(
        env::var("SEND_API_KEY")?,
        env::var("FLASHLAND_TIP_ACCOUNT")?.parse()?,
        SwqosRegion::Frankfurt,
    );
    let https = env::args().any(|a| a == "--https");
    let route = SwqosConfig::FlashLand(if https { config.https() } else { config });
    let client = SwqosConfig::get_swqos_client(
        env::var("RPC_URL").unwrap_or_else(|_| "https://api.mainnet-beta.solana.com".into()),
        CommitmentConfig::confirmed(),
        route,
        false,
    )
    .await?;
    println!(
        "{} | tip {} | minimum {} SOL",
        if https { "HTTPS configured locally" } else { "QUIC handshake completed" },
        client.get_tip_account()?,
        client.min_tip_sol()
    );
    Ok(())
}

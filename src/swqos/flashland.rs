use super::{
    common::poll_transaction_confirmation, serialization::serialize_transaction_bincode_sync,
    SwqosClientTrait, SwqosRegion, SwqosTransport, SwqosType, TradeType,
};
use crate::common::SolanaRpcClient;
use anyhow::{ensure, Context, Result};
use arc_swap::ArcSwap;
use base64::{engine::general_purpose::STANDARD, Engine};
use quinn::{crypto::rustls::QuicClientConfig, Connection, Endpoint};
use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signature},
    transaction::VersionedTransaction,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{sync::Mutex, time::timeout};

const MIN_TIP: u64 = 200_000;
pub(super) const MIN_TIP_SOL: f64 = MIN_TIP as f64 / 1e9;
const TIMEOUT: Duration = Duration::from_secs(5);

/// Send dashboard credentials. The tip account is specific to the customer.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct FlashLandConfig {
    key: String,
    tip: Pubkey,
    region: SwqosRegion,
    transport: SwqosTransport,
}

impl std::fmt::Debug for FlashLandConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FlashLandConfig")
            .field("region", &self.region)
            .field("transport", &self.transport)
            .field("tip", &self.tip)
            .finish_non_exhaustive()
    }
}

impl FlashLandConfig {
    pub fn new(key: String, tip: Pubkey, region: SwqosRegion) -> Self {
        Self { key, tip, region, transport: SwqosTransport::Quic }
    }
    pub fn https(mut self) -> Self {
        self.transport = SwqosTransport::Http;
        self
    }
}

pub(super) fn endpoint(region: SwqosRegion, transport: SwqosTransport) -> &'static str {
    let ny = matches!(region, SwqosRegion::NewYork | SwqosRegion::SLC | SwqosRegion::LosAngeles);
    match (ny, transport) {
        (true, SwqosTransport::Quic) => "quic.nyc.flashland.dev:11000",
        (false, SwqosTransport::Quic) => "quic.flashland.dev:11000",
        (true, SwqosTransport::Http) => "https://send.nyc.flashland.dev/v1/transactions",
        (false, SwqosTransport::Http) => "https://send.flashland.dev/v1/transactions",
        (_, SwqosTransport::Grpc) => "",
    }
}

struct Quic {
    endpoint: Endpoint,
    host_port: String,
    connection: ArcSwap<Connection>,
    reconnect: Mutex<()>,
}

impl Quic {
    async fn connect(endpoint: &Endpoint, host_port: &str) -> Result<Connection> {
        let host = host_port.split_once(':').context("FlashLand endpoint")?.0;
        let addr = tokio::net::lookup_host(host_port)
            .await?
            .find(|addr| addr.is_ipv4())
            .context("FlashLand IPv4 address unavailable")?;
        Ok(endpoint.connect(addr, host)?.await?)
    }

    async fn new(host_port: &str, key: &str, roots: rustls::RootCertStore) -> Result<Self> {
        let identity =
            Keypair::try_from_base58_string(key.strip_prefix("usq_live_").unwrap_or(key))
                .map_err(|_| anyhow::anyhow!("Invalid FlashLand QUIC Send API key"))?;
        let (cert, private) = solana_tls_utils::new_dummy_x509_certificate(&identity);
        let mut tls = rustls::ClientConfig::builder_with_provider(Arc::new(
            solana_tls_utils::crypto_provider(),
        ))
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_client_auth_cert(vec![cert], private)?;
        tls.alpn_protocols = vec![b"ultrasend/1".to_vec()];
        let mut client = quinn::ClientConfig::new(Arc::new(QuicClientConfig::try_from(tls)?));
        let mut transport = quinn::TransportConfig::default();
        transport
            .keep_alive_interval(Some(Duration::from_secs(25)))
            .max_idle_timeout(Some(Duration::from_secs(300).try_into()?));
        client.transport_config(Arc::new(transport));
        let mut endpoint = Endpoint::client("0.0.0.0:0".parse()?)?;
        endpoint.set_default_client_config(client);
        let connection = ArcSwap::from_pointee(Self::connect(&endpoint, host_port).await?);
        Ok(Self { endpoint, host_port: host_port.into(), connection, reconnect: Mutex::new(()) })
    }

    async fn send(&self, raw: &[u8]) -> Result<Vec<u8>> {
        if self.connection.load().close_reason().is_some() {
            let _lock = self.reconnect.lock().await;
            if self.connection.load().close_reason().is_some() {
                self.connection
                    .store(Arc::new(Self::connect(&self.endpoint, &self.host_port).await?));
            }
        }
        let conn = self.connection.load_full();
        let (mut send, mut recv) = conn.open_bi().await?;
        send.write_all(raw).await?;
        send.finish()?;
        Ok(recv.read_to_end(4096).await?)
    }
}

enum Sender {
    Quic(Quic),
    Https(reqwest::Client, String),
}
pub(super) struct FlashLandClient {
    rpc: SolanaRpcClient,
    sender: Sender,
    tip: Pubkey,
}

impl FlashLandClient {
    pub(super) async fn new(rpc: String, config: FlashLandConfig) -> Result<Self> {
        let key = config.key.trim();
        ensure!(
            !key.is_empty() && config.tip != Pubkey::default(),
            "FlashLand requires a Send API key and tip address"
        );
        let url = endpoint(config.region, config.transport);
        let sender = match config.transport {
            SwqosTransport::Quic => {
                let roots = rustls::RootCertStore::from_iter(
                    webpki_roots::TLS_SERVER_ROOTS.iter().cloned(),
                );
                Sender::Quic(
                    timeout(TIMEOUT, Quic::new(url, key, roots))
                        .await
                        .context("FlashLand connection timed out")??,
                )
            }
            SwqosTransport::Http => {
                use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
                let mut auth = HeaderValue::from_str(&format!("Bearer {key}"))?;
                auth.set_sensitive(true);
                let mut headers = HeaderMap::new();
                headers.insert(AUTHORIZATION, auth);
                Sender::Https(
                    reqwest::Client::builder()
                        .default_headers(headers)
                        .redirect(reqwest::redirect::Policy::none())
                        .timeout(TIMEOUT)
                        .build()?,
                    url.into(),
                )
            }
            SwqosTransport::Grpc => anyhow::bail!("FlashLand Send requires QUIC or HTTPS"),
        };
        Ok(Self { rpc: SolanaRpcClient::new(rpc), sender, tip: config.tip })
    }
}

fn validate_tip(tx: &VersionedTransaction, tip: &Pubkey) -> Result<()> {
    let msg = &tx.message;
    let keys = msg.static_account_keys();
    let target = keys
        .iter()
        .position(|k| k == tip)
        .context("FlashLand requires a static tip account outside lookup tables")?;
    let signers = msg.header().num_required_signatures as usize;
    ensure!(
        signers > 0
            && tx.signatures.len() == signers
            && !tx.signatures.contains(&Signature::default()),
        "FlashLand requires a signed transaction"
    );
    let mut found = false;
    for ix in msg.instructions() {
        if keys.get(ix.program_id_index as usize) != Some(&Pubkey::default())
            || ix.accounts.get(1).map(|&i| i as usize) != Some(target)
            || !ix.data.starts_with(&2u32.to_le_bytes())
        {
            continue;
        }
        ensure!(
            !found
                && ix.data.len() == 12
                && (ix.accounts[0] as usize) < signers
                && ix.accounts[0] != ix.accounts[1],
            "FlashLand requires one signed System transfer to the tip account"
        );
        ensure!(
            u64::from_le_bytes(ix.data[4..].try_into()?) >= MIN_TIP,
            "FlashLand tip below 200000 lamports"
        );
        found = true;
    }
    ensure!(found, "FlashLand tip transfer missing");
    Ok(())
}

fn check_reply(body: &[u8], signature: Signature) -> Result<()> {
    let value: serde_json::Value = serde_json::from_slice(body)?;
    if let Some(code) = value.pointer("/error/code").and_then(|v| v.as_str()) {
        anyhow::bail!("FlashLand rejected transaction: {code}");
    }
    let receipt = value.get("receipt").unwrap_or(&value);
    ensure!(
        receipt["accepted"] == true || receipt["duplicate"] == true,
        "FlashLand did not acknowledge transaction"
    );
    ensure!(
        receipt["signature"].as_str().and_then(|s| s.parse::<Signature>().ok()) == Some(signature),
        "FlashLand receipt signature mismatch"
    );
    Ok(())
}

#[async_trait::async_trait]
impl SwqosClientTrait for FlashLandClient {
    async fn send_transaction(
        &self,
        trade: TradeType,
        tx: &VersionedTransaction,
        wait: bool,
    ) -> Result<()> {
        let start = Instant::now();
        validate_tip(tx, &self.tip)?;
        let (raw, sig) = serialize_transaction_bincode_sync(tx)?;
        ensure!(raw.len() <= 1232, "FlashLand transaction exceeds 1232 bytes");
        match &self.sender {
            Sender::Quic(q) => {
                let reply = timeout(TIMEOUT, q.send(&raw))
                    .await
                    .context("FlashLand QUIC send timed out")??;
                check_reply(&reply, sig)?;
            }
            Sender::Https(client, url) => {
                let response = client
                    .post(url)
                    .json(&serde_json::json!({"transaction":STANDARD.encode(&*raw)}))
                    .send()
                    .await?;
                let status = response.status();
                let body = response.bytes().await?;
                check_reply(&body, sig)
                    .map_err(|e| anyhow::anyhow!("FlashLand HTTP {status}: {e}"))?;
                ensure!(status.is_success(), "FlashLand HTTP {status}");
            }
        }
        drop(raw);
        crate::common::sdk_log::log_swqos_submitted("FlashLand", trade, start.elapsed());
        poll_transaction_confirmation(&self.rpc, sig, wait).await?;
        Ok(())
    }
    async fn send_transactions(
        &self,
        trade: TradeType,
        txs: &Vec<VersionedTransaction>,
        wait: bool,
    ) -> Result<()> {
        for tx in txs {
            self.send_transaction(trade, tx, wait).await?
        }
        Ok(())
    }
    fn get_tip_account(&self) -> Result<String> {
        Ok(self.tip.to_string())
    }
    fn get_swqos_type(&self) -> SwqosType {
        SwqosType::FlashLand
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solana_sdk::{hash::Hash, signer::Signer, transaction::Transaction};
    use solana_system_interface::instruction::transfer;

    fn signed(tip: Pubkey, amount: u64, count: usize) -> VersionedTransaction {
        let payer = Keypair::new();
        Transaction::new_signed_with_payer(
            &vec![transfer(&payer.pubkey(), &tip, amount); count],
            Some(&payer.pubkey()),
            &[&payer],
            Hash::new_unique(),
        )
        .into()
    }

    #[test]
    fn rejects_invalid_tips_and_bad_receipts() {
        let tip = Pubkey::new_unique();
        assert!(validate_tip(&signed(tip, MIN_TIP - 1, 1), &tip).is_err());
        assert!(validate_tip(&signed(tip, MIN_TIP, 2), &tip).is_err());
        assert!(validate_tip(&signed(tip, MIN_TIP, 1), &Pubkey::new_unique()).is_err());
        let sig = Signature::new_unique();
        assert!(check_reply(br#"{"error":{"code":"INVALID_TRANSACTION"}}"#, sig).is_err());
        let reply = format!(r#"{{"duplicate":true,"signature":"{sig}"}}"#);
        check_reply(reply.as_bytes(), sig).unwrap();
        assert!(check_reply(reply.as_bytes(), Signature::new_unique()).is_err());
    }

    #[tokio::test]
    async fn quic_reuses_connection_and_reads_receipts() {
        use quinn::crypto::rustls::QuicServerConfig;
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let mut roots = rustls::RootCertStore::empty();
        roots.add(cert.cert.der().clone()).unwrap();
        let mut tls = rustls::ServerConfig::builder_with_provider(Arc::new(
            solana_tls_utils::crypto_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![cert.cert.der().clone()],
            rustls::pki_types::PrivatePkcs8KeyDer::from(cert.key_pair.serialize_der()).into(),
        )
        .unwrap();
        tls.alpn_protocols = vec![b"ultrasend/1".to_vec()];
        let cfg =
            quinn::ServerConfig::with_crypto(Arc::new(QuicServerConfig::try_from(tls).unwrap()));
        let endpoint = Endpoint::server(cfg, "127.0.0.1:0".parse().unwrap()).unwrap();
        let host = format!("localhost:{}", endpoint.local_addr().unwrap().port());
        let server = tokio::spawn(async move {
            let conn = endpoint.accept().await.unwrap().await.unwrap();
            for _ in 0..2 {
                let (mut send, mut recv) = conn.accept_bi().await.unwrap();
                let bytes = recv.read_to_end(1232).await.unwrap();
                let tx: VersionedTransaction = wincode::deserialize(&bytes).unwrap();
                let reply = serde_json::json!({"receipt":{"accepted":true,"signature":tx.signatures[0].to_string()}});
                send.write_all(reply.to_string().as_bytes()).await.unwrap();
                send.finish().unwrap();
                send.stopped().await.unwrap();
            }
        });
        let key = format!("usq_live_{}", Keypair::new().to_base58_string());
        let q = timeout(TIMEOUT, Quic::new(&host, &key, roots)).await.unwrap().unwrap();
        let tip = Pubkey::new_unique();
        let client = FlashLandClient {
            rpc: SolanaRpcClient::new("http://localhost:8899".into()),
            tip,
            sender: Sender::Quic(q),
        };
        for amount in [MIN_TIP, MIN_TIP + 1] {
            client.send_transaction(TradeType::Sell, &signed(tip, amount, 1), false).await.unwrap();
        }
        server.await.unwrap();
    }

    #[tokio::test]
    async fn https_request_and_receipt() {
        use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let tip = Pubkey::new_unique();
        let config = FlashLandConfig::new("test-secret".into(), tip, SwqosRegion::NewYork).https();
        assert!(!format!("{config:?}").contains("test-secret"));
        let mut client =
            FlashLandClient::new("http://localhost:8899".into(), config).await.unwrap();
        let Sender::Https(_, url) = &mut client.sender else { panic!() };
        assert_eq!(url, "https://send.nyc.flashland.dev/v1/transactions");
        *url = format!("http://{}/v1/transactions", listener.local_addr().unwrap());
        let tx = signed(tip, MIN_TIP, 1);
        let sig = tx.signatures[0];
        let bytes = wincode::serialize(&tx).unwrap();
        let server = tokio::spawn(async move {
            let mut socket = BufReader::new(listener.accept().await.unwrap().0);
            let mut headers = String::new();
            while socket.read_line(&mut headers).await.unwrap() > 2 {}
            assert!(headers.starts_with("POST /v1/transactions "));
            assert!(headers.contains("authorization: Bearer test-secret"));
            let len = headers
                .lines()
                .find_map(|s| s.strip_prefix("content-length: "))
                .unwrap()
                .parse()
                .unwrap();
            let mut body = vec![0; len];
            socket.read_exact(&mut body).await.unwrap();
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
                serde_json::json!({"transaction":STANDARD.encode(bytes)})
            );
            let reply = format!(r#"{{"accepted":true,"signature":"{sig}"}}"#);
            socket
                .write_all(
                    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{reply}", reply.len())
                        .as_bytes(),
                )
                .await
                .unwrap();
        });
        client.send_transaction(TradeType::Buy, &tx, false).await.unwrap();
        server.await.unwrap();
    }
}

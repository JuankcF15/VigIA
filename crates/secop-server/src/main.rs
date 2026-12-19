use std::net::SocketAddr;

use anyhow::{Context, Result};
use secop_infrastructure::{secop_client::SocrataClient, socrata_config::SocrataConfig};
use secop_server::{AppState, router};
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt::layer())
        .init();

    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let address = std::env::var("SECOP_SERVER_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
        .parse::<SocketAddr>()
        .context("SECOP_SERVER_ADDR must be a valid socket address")?;
    let listener = TcpListener::bind(address)
        .await
        .with_context(|| format!("failed to bind server to {address}"))?;

    tracing::info!(%address, "SECOP server listening");
    axum::serve(listener, router(AppState::new(client)))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("SECOP server stopped with an error")
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown signal received");
}

use std::{net::SocketAddr, sync::Arc};

use anyhow::{Context, Result};
use secop_infrastructure::{
    postgres::PostgresRepository, secop_client::SocrataClient, socrata_config::SocrataConfig,
};
use secop_server::{AppState, router};
use tokio::net::TcpListener;
use tracing::{info, warn};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt::layer())
        .init();

    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let repository = match PostgresRepository::from_env().await {
        Ok(repository) => Some(Arc::new(repository)),
        Err(error) if error.to_string().contains("DATABASE_URL is required") => {
            warn!("DATABASE_URL no está configurada; el servidor funcionará sin persistencia");
            None
        }
        Err(error) => return Err(anyhow::anyhow!(error.to_string())),
    };
    let address = std::env::var("SECOP_SERVER_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
        .parse::<SocketAddr>()
        .context("SECOP_SERVER_ADDR must be a valid socket address")?;
    let listener = TcpListener::bind(address)
        .await
        .with_context(|| format!("failed to bind server to {address}"))?;

    info!(%address, persistent = repository.is_some(), "SECOP server listening");
    let app = match repository {
        Some(repository) => router(AppState::with_repository(client, repository)),
        None => router(AppState::new(client)),
    };
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("SECOP server stopped with an error")
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown signal received");
}

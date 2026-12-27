use anyhow::{Context, Result, bail};
use std::time::Instant;

use crate::ports::{
    AmendmentSource, BidSource, ContractSource, DocumentSource, ExecutionSource, PaaSource,
    PaymentSource, ProcessSource, TendererSource,
};

use super::relations::import_process_rows_with_relations;
use super::types::{ProcessImport, elapsed_us};

/// Fetches and converts one page through the application source port.
pub async fn import_process_page<S: ProcessSource>(
    source: &S,
    offset: u64,
    limit: u32,
) -> Result<ProcessImport> {
    let started = Instant::now();
    let fetch_started = Instant::now();
    let rows = source
        .fetch_page(offset, limit)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch SECOP process page")?;
    let process_fetch_us = elapsed_us(fetch_started);
    let mut import = super::package::build_process_package(&rows)?;
    import.timings.process_fetch_us = process_fetch_us;
    import.timings.total_us = elapsed_us(started);
    Ok(import)
}

/// Fetches a process page and all related rows with bounded batch queries.
pub async fn import_process_page_with_relations<
    S: ProcessSource
        + BidSource
        + ContractSource
        + TendererSource
        + AmendmentSource
        + ExecutionSource
        + PaymentSource
        + PaaSource
        + DocumentSource
        + Sync,
>(
    source: &S,
    offset: u64,
    limit: u32,
) -> Result<ProcessImport> {
    let started = Instant::now();
    let fetch_started = Instant::now();
    let rows = source
        .fetch_page(offset, limit)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch SECOP process page")?;
    let process_fetch_us = elapsed_us(fetch_started);
    let mut import = import_process_rows_with_relations(source, rows).await?;
    import.timings.process_fetch_us = process_fetch_us;
    import.timings.total_us = elapsed_us(started);
    Ok(import)
}

/// Fetches one process by its SECOP identifier and imports all related rows.
pub async fn import_process_by_code_with_relations<
    S: ProcessSource
        + BidSource
        + ContractSource
        + TendererSource
        + AmendmentSource
        + ExecutionSource
        + PaymentSource
        + PaaSource
        + DocumentSource
        + Sync,
>(
    source: &S,
    code: &str,
) -> Result<ProcessImport> {
    let code = code.trim();
    if code.is_empty() {
        bail!("process code cannot be empty");
    }
    let started = Instant::now();
    let fetch_started = Instant::now();
    let row = source
        .fetch_by_id(code)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch SECOP process by code")?
        .with_context(|| format!("SECOP process not found: {code}"))?;
    let process_fetch_us = elapsed_us(fetch_started);
    let mut import = import_process_rows_with_relations(source, vec![row]).await?;
    import.timings.process_fetch_us = process_fetch_us;
    import.timings.total_us = elapsed_us(started);
    Ok(import)
}

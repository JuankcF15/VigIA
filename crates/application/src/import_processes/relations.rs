use std::collections::HashSet;
use std::time::Instant;

use anyhow::{Context, Result};
use domain::{RawSecopDocument, RawSecopProcess};

use crate::ports::{
    AmendmentSource, BidSource, ContractSource, DocumentSource, ExecutionSource, PaaSource,
    PaymentSource, ProcessSource, TendererSource,
};

use super::types::{ImportTimings, ProcessImport, elapsed_us};
use super::{ProcessRelations, package};

/// Enriches an already selected set of processes with all related SECOP rows.
/// This is used by the API when a caller selects one process by its identifier.
pub async fn import_process_rows_with_relations<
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
    rows: Vec<RawSecopProcess>,
) -> Result<ProcessImport> {
    let started = Instant::now();
    let mut timings = ImportTimings::default();
    let process_ids = unique_ids(
        rows.iter()
            .filter_map(|row| row.id_del_proceso.as_deref())
            .map(Some),
    );
    let relation_process_ids = unique_ids(rows.iter().flat_map(|row| {
        [
            row.id_del_proceso.as_deref(),
            row.id_del_portafolio.as_deref(),
            row.id_portafolio.as_deref(),
            row.referencia_del_proceso.as_deref(),
            row.referencia.as_deref(),
        ]
    }));
    let portfolio_ids = unique_ids(rows.iter().flat_map(|row| {
        [
            row.id_del_portafolio.as_deref(),
            row.id_portafolio.as_deref(),
        ]
    }));

    let fetch_started = Instant::now();
    let related_processes = ProcessSource::fetch_for_portfolios(source, &portfolio_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP process versions")?;
    timings.related_processes_fetch_us = elapsed_us(fetch_started);

    let fetch_started = Instant::now();
    let bids = BidSource::fetch_for_processes(source, &relation_process_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP bids")?;
    timings.bids_fetch_us = elapsed_us(fetch_started);

    let fetch_started = Instant::now();
    let mut relation_errors = Vec::new();
    let paa = match PaaSource::fetch_for_process_contexts(source, &rows).await {
        Ok(paa) => paa,
        Err(error) => {
            relation_errors.push(format!("PAA relation fetch failed: {error}"));
            Vec::new()
        }
    };
    timings.paa_fetch_us = elapsed_us(fetch_started);

    let fetch_started = Instant::now();
    let contracts = ContractSource::fetch_for_processes(source, &relation_process_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP contracts")?;
    timings.contracts_fetch_us = elapsed_us(fetch_started);
    let contract_ids = unique_ids(
        contracts
            .iter()
            .filter_map(|row| row.id_contrato.as_deref())
            .map(Some),
    );

    let fetch_started = Instant::now();
    let executions = ExecutionSource::fetch_for_contracts(source, &contract_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP execution rows")?;
    timings.execution_fetch_us = elapsed_us(fetch_started);

    let payments = PaymentSource::fetch_for_contracts(source, &contract_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP payments")?;

    let fetch_started = Instant::now();
    let tenderers = TendererSource::fetch_for_processes(source, &process_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP tenderers")?;
    timings.tenderers_fetch_us = elapsed_us(fetch_started);

    let fetch_started = Instant::now();
    let amendments = AmendmentSource::fetch_for_contracts(source, &contract_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP amendments")?;
    timings.amendments_fetch_us = elapsed_us(fetch_started);

    let fetch_started = Instant::now();
    let mut documents = DocumentSource::fetch_for_processes(source, &relation_process_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch process SECOP documents")?;
    timings.process_documents_fetch_us = elapsed_us(fetch_started);

    let fetch_started = Instant::now();
    documents.extend(
        DocumentSource::fetch_for_contracts(source, &contract_ids)
            .await
            .map_err(|error| anyhow::anyhow!(error))
            .context("failed to fetch contract SECOP documents")?,
    );
    timings.contract_documents_fetch_us = elapsed_us(fetch_started);

    let mut import = package::build_process_package_with_relations(
        &rows,
        &ProcessRelations {
            tenderers,
            bids,
            contracts,
            amendments,
            executions,
            payments,
            paa,
            related_processes,
            documents: deduplicate_documents(documents),
        },
    )?;
    import.relation_errors = relation_errors;
    import.timings.related_processes_fetch_us = timings.related_processes_fetch_us;
    import.timings.bids_fetch_us = timings.bids_fetch_us;
    import.timings.paa_fetch_us = timings.paa_fetch_us;
    import.timings.contracts_fetch_us = timings.contracts_fetch_us;
    import.timings.execution_fetch_us = timings.execution_fetch_us;
    import.timings.tenderers_fetch_us = timings.tenderers_fetch_us;
    import.timings.amendments_fetch_us = timings.amendments_fetch_us;
    import.timings.process_documents_fetch_us = timings.process_documents_fetch_us;
    import.timings.contract_documents_fetch_us = timings.contract_documents_fetch_us;
    import.timings.total_us = elapsed_us(started);
    Ok(import)
}

fn unique_ids<'a>(values: impl Iterator<Item = Option<&'a str>>) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .filter_map(|value| value.map(str::trim))
        .filter(|value| !value.is_empty())
        .filter(|value| seen.insert((*value).to_owned()))
        .map(str::to_owned)
        .collect()
}

fn deduplicate_documents(documents: Vec<RawSecopDocument>) -> Vec<RawSecopDocument> {
    let mut seen = HashSet::new();
    documents
        .into_iter()
        .filter(|document| {
            let key = document.id_documento.clone().unwrap_or_else(|| {
                format!(
                    "{}|{}|{}|{}",
                    document.proceso.as_deref().unwrap_or_default(),
                    document.n_mero_de_contrato.as_deref().unwrap_or_default(),
                    document.nombre_archivo.as_deref().unwrap_or_default(),
                    document
                        .url_descarga_documento
                        .as_ref()
                        .map(|url| url.as_str())
                        .unwrap_or_default(),
                )
            });
            seen.insert(key)
        })
        .collect()
}

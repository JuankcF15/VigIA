use std::collections::HashSet;
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use secop_domain::{OcdsPackage, OcdsPublisher, RawSecopProcess};
use serde::Serialize;

use crate::adapt_relations::{ProcessRelations, adapt_process_with_relations};
use crate::ports::{
    AmendmentSource, BidSource, ContractSource, DocumentSource, ExecutionSource, PaaSource,
    PackageWriter, ProcessSource, TendererSource,
};
use crate::quality::{QualityEngine, QualityRecord, QualityReport};

const BIDS_EXTENSION_URL: &str = "https://raw.githubusercontent.com/open-contracting-extensions/ocds_bid_extension/v1.1.5/extension.json";

#[derive(Debug, Serialize)]
pub struct RejectedProcess {
    pub row_index: usize,
    pub error: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ImportTimings {
    pub process_fetch_us: u64,
    pub related_processes_fetch_us: u64,
    pub bids_fetch_us: u64,
    pub paa_fetch_us: u64,
    pub contracts_fetch_us: u64,
    pub execution_fetch_us: u64,
    pub tenderers_fetch_us: u64,
    pub amendments_fetch_us: u64,
    pub process_documents_fetch_us: u64,
    pub contract_documents_fetch_us: u64,
    pub quality_us: u64,
    pub adaptation_us: u64,
    pub package_build_us: u64,
    pub package_write_us: u64,
    pub quality_write_us: u64,
    pub quarantine_write_us: u64,
    pub rejection_write_us: u64,
    pub total_us: u64,
}

#[derive(Debug, Clone)]
pub struct RawImportData {
    pub processes: Vec<RawSecopProcess>,
    pub relations: ProcessRelations,
}

#[derive(Debug)]
pub struct ProcessImport {
    pub package: OcdsPackage,
    pub rejections: Vec<RejectedProcess>,
    pub imported_rows: usize,
    pub quality_reports: Vec<QualityReport>,
    pub quarantine: Vec<QualityRecord>,
    pub raw: RawImportData,
    pub timings: ImportTimings,
}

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
    let mut import = build_process_package(&rows)?;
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

/// Enriches an already selected set of processes with all related SECOP rows.
/// This is used by the API when a caller selects one process by its identifier.
pub async fn import_process_rows_with_relations<
    S: ProcessSource
        + BidSource
        + ContractSource
        + TendererSource
        + AmendmentSource
        + ExecutionSource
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
    let paa_process_ids = unique_ids(rows.iter().flat_map(|row| {
        [
            row.id_del_proceso.as_deref(),
            row.id_del_portafolio.as_deref(),
            row.id_portafolio.as_deref(),
        ]
    }));
    let paa_references = unique_ids(rows.iter().flat_map(|row| {
        [
            row.referencia_del_proceso.as_deref(),
            row.referencia.as_deref(),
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
    let paa = if rows.len() == 1 {
        PaaSource::fetch_for_process_context(source, &rows[0]).await
    } else {
        PaaSource::fetch_for_processes_with_references(source, &paa_process_ids, &paa_references)
            .await
    }
    .map_err(|error| anyhow::anyhow!(error))
    .context("failed to fetch related SECOP PAA items")?;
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

    let mut import = build_process_package_with_relations(
        &rows,
        &ProcessRelations {
            tenderers,
            bids,
            contracts,
            amendments,
            executions,
            paa,
            related_processes,
            documents: deduplicate_documents(documents),
        },
    )?;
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

/// Converts a page of typed SECOP rows into one OCDS package.
pub fn build_process_package(rows: &[RawSecopProcess]) -> Result<ProcessImport> {
    build_process_package_with_relations(rows, &ProcessRelations::default())
}

/// Converts processes and already fetched related rows into an OCDS package.
pub fn build_process_package_with_relations(
    rows: &[RawSecopProcess],
    relations: &ProcessRelations,
) -> Result<ProcessImport> {
    if rows.is_empty() {
        bail!("no process rows were returned by Socrata");
    }

    let started = Instant::now();
    let quality_started = Instant::now();
    let quality_reports = QualityEngine::assess_all(rows, relations);
    let quality_us = elapsed_us(quality_started);
    let quarantine = QualityEngine::quarantined_records(&quality_reports);
    let process_quality = quality_reports
        .iter()
        .find(|report| report.dataset_id == "secop-processes")
        .expect("process quality report is always produced");
    let mut releases = Vec::new();
    let mut rejections = Vec::new();
    let adaptation_started = Instant::now();

    for (row_index, row) in rows.iter().enumerate() {
        if !QualityEngine::process_is_publishable(row) {
            let error = quality_error_for_row(process_quality, row_index)
                .unwrap_or_else(|| "process rejected by quality rules".to_owned());
            rejections.push(RejectedProcess { row_index, error });
            continue;
        }
        match adapt_process_with_relations(row, relations) {
            Ok(release) => releases.push(release),
            Err(error) => rejections.push(RejectedProcess {
                row_index,
                error: error.to_string(),
            }),
        }
    }

    let adaptation_us = elapsed_us(adaptation_started);
    if releases.is_empty() {
        bail!("no valid process rows could be adapted");
    }

    let published_date = releases
        .first()
        .map(|release| release.date.clone())
        .context("first adapted release has no date")?;
    let imported_rows = releases.len();

    let package_started = Instant::now();
    let package = OcdsPackage {
        uri: "https://vigia.example.org/ocds/packages/secop-processes".to_owned(),
        version: "1.1".to_owned(),
        published_date,
        publisher: OcdsPublisher {
            name: "VigIA - paquete normalizado de investigación".to_owned(),
            uri: "https://vigia.example.org".to_owned(),
        },
        license: "https://creativecommons.org/licenses/by/4.0/".to_owned(),
        extensions: if releases.iter().any(|release| release.bids.is_some()) {
            vec![BIDS_EXTENSION_URL.to_owned()]
        } else {
            Vec::new()
        },
        releases,
    };

    let package_build_us = elapsed_us(package_started);
    Ok(ProcessImport {
        package,
        rejections,
        imported_rows,
        quality_reports,
        quarantine,
        raw: RawImportData {
            processes: rows.to_vec(),
            relations: relations.clone(),
        },
        timings: ImportTimings {
            quality_us,
            adaptation_us,
            package_build_us,
            total_us: elapsed_us(started),
            ..Default::default()
        },
    })
}

fn quality_error_for_row(report: &QualityReport, row_index: usize) -> Option<String> {
    report
        .records
        .iter()
        .find(|record| record.row_index == row_index)
        .and_then(|record| record.issues.first())
        .map(|issue| format!("{}: {}", issue.code, issue.message))
}

pub fn write_process_package<W: PackageWriter>(
    writer: &W,
    import: &ProcessImport,
    output_path: &Path,
) -> Result<()> {
    writer
        .write(&import.package, output_path)
        .map_err(|error| anyhow::anyhow!(error))
}

fn elapsed_us(started: Instant) -> u64 {
    started.elapsed().as_micros().min(u64::MAX as u128) as u64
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

fn deduplicate_documents(
    documents: Vec<secop_domain::RawSecopDocument>,
) -> Vec<secop_domain::RawSecopDocument> {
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

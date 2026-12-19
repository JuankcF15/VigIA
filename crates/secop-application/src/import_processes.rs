use std::collections::HashSet;
use std::path::Path;

use anyhow::{Context, Result, bail};
use secop_domain::{OcdsPackage, OcdsPublisher, RawSecopProcess};
use serde::Serialize;

use crate::adapt_relations::{ProcessRelations, adapt_process_with_relations};
use crate::ports::{
    AmendmentSource, BidSource, ContractSource, DocumentSource, ExecutionSource, PaaSource,
    PackageWriter, ProcessSource, TendererSource,
};

const BIDS_EXTENSION_URL: &str = "https://raw.githubusercontent.com/open-contracting-extensions/ocds_bid_extension/v1.1.5/extension.json";

#[derive(Debug, Serialize)]
pub struct RejectedProcess {
    pub row_index: usize,
    pub error: String,
}

#[derive(Debug)]
pub struct ProcessImport {
    pub package: OcdsPackage,
    pub rejections: Vec<RejectedProcess>,
    pub imported_rows: usize,
}

/// Fetches and converts one page through the application source port.
pub async fn import_process_page<S: ProcessSource>(
    source: &S,
    offset: u64,
    limit: u32,
) -> Result<ProcessImport> {
    let rows = source
        .fetch_page(offset, limit)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch SECOP process page")?;
    build_process_package(&rows)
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
    let rows = source
        .fetch_page(offset, limit)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch SECOP process page")?;
    import_process_rows_with_relations(source, rows).await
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
        ]
    }));
    let portfolio_ids = unique_ids(rows.iter().flat_map(|row| {
        [
            row.id_del_portafolio.as_deref(),
            row.id_portafolio.as_deref(),
        ]
    }));

    let related_processes = ProcessSource::fetch_for_portfolios(source, &portfolio_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP process versions")?;

    let bids = BidSource::fetch_for_processes(source, &relation_process_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP bids")?;
    let paa = PaaSource::fetch_for_processes(source, &relation_process_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP PAA items")?;
    let contracts = ContractSource::fetch_for_processes(source, &relation_process_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP contracts")?;
    let contract_ids = unique_ids(
        contracts
            .iter()
            .filter_map(|row| row.id_contrato.as_deref())
            .map(Some),
    );
    let executions = ExecutionSource::fetch_for_contracts(source, &contract_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP execution rows")?;
    let tenderers = TendererSource::fetch_for_processes(source, &process_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP tenderers")?;
    let amendments = AmendmentSource::fetch_for_contracts(source, &contract_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch related SECOP amendments")?;
    let mut documents = DocumentSource::fetch_for_processes(source, &relation_process_ids)
        .await
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch process SECOP documents")?;
    documents.extend(
        DocumentSource::fetch_for_contracts(source, &contract_ids)
            .await
            .map_err(|error| anyhow::anyhow!(error))
            .context("failed to fetch contract SECOP documents")?,
    );

    build_process_package_with_relations(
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
    )
}

/// Converts a page of typed SECOP rows into one OCDS release package.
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

    let mut releases = Vec::new();
    let mut rejections = Vec::new();

    for (row_index, row) in rows.iter().enumerate() {
        match adapt_process_with_relations(row, relations) {
            Ok(release) => releases.push(release),
            Err(error) => rejections.push(RejectedProcess {
                row_index,
                error: error.to_string(),
            }),
        }
    }

    if releases.is_empty() {
        bail!("no valid process rows could be adapted");
    }

    let published_date = releases
        .first()
        .map(|release| release.date.clone())
        .context("first adapted release has no date")?;
    let imported_rows = releases.len();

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

    Ok(ProcessImport {
        package,
        rejections,
        imported_rows,
    })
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

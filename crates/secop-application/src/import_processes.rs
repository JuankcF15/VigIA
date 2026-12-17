use std::path::Path;

use anyhow::{Context, Result, bail};
use secop_domain::{OcdsPackage, OcdsPublisher, RawSecopProcess};
use serde::Serialize;

use crate::adapt_process::adapt_process;
use crate::ports::{PackageWriter, ProcessSource};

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
pub fn import_process_page<S: ProcessSource>(
    source: &S,
    offset: u64,
    limit: u32,
) -> Result<ProcessImport> {
    let rows = source
        .fetch_page(offset, limit)
        .map_err(|error| anyhow::anyhow!(error))
        .context("failed to fetch SECOP process page")?;
    build_process_package(&rows)
}

/// Converts a page of typed SECOP rows into one OCDS release package.
pub fn build_process_package(rows: &[RawSecopProcess]) -> Result<ProcessImport> {
    if rows.is_empty() {
        bail!("no process rows were returned by Socrata");
    }

    let mut releases = Vec::new();
    let mut rejections = Vec::new();

    for (row_index, row) in rows.iter().enumerate() {
        match adapt_process(row) {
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
        extensions: Vec::new(),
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

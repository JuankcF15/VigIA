use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use secop_infrastructure::secop_to_ocds::adapt_process;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, Serialize)]
pub struct RejectedProcess {
    pub row_index: usize,
    pub error: String,
}

#[derive(Debug)]
pub struct ProcessImport {
    pub package: Value,
    pub rejections: Vec<RejectedProcess>,
    pub imported_rows: usize,
}

/// Converts a page of raw SECOP rows into one OCDS release package.
///
/// Invalid rows are reported and skipped so one malformed public row does not
/// discard all valid rows from the page. If no row can be adapted, the page is
/// rejected instead of producing an invalid OCDS package.
pub fn build_process_package(rows: &[Value]) -> Result<ProcessImport> {
    if rows.is_empty() {
        bail!("no process rows were returned by Socrata");
    }

    let mut releases = Vec::new();
    let mut rejections = Vec::new();

    for (row_index, row) in rows.iter().enumerate() {
        match adapt_process(row) {
            Ok(package) => {
                let release = package
                    .get("releases")
                    .and_then(Value::as_array)
                    .and_then(|items| items.first())
                    .cloned()
                    .with_context(|| format!("adapted row {row_index} has no release"))?;
                releases.push(release);
            }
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
        .and_then(|release| release.get("date"))
        .and_then(Value::as_str)
        .context("first adapted release has no date")?;

    let imported_rows = releases.len();
    let package = json!({
        "uri": "https://vigia.example.org/ocds/packages/secop-processes",
        "version": "1.1",
        "publishedDate": published_date,
        "publisher": {
            "name": "VigIA - paquete normalizado de investigación",
            "uri": "https://vigia.example.org"
        },
        "license": "https://creativecommons.org/licenses/by/4.0/",
        "extensions": [],
        "releases": releases
    });

    Ok(ProcessImport {
        package,
        rejections,
        imported_rows,
    })
}

/// Writes the OCDS package and, when needed, a sibling rejection report.
pub fn write_process_package(
    import: &ProcessImport,
    output_path: &Path,
) -> Result<Option<PathBuf>> {
    let parent = output_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty());
    if let Some(parent) = parent {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create output directory {}", parent.display()))?;
    }

    let package_json =
        serde_json::to_vec_pretty(&import.package).context("failed to serialize OCDS package")?;
    fs::write(output_path, package_json)
        .with_context(|| format!("failed to write OCDS package {}", output_path.display()))?;

    if import.rejections.is_empty() {
        return Ok(None);
    }

    let rejection_path = rejection_path(output_path);
    let rejection_json = serde_json::to_vec_pretty(&json!({
        "source": "SECOP II / Datos Abiertos Colombia",
        "rejections": import.rejections
    }))
    .context("failed to serialize rejection report")?;
    fs::write(&rejection_path, rejection_json).with_context(|| {
        format!(
            "failed to write rejection report {}",
            rejection_path.display()
        )
    })?;

    Ok(Some(rejection_path))
}

fn rejection_path(output_path: &Path) -> PathBuf {
    let mut path = output_path.to_owned();
    path.set_extension("errors.json");
    path
}

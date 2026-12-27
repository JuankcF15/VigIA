use std::time::Instant;

use anyhow::{Context, Result, bail};
use domain::{OcdsPackage, OcdsPublisher, RawSecopProcess};

use super::adaptation::relations::{ProcessRelations, adapt_process_with_relations};
use super::quality::QualityEngine;
use super::quality_helpers::quality_error_for_row;
use super::types::{ImportTimings, ProcessImport, RawImportData, RejectedProcess, elapsed_us};

const BIDS_EXTENSION_URL: &str = "https://raw.githubusercontent.com/open-contracting-extensions/ocds_bid_extension/v1.1.5/extension.json";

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
        relation_errors: Vec::new(),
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

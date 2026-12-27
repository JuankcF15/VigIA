use domain::{OcdsPackage, RawSecopProcess};
use serde::Serialize;

use super::adaptation::relations::ProcessRelations;
use super::quality::{QualityRecord, QualityReport};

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
    pub relation_errors: Vec<String>,
    pub raw: RawImportData,
    pub timings: ImportTimings,
}

pub(super) fn elapsed_us(started: std::time::Instant) -> u64 {
    started.elapsed().as_micros().min(u64::MAX as u128) as u64
}

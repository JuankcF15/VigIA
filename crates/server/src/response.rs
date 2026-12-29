use application::{ImportReceipt, ProcessImport};
use domain::OcdsPackage;
use serde::{Deserialize, Serialize};

pub(crate) const API_MAX_LIMIT: u32 = 1_000;

#[derive(Debug, Deserialize)]
pub(crate) struct ProcessSearchQuery {
    pub(crate) q: Option<String>,
    pub(crate) offset: Option<u64>,
    pub(crate) limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct PaginationQuery {
    pub(crate) offset: Option<u64>,
    pub(crate) limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct AnalysisRunsQuery {
    pub(crate) population_id: Option<i64>,
    pub(crate) import_batch_id: Option<i64>,
    pub(crate) offset: Option<u64>,
    pub(crate) limit: Option<u32>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ApiResponse<T, M = ()> {
    pub(crate) data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) meta: Option<M>,
}

#[derive(Debug, Serialize)]
pub(crate) struct HealthData {
    pub(crate) status: &'static str,
}

#[derive(Debug, Serialize)]
pub(crate) struct CollectionMeta {
    pub(crate) offset: u64,
    pub(crate) limit: u32,
    pub(crate) count: usize,
    pub(crate) total: i64,
}

#[derive(Debug, Serialize)]
pub(crate) struct ImportData {
    pub(crate) package: OcdsPackage,
    pub(crate) imported_rows: usize,
    pub(crate) rejections: Vec<application::import_processes::RejectedProcess>,
    pub(crate) persistence: Option<ImportReceipt>,
}

pub(crate) fn validate_limit(limit: Option<u32>) -> Result<u32, &'static str> {
    let limit = limit.unwrap_or(50);
    if !(1..=API_MAX_LIMIT).contains(&limit) {
        return Err("limit debe estar entre 1 y 1000");
    }
    Ok(limit)
}

pub(crate) fn validate_pagination(
    offset: Option<u64>,
    limit: Option<u32>,
) -> Result<(u64, u32), &'static str> {
    validate_limit(limit).map(|limit| (offset.unwrap_or(0), limit))
}

pub(crate) fn import_data(import: ProcessImport, persistence: Option<ImportReceipt>) -> ImportData {
    ImportData {
        package: import.package,
        imported_rows: import.imported_rows,
        rejections: import.rejections,
        persistence,
    }
}

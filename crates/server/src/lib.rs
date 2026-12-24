use std::sync::Arc;

use application::{
    ImportPersistenceError, ImportReceipt, ImportRepository, ProcessImport, StorageError,
    import_and_persist_rows_with_relations, import_process_rows_with_relations,
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use domain::{OcdsPackage, RawSecopProcess};
use infrastructure::secop_client::{SocrataClient, SocrataClientError};
use serde::{Deserialize, Serialize};
use tokio::sync::Semaphore;
use tracing::error;

const API_MAX_LIMIT: u32 = 1_000;

#[derive(Clone)]
pub struct AppState {
    pub client: Arc<SocrataClient>,
    pub repository: Option<Arc<dyn ImportRepository>>,
    import_limit: Arc<Semaphore>,
}

impl AppState {
    pub fn new(client: SocrataClient) -> Self {
        Self {
            client: Arc::new(client),
            repository: None,
            import_limit: Arc::new(Semaphore::new(4)),
        }
    }

    pub fn with_repository(client: SocrataClient, repository: Arc<dyn ImportRepository>) -> Self {
        Self {
            client: Arc::new(client),
            repository: Some(repository),
            import_limit: Arc::new(Semaphore::new(4)),
        }
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/processes", get(list_processes))
        .route("/api/v1/processes/{process_id}", get(get_process))
        .route(
            "/api/v1/imports/processes/{process_id}",
            post(import_process),
        )
        .with_state(state)
}

#[derive(Debug, Deserialize)]
pub struct ProcessSearchQuery {
    pub q: Option<String>,
    pub offset: Option<u64>,
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize)]
struct ApiResponse<T, M = ()> {
    data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    meta: Option<M>,
}

#[derive(Debug, Serialize)]
struct HealthData {
    status: &'static str,
}

#[derive(Debug, Serialize)]
struct CollectionMeta {
    offset: u64,
    limit: u32,
    count: usize,
}

#[derive(Debug, Serialize)]
pub struct ImportData {
    pub package: OcdsPackage,
    pub imported_rows: usize,
    pub rejections: Vec<application::import_processes::RejectedProcess>,
    pub persistence: Option<ImportReceipt>,
}

#[derive(Debug)]
enum ApiError {
    BadRequest(&'static str),
    NotFound(&'static str),
    Upstream(SocrataClientError),
    Import(anyhow::Error),
    Persistence(StorageError),
}

#[derive(Debug, Serialize)]
struct ErrorEnvelope {
    error: ErrorDetail,
}

#[derive(Debug, Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: &'static str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, detail) = match self {
            Self::BadRequest(message) => (
                StatusCode::BAD_REQUEST,
                ErrorDetail {
                    code: "invalid_request",
                    message,
                },
            ),
            Self::NotFound(message) => (
                StatusCode::NOT_FOUND,
                ErrorDetail {
                    code: "not_found",
                    message,
                },
            ),
            Self::Upstream(error) => {
                error!(error = %error, "Socrata upstream request failed");
                (
                    upstream_status(&error),
                    ErrorDetail {
                        code: "upstream_error",
                        message: "Socrata no está disponible o rechazó la consulta",
                    },
                )
            }
            Self::Import(error) => {
                error!(error = %error, "SECOP import failed");
                (
                    StatusCode::BAD_GATEWAY,
                    ErrorDetail {
                        code: "import_error",
                        message: "no fue posible importar el proceso",
                    },
                )
            }
            Self::Persistence(error) => {
                error!(error = %error, "SECOP import persistence failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorDetail {
                        code: "persistence_error",
                        message: "no fue posible guardar la importación",
                    },
                )
            }
        };

        (status, Json(ErrorEnvelope { error: detail })).into_response()
    }
}

fn upstream_status(error: &SocrataClientError) -> StatusCode {
    match error {
        SocrataClientError::InvalidLimit { .. } => StatusCode::BAD_REQUEST,
        SocrataClientError::HttpStatus { status: 429 } => StatusCode::TOO_MANY_REQUESTS,
        SocrataClientError::HttpStatus { status } if *status >= 500 => StatusCode::BAD_GATEWAY,
        _ => StatusCode::BAD_GATEWAY,
    }
}

async fn health() -> Json<ApiResponse<HealthData>> {
    Json(ApiResponse {
        data: HealthData { status: "ok" },
        meta: None,
    })
}

async fn list_processes(
    State(state): State<AppState>,
    Query(query): Query<ProcessSearchQuery>,
) -> Result<Json<ApiResponse<Vec<RawSecopProcess>, CollectionMeta>>, ApiError> {
    let offset = query.offset.unwrap_or(0);
    let limit = validate_limit(query.limit)?;
    let search = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let rows = match search {
        Some(search) => state
            .client
            .search_processes(search, offset, limit)
            .await
            .map_err(ApiError::Upstream)?,
        None => state
            .client
            .fetch_processes_page(offset, limit)
            .await
            .map_err(ApiError::Upstream)?,
    };
    let count = rows.len();

    Ok(Json(ApiResponse {
        data: rows,
        meta: Some(CollectionMeta {
            offset,
            limit,
            count,
        }),
    }))
}

async fn get_process(
    State(state): State<AppState>,
    Path(process_id): Path<String>,
) -> Result<Json<ApiResponse<RawSecopProcess>>, ApiError> {
    let process = state
        .client
        .fetch_process_by_id(&process_id)
        .await
        .map_err(ApiError::Upstream)?
        .ok_or(ApiError::NotFound("el proceso no existe"))?;

    Ok(Json(ApiResponse {
        data: process,
        meta: None,
    }))
}

async fn import_process(
    State(state): State<AppState>,
    Path(process_id): Path<String>,
) -> Result<Json<ApiResponse<ImportData>>, ApiError> {
    let _permit = state
        .import_limit
        .clone()
        .acquire_owned()
        .await
        .map_err(|_| ApiError::Import(anyhow::anyhow!("import concurrency limit is closed")))?;
    let process = state
        .client
        .fetch_process_by_id(&process_id)
        .await
        .map_err(ApiError::Upstream)?
        .ok_or(ApiError::NotFound("el proceso no existe"))?;
    let (import, persistence) = match state.repository.as_ref() {
        Some(repository) => {
            let persisted = import_and_persist_rows_with_relations(
                &*state.client,
                vec![process],
                repository.as_ref(),
            )
            .await
            .map_err(map_import_persistence_error)?;
            (persisted.import, Some(persisted.receipt))
        }
        None => {
            let import = import_process_rows_with_relations(&*state.client, vec![process])
                .await
                .map_err(ApiError::Import)?;
            (import, None)
        }
    };
    let data = import_data(import, persistence);

    Ok(Json(ApiResponse { data, meta: None }))
}

fn map_import_persistence_error(error: ImportPersistenceError) -> ApiError {
    match error {
        ImportPersistenceError::Import(error) => ApiError::Import(error),
        ImportPersistenceError::Persistence(error) => ApiError::Persistence(error),
    }
}

fn import_data(import: ProcessImport, persistence: Option<ImportReceipt>) -> ImportData {
    ImportData {
        package: import.package,
        imported_rows: import.imported_rows,
        rejections: import.rejections,
        persistence,
    }
}

fn validate_limit(limit: Option<u32>) -> Result<u32, ApiError> {
    let limit = limit.unwrap_or(50);
    if !(1..=API_MAX_LIMIT).contains(&limit) {
        return Err(ApiError::BadRequest("limit debe estar entre 1 y 1000"));
    }
    Ok(limit)
}

#[cfg(test)]
mod tests {
    use super::validate_limit;

    #[test]
    fn defaults_and_bounds_api_limit() {
        assert_eq!(validate_limit(None).expect("default should be valid"), 50);
        assert!(validate_limit(Some(0)).is_err());
        assert!(validate_limit(Some(1_001)).is_err());
    }
}

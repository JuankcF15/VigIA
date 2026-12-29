use application::{
    ImportPersistenceError, import_and_persist_rows_with_relations,
    import_process_rows_with_relations,
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use domain::RawSecopProcess;

use crate::{
    error::ApiError,
    response::{
        ApiResponse, CollectionMeta, ImportData, ProcessSearchQuery, import_data, validate_limit,
    },
    state::AppState,
};

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/processes", get(list_processes))
        .route("/api/v1/processes/{process_id}", get(get_process))
        .route(
            "/api/v1/processes/{process_id}/imports/{import_run_id}",
            get(get_persisted_process_release),
        )
        .route(
            "/api/v1/imports/processes/{process_id}",
            post(import_process),
        )
}

async fn list_processes(
    State(state): State<AppState>,
    Query(query): Query<ProcessSearchQuery>,
) -> Result<Json<ApiResponse<Vec<RawSecopProcess>, CollectionMeta>>, ApiError> {
    let offset = query.offset.unwrap_or(0);
    let limit = validate_limit(query.limit).map_err(ApiError::BadRequest)?;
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
            total: count as i64,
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

async fn get_persisted_process_release(
    State(state): State<AppState>,
    Path((process_id, import_run_id)): Path<(String, i64)>,
) -> Result<Json<ApiResponse<application::ProcessReleaseView>>, ApiError> {
    let repository = super::query_repository(&state)?;
    let release = repository
        .get_process_release(&process_id, import_run_id)
        .await
        .map_err(ApiError::Query)?
        .ok_or(ApiError::NotFound(
            "el proceso no tiene una versión OCDS persistida en esa importación",
        ))?;

    Ok(Json(ApiResponse {
        data: release,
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

    Ok(Json(ApiResponse {
        data: import_data(import, persistence),
        meta: None,
    }))
}

fn map_import_persistence_error(error: ImportPersistenceError) -> ApiError {
    match error {
        ImportPersistenceError::Import(error) => ApiError::Import(error),
        ImportPersistenceError::Persistence(error) => ApiError::Persistence(error),
    }
}

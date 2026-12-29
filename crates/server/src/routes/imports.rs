use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};

use crate::{
    error::ApiError,
    response::{ApiResponse, CollectionMeta, PaginationQuery, validate_pagination},
    state::AppState,
};

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/import-batches", get(list_import_batches))
        .route(
            "/api/v1/import-batches/{import_batch_id}",
            get(get_import_batch),
        )
        .route(
            "/api/v1/import-batches/{import_batch_id}/runs",
            get(list_import_runs),
        )
        .route("/api/v1/import-runs/{import_run_id}", get(get_import_run))
        .route(
            "/api/v1/populations/{population_id}/import-batches",
            get(list_population_import_batches),
        )
}

async fn list_import_batches(
    State(state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> Result<Json<ApiResponse<Vec<application::ImportBatchView>, CollectionMeta>>, ApiError> {
    list_import_batches_for(&state, None, query).await
}

async fn list_population_import_batches(
    State(state): State<AppState>,
    Path(population_id): Path<i64>,
    Query(query): Query<PaginationQuery>,
) -> Result<Json<ApiResponse<Vec<application::ImportBatchView>, CollectionMeta>>, ApiError> {
    list_import_batches_for(&state, Some(population_id), query).await
}

async fn list_import_batches_for(
    state: &AppState,
    population_id: Option<i64>,
    query: PaginationQuery,
) -> Result<Json<ApiResponse<Vec<application::ImportBatchView>, CollectionMeta>>, ApiError> {
    let (offset, limit) =
        validate_pagination(query.offset, query.limit).map_err(ApiError::BadRequest)?;
    let page = super::query_repository(state)?
        .list_import_batches(population_id, offset as i64, limit as i64)
        .await
        .map_err(ApiError::Query)?;

    Ok(Json(ApiResponse {
        data: page.items.clone(),
        meta: Some(CollectionMeta {
            offset,
            limit,
            count: page.items.len(),
            total: page.total,
        }),
    }))
}

async fn get_import_batch(
    State(state): State<AppState>,
    Path(import_batch_id): Path<i64>,
) -> Result<Json<ApiResponse<application::ImportBatchView>>, ApiError> {
    let batch = super::query_repository(&state)?
        .get_import_batch(import_batch_id)
        .await
        .map_err(ApiError::Query)?
        .ok_or(ApiError::NotFound("el batch de importación no existe"))?;

    Ok(Json(ApiResponse {
        data: batch,
        meta: None,
    }))
}

async fn list_import_runs(
    State(state): State<AppState>,
    Path(import_batch_id): Path<i64>,
    Query(query): Query<PaginationQuery>,
) -> Result<Json<ApiResponse<Vec<application::ImportRunView>, CollectionMeta>>, ApiError> {
    let (offset, limit) =
        validate_pagination(query.offset, query.limit).map_err(ApiError::BadRequest)?;
    let page = super::query_repository(&state)?
        .list_import_runs(import_batch_id, offset as i64, limit as i64)
        .await
        .map_err(ApiError::Query)?;

    Ok(Json(ApiResponse {
        data: page.items.clone(),
        meta: Some(CollectionMeta {
            offset,
            limit,
            count: page.items.len(),
            total: page.total,
        }),
    }))
}

async fn get_import_run(
    State(state): State<AppState>,
    Path(import_run_id): Path<i64>,
) -> Result<Json<ApiResponse<application::ImportRunView>>, ApiError> {
    let import_run = super::query_repository(&state)?
        .get_import_run(import_run_id)
        .await
        .map_err(ApiError::Query)?
        .ok_or(ApiError::NotFound("la importación no existe"))?;

    Ok(Json(ApiResponse {
        data: import_run,
        meta: None,
    }))
}

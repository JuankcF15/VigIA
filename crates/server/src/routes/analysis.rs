use application::{
    AnalysisError, AnalysisRequest, PersistedAnalysis, StorageError, execute_indicator_analysis,
};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::get,
};
use indicators::VigiaEngine;

use crate::{
    error::ApiError,
    response::{
        AnalysisRunsQuery, ApiResponse, CollectionMeta, PaginationQuery, validate_pagination,
    },
    state::AppState,
};

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/analysis-runs",
            get(list_analysis_runs).post(create_analysis_run),
        )
        .route(
            "/api/v1/analysis-runs/{analysis_run_id}",
            get(get_analysis_run),
        )
        .route(
            "/api/v1/analysis-runs/{analysis_run_id}/results",
            get(list_analysis_results),
        )
}

async fn list_analysis_runs(
    State(state): State<AppState>,
    Query(query): Query<AnalysisRunsQuery>,
) -> Result<Json<ApiResponse<Vec<application::AnalysisRunView>, CollectionMeta>>, ApiError> {
    let (offset, limit) =
        validate_pagination(query.offset, query.limit).map_err(ApiError::BadRequest)?;
    let page = super::query_repository(&state)?
        .list_analysis_runs(
            query.population_id,
            query.import_batch_id,
            offset as i64,
            limit as i64,
        )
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

async fn get_analysis_run(
    State(state): State<AppState>,
    Path(analysis_run_id): Path<i64>,
) -> Result<Json<ApiResponse<application::AnalysisRunView>>, ApiError> {
    let analysis_run = super::query_repository(&state)?
        .get_analysis_run(analysis_run_id)
        .await
        .map_err(ApiError::Query)?
        .ok_or(ApiError::NotFound("la ejecución de análisis no existe"))?;

    Ok(Json(ApiResponse {
        data: analysis_run,
        meta: None,
    }))
}

async fn list_analysis_results(
    State(state): State<AppState>,
    Path(analysis_run_id): Path<i64>,
    Query(query): Query<PaginationQuery>,
) -> Result<Json<ApiResponse<Vec<application::IndicatorResultView>, CollectionMeta>>, ApiError> {
    let (offset, limit) =
        validate_pagination(query.offset, query.limit).map_err(ApiError::BadRequest)?;
    let page = super::query_repository(&state)?
        .list_analysis_results(analysis_run_id, offset as i64, limit as i64)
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

async fn create_analysis_run(
    State(state): State<AppState>,
    Json(request): Json<AnalysisRequest>,
) -> Result<Json<ApiResponse<PersistedAnalysis>>, ApiError> {
    if matches!(&request.scope, application::AnalysisScope::Package) {
        return Err(ApiError::Analysis(AnalysisError::DataSource(
            StorageError::new("package scope is only available to the offline CLI"),
        )));
    }

    let repository = state.analysis_repository.as_ref().ok_or_else(|| {
        ApiError::Analysis(AnalysisError::DataSource(StorageError::new(
            "analysis persistence is not configured",
        )))
    })?;
    let data_source = state.analysis_data_source.as_ref().ok_or_else(|| {
        ApiError::Analysis(AnalysisError::DataSource(StorageError::new(
            "analysis data source is not configured",
        )))
    })?;

    let persisted = execute_indicator_analysis(
        &VigiaEngine,
        data_source.as_ref(),
        &request,
        repository.as_ref(),
    )
    .await
    .map_err(ApiError::Analysis)?;

    Ok(Json(ApiResponse {
        data: persisted,
        meta: None,
    }))
}

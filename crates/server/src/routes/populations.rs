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
        .route("/api/v1/populations", get(list_populations))
        .route("/api/v1/populations/{population_id}", get(get_population))
        .route(
            "/api/v1/populations/{population_id}/members",
            get(list_population_members),
        )
}

async fn list_populations(
    State(state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> Result<Json<ApiResponse<Vec<application::PopulationView>, CollectionMeta>>, ApiError> {
    let (offset, limit) =
        validate_pagination(query.offset, query.limit).map_err(ApiError::BadRequest)?;
    let page = super::query_repository(&state)?
        .list_populations(offset as i64, limit as i64)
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

async fn get_population(
    State(state): State<AppState>,
    Path(population_id): Path<i64>,
) -> Result<Json<ApiResponse<application::PopulationView>>, ApiError> {
    let population = super::query_repository(&state)?
        .get_population(population_id)
        .await
        .map_err(ApiError::Query)?
        .ok_or(ApiError::NotFound("la población no existe"))?;

    Ok(Json(ApiResponse {
        data: population,
        meta: None,
    }))
}

async fn list_population_members(
    State(state): State<AppState>,
    Path(population_id): Path<i64>,
    Query(query): Query<PaginationQuery>,
) -> Result<Json<ApiResponse<Vec<application::PopulationMemberView>, CollectionMeta>>, ApiError> {
    let (offset, limit) =
        validate_pagination(query.offset, query.limit).map_err(ApiError::BadRequest)?;
    let page = super::query_repository(&state)?
        .list_population_members(population_id, offset as i64, limit as i64)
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

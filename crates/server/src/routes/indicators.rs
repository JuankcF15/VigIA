use axum::{Json, Router, extract::State, routing::get};

use crate::{error::ApiError, response::ApiResponse, state::AppState};

pub(crate) fn router() -> Router<AppState> {
    Router::new().route("/api/v1/indicators", get(list_indicator_definitions))
}

async fn list_indicator_definitions(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<application::IndicatorDefinitionView>>>, ApiError> {
    let definitions = super::query_repository(&state)?
        .list_indicator_definitions()
        .await
        .map_err(ApiError::Query)?;

    Ok(Json(ApiResponse {
        data: definitions,
        meta: None,
    }))
}

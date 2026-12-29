use axum::{Json, Router, routing::get};

use crate::{
    response::{ApiResponse, HealthData},
    state::AppState,
};

pub(crate) fn router() -> Router<AppState> {
    Router::new().route("/health", get(health))
}

async fn health() -> Json<ApiResponse<HealthData>> {
    Json(ApiResponse {
        data: HealthData { status: "ok" },
        meta: None,
    })
}

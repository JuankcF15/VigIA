mod analysis;
mod health;
mod imports;
mod indicators;
mod populations;
mod processes;

use std::sync::Arc;

use application::QueryRepository;
use axum::{Router, middleware::from_fn};

use crate::{error::ApiError, middleware::request_logging, state::AppState};

pub fn router(state: AppState) -> Router {
    health::router()
        .merge(processes::router())
        .merge(populations::router())
        .merge(imports::router())
        .merge(analysis::router())
        .merge(indicators::router())
        .layer(from_fn(request_logging))
        .with_state(state)
}

pub(crate) fn query_repository(state: &AppState) -> Result<&Arc<dyn QueryRepository>, ApiError> {
    state.query_repository.as_ref().ok_or_else(|| {
        ApiError::Query(application::StorageError::new(
            "database query repository is not configured",
        ))
    })
}

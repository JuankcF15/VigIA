use std::time::Instant;

use axum::{extract::Request, middleware::Next, response::Response};
use tracing::{error, info, warn};

pub(crate) async fn request_logging(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let started_at = Instant::now();

    info!(%method, %uri, "http request started");

    let response = next.run(request).await;
    let status = response.status();
    let elapsed_ms = started_at.elapsed().as_millis();

    match status.as_u16() {
        500..=599 => error!(
            %method,
            %uri,
            %status,
            elapsed_ms,
            "http request failed"
        ),
        400..=499 => warn!(
            %method,
            %uri,
            %status,
            elapsed_ms,
            "http request rejected"
        ),
        _ => info!(
            %method,
            %uri,
            %status,
            elapsed_ms,
            "http request completed"
        ),
    }

    response
}

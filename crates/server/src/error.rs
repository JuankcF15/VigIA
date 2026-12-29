use application::{AnalysisError, StorageError};
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use infrastructure::secop_client::SocrataClientError;
use serde::Serialize;
use tracing::error;

#[derive(Debug)]
pub(crate) enum ApiError {
    BadRequest(&'static str),
    NotFound(&'static str),
    Upstream(SocrataClientError),
    Import(anyhow::Error),
    Persistence(StorageError),
    Analysis(AnalysisError),
    Query(StorageError),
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
            Self::Analysis(error) => {
                error!(error = %error, "indicator analysis failed");
                (
                    analysis_status(&error),
                    ErrorDetail {
                        code: "analysis_error",
                        message: "no fue posible ejecutar el análisis de indicadores",
                    },
                )
            }
            Self::Query(error) => {
                error!(error = %error, "database query failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorDetail {
                        code: "query_error",
                        message: "no fue posible consultar los datos persistidos",
                    },
                )
            }
        };

        (status, Json(ErrorEnvelope { error: detail })).into_response()
    }
}

fn analysis_status(error: &AnalysisError) -> StatusCode {
    match error {
        AnalysisError::DataSource(_) => StatusCode::NOT_FOUND,
        AnalysisError::EngineMismatch { .. } | AnalysisError::Evaluation(_) => {
            StatusCode::UNPROCESSABLE_ENTITY
        }
        AnalysisError::Persistence(_) | AnalysisError::Serialization(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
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

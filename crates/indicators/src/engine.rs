use thiserror::Error;

use crate::model::{EngineMetadata, EvaluationInput, IndicatorRun};

#[derive(Debug, Error)]
pub enum IndicatorEngineError {
    #[error("indicator engine input is invalid: {0}")]
    InvalidInput(String),
    #[error("indicator engine is unavailable: {0}")]
    Unavailable(String),
    #[error("indicator engine has not been implemented: {0}")]
    NotImplemented(String),
    #[error("indicator engine serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("indicator engine execution failed: {0}")]
    Execution(String),
}

pub trait IndicatorEngine {
    fn metadata(&self) -> EngineMetadata;

    fn evaluate(&self, input: &EvaluationInput<'_>) -> Result<IndicatorRun, IndicatorEngineError>;
}

mod engine;
mod model;
pub mod native;

#[cfg(feature = "cardinal")]
pub mod cardinal;

pub use engine::{IndicatorEngine, IndicatorEngineError};
pub use model::{
    EngineMetadata, EvaluationInput, EvidenceCitation, EvidenceKind, IndicatorResult, IndicatorRun,
    IndicatorSource, IndicatorStatus,
};

#[cfg(feature = "cardinal")]
pub use cardinal::{CARDINAL_ENGINE_ID, CARDINAL_ENGINE_VERSION, CardinalEngine};

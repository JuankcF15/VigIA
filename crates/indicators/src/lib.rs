mod engine;
mod model;
pub mod native;

#[cfg(feature = "cardinal")]
pub mod cardinal;

pub use engine::{IndicatorEngine, IndicatorEngineError};
pub use model::{
    EngineMetadata, EvaluationInput, EvidenceCitation, EvidenceKind, IndicatorDefinition,
    IndicatorResult, IndicatorRun, IndicatorSource, IndicatorStatus,
};
pub use native::{
    B002_INDICATOR_ID, R018_INDICATOR_ID, VIGIA_ENGINE_ID, VIGIA_ENGINE_VERSION, VigiaEngine,
    native_indicator_definitions,
};

#[cfg(feature = "cardinal")]
pub use cardinal::{CARDINAL_ENGINE_ID, CARDINAL_ENGINE_VERSION, CardinalEngine};

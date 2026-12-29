mod common;
mod indicators;
mod single_bidder;

use serde_json::json;

use crate::engine::{IndicatorEngine, IndicatorEngineError};
use crate::model::{EngineMetadata, EvaluationInput, IndicatorDefinition, IndicatorRun};

/// Identifier reserved for VigIA's native indicator engine.
pub const VIGIA_ENGINE_ID: &str = "vigia-native";
pub const VIGIA_ENGINE_VERSION: &str = "0.1.0";
pub const B002_INDICATOR_ID: &str = "B002";
pub const R018_INDICATOR_ID: &str = "R018";

pub fn native_indicator_definitions() -> Vec<IndicatorDefinition> {
    indicators::definitions()
}

#[derive(Debug, Clone, Default)]
pub struct VigiaEngine;

impl VigiaEngine {
    fn evaluate_release(release: &domain::OcdsRelease) -> Vec<crate::model::IndicatorResult> {
        let evidence = single_bidder::assess(release);
        indicators::evaluate(release, evidence.as_ref())
    }
}

impl IndicatorEngine for VigiaEngine {
    fn metadata(&self) -> EngineMetadata {
        EngineMetadata {
            id: VIGIA_ENGINE_ID.to_owned(),
            version: VIGIA_ENGINE_VERSION.to_owned(),
        }
    }

    fn evaluate(&self, input: &EvaluationInput<'_>) -> Result<IndicatorRun, IndicatorEngineError> {
        if input.releases.is_empty() {
            return Err(IndicatorEngineError::InvalidInput(
                "at least one OCDS release is required".to_owned(),
            ));
        }

        let results = input
            .releases
            .iter()
            .flat_map(Self::evaluate_release)
            .collect();

        Ok(IndicatorRun {
            engine: self.metadata(),
            population_id: input.population_id.map(str::to_owned),
            data_snapshot_hash: input.data_snapshot_hash.map(str::to_owned),
            results,
            metadata: json!({
                "output_semantics": "complete",
                "indicators": [B002_INDICATOR_ID, R018_INDICATOR_ID],
                "r018_definition": "competitive process with one distinct valid bidder"
            }),
        })
    }
}

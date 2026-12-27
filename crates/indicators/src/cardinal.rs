#![cfg(feature = "cardinal")]

use std::io::Cursor;

use ocdscardinal::{Indicators, Settings};
use serde_json::json;

use crate::engine::{IndicatorEngine, IndicatorEngineError};
use crate::model::{
    EngineMetadata, EvaluationInput, IndicatorResult, IndicatorRun, IndicatorStatus,
};

pub const CARDINAL_ENGINE_ID: &str = "ocdscardinal";
pub const CARDINAL_ENGINE_VERSION: &str = "0.0.9";

/// Thin adapter around Cardinal's public Rust API.
///
/// Cardinal is intentionally configured by the caller. This adapter does not
/// enable indicators, alter releases, or infer quality decisions.
#[derive(Debug, Clone, Default)]
pub struct CardinalEngine {
    settings: Settings,
}

impl CardinalEngine {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    fn jsonl(input: &EvaluationInput<'_>) -> Result<Vec<u8>, IndicatorEngineError> {
        if input.releases.is_empty() {
            return Err(IndicatorEngineError::InvalidInput(
                "at least one OCDS release is required".to_owned(),
            ));
        }

        let mut output = Vec::new();
        for (index, release) in input.releases.iter().enumerate() {
            if index > 0 {
                output.push(b'\n');
            }
            serde_json::to_writer(&mut output, release)?;
        }
        Ok(output)
    }
}

impl IndicatorEngine for CardinalEngine {
    fn metadata(&self) -> EngineMetadata {
        EngineMetadata {
            id: CARDINAL_ENGINE_ID.to_owned(),
            version: CARDINAL_ENGINE_VERSION.to_owned(),
        }
    }

    fn evaluate(&self, input: &EvaluationInput<'_>) -> Result<IndicatorRun, IndicatorEngineError> {
        let jsonl = Self::jsonl(input)?;
        let cardinal = Indicators::run(Cursor::new(jsonl), self.settings.clone(), &false)
            .map_err(|error| IndicatorEngineError::Execution(format!("{error:#}")))?;
        let metadata = json!({
            "output_semantics": "flagged_only",
            "cardinal_meta": serde_json::to_value(&cardinal.meta)?,
        });
        let engine = self.metadata();
        let formula_version = format!("{}-{}", engine.id, engine.version);
        let results = cardinal
            .results
            .into_iter()
            .flat_map(|(group, units)| {
                let unit_type = format!("{group:?}").to_lowercase();
                let formula_version = formula_version.clone();
                units.into_iter().flat_map(move |(unit_id, indicators)| {
                    let unit_type = unit_type.clone();
                    let formula_version = formula_version.clone();
                    indicators.into_iter().map(move |(indicator, value)| IndicatorResult {
                        indicator_id: format!("{indicator:?}"),
                        status: IndicatorStatus::Flagged,
                        unit_type: unit_type.clone(),
                        unit_id: unit_id.clone(),
                        value: Some(value),
                        formula_version: formula_version.clone(),
                        input_fields: json!({
                            "source": "ocds_release",
                            "engine_output": "cardinal"
                        }),
                        threshold: None,
                        comparison_group: None,
                        sources: Vec::new(),
                        evidence: Vec::new(),
                        limitations: vec![
                            "La salida de Cardinal es dispersa: la ausencia de un resultado no distingue todavía entre no marcada y no evaluable.".to_owned(),
                        ],
                    })
                })
            })
            .collect();

        Ok(IndicatorRun {
            engine,
            population_id: input.population_id.map(str::to_owned),
            data_snapshot_hash: input.data_snapshot_hash.map(str::to_owned),
            results,
            metadata,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{OcdsBuyer, OcdsRelease, OcdsTender};

    fn release() -> OcdsRelease {
        OcdsRelease {
            ocid: "ocds-test-1".to_owned(),
            id: "release-1".to_owned(),
            date: "2026-01-01T00:00:00Z".to_owned(),
            tag: vec!["tender".to_owned()],
            initiation_type: "tender".to_owned(),
            language: "es".to_owned(),
            parties: Vec::new(),
            buyer: OcdsBuyer {
                id: "CO-NIT-1".to_owned(),
                name: "Entidad".to_owned(),
            },
            tender: OcdsTender {
                id: "PROC-1".to_owned(),
                title: "Proceso".to_owned(),
                status: None,
                description: None,
                procuring_entity: OcdsBuyer {
                    id: "CO-NIT-1".to_owned(),
                    name: "Entidad".to_owned(),
                },
                items: Vec::new(),
                value: None,
                procurement_method: Some("open".to_owned()),
                procurement_method_details: None,
                procurement_method_rationale: None,
                main_procurement_category: None,
                tender_period: None,
                milestones: Vec::new(),
                tenderers: Vec::new(),
                number_of_tenderers: None,
                documents: Vec::new(),
            },
            planning: None,
            awards: Vec::new(),
            contracts: Vec::new(),
            bids: None,
        }
    }

    #[test]
    fn rejects_an_empty_input_before_calling_cardinal() {
        let engine = CardinalEngine::default();
        let input = EvaluationInput {
            releases: &[],
            population_id: None,
            data_snapshot_hash: None,
        };

        let error = engine
            .evaluate(&input)
            .expect_err("empty input should fail");
        assert!(error.to_string().contains("at least one OCDS release"));
    }

    #[test]
    fn accepts_a_release_without_enabling_indicator_logic() {
        let engine = CardinalEngine::default();
        let releases = [release()];
        let input = EvaluationInput {
            releases: &releases,
            population_id: Some("population-v1"),
            data_snapshot_hash: Some("sha256:test"),
        };

        let run = engine
            .evaluate(&input)
            .expect("Cardinal should accept valid OCDS input");
        assert_eq!(run.engine.id, CARDINAL_ENGINE_ID);
        assert_eq!(run.population_id.as_deref(), Some("population-v1"));
        assert!(run.results.is_empty());
    }
}

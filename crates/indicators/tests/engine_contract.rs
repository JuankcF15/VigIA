use indicators::{
    EngineMetadata, EvaluationInput, IndicatorEngine, IndicatorResult, IndicatorRun,
    IndicatorStatus,
};
use serde_json::json;

struct StubEngine;

impl IndicatorEngine for StubEngine {
    fn metadata(&self) -> EngineMetadata {
        EngineMetadata {
            id: "stub".to_owned(),
            version: "test".to_owned(),
        }
    }

    fn evaluate(
        &self,
        input: &EvaluationInput<'_>,
    ) -> Result<IndicatorRun, indicators::IndicatorEngineError> {
        Ok(IndicatorRun {
            engine: self.metadata(),
            population_id: input.population_id.map(str::to_owned),
            data_snapshot_hash: input.data_snapshot_hash.map(str::to_owned),
            results: vec![IndicatorResult {
                indicator_id: "R018".to_owned(),
                status: IndicatorStatus::NotEvaluable,
                unit_type: "ocid".to_owned(),
                unit_id: "CO1.REQ.TEST".to_owned(),
                value: None,
                formula_version: "1.0".to_owned(),
                input_fields: json!({"bids.details": "missing"}),
                threshold: None,
                comparison_group: None,
                sources: Vec::new(),
                evidence: Vec::new(),
                limitations: vec!["No hay ofertas individuales válidas".to_owned()],
            }],
            metadata: json!({"output_semantics": "complete"}),
        })
    }
}

#[test]
fn indicator_result_preserves_explainability_fields() {
    let release = domain::OcdsRelease {
        ocid: "ocds-test-1".to_owned(),
        id: "release-1".to_owned(),
        date: "2026-01-01T00:00:00Z".to_owned(),
        tag: vec!["tender".to_owned()],
        initiation_type: "tender".to_owned(),
        language: "es".to_owned(),
        parties: Vec::new(),
        buyer: domain::OcdsBuyer {
            id: "CO-NIT-1".to_owned(),
            name: "Entidad".to_owned(),
        },
        tender: domain::OcdsTender {
            id: "PROC-1".to_owned(),
            title: "Proceso".to_owned(),
            status: None,
            description: None,
            procuring_entity: domain::OcdsBuyer {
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
    };

    let input = EvaluationInput {
        releases: &[release],
        population_id: Some("licitaciones-publicas/2026-01"),
        data_snapshot_hash: Some("sha256:test"),
    };
    let run = StubEngine.evaluate(&input).expect("stub engine should run");
    let serialized = serde_json::to_value(&run.results[0]).expect("result should serialize");

    assert_eq!(serialized["indicator_id"], "R018");
    assert_eq!(serialized["status"], "not_evaluable");
    assert_eq!(serialized["unit_id"], "CO1.REQ.TEST");
    assert_eq!(serialized["input_fields"]["bids.details"], "missing");
    assert_eq!(
        run.population_id.as_deref(),
        Some("licitaciones-publicas/2026-01")
    );
}

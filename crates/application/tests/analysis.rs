use std::sync::Mutex;

use application::{
    AnalysisContext, AnalysisDataset, AnalysisRepository, AnalysisRequest, AnalysisScope,
    StaticAnalysisDataSource, StorageError, evaluate_and_persist_indicators,
    execute_indicator_analysis, register_native_indicator_definitions,
};
use async_trait::async_trait;
use domain::{OcdsBuyer, OcdsRelease, OcdsTender};
use indicators::{EvaluationInput, VigiaEngine};
use serde_json::{Value, json};

#[derive(Default)]
struct RecordingAnalysisRepository {
    calls: Mutex<Vec<String>>,
}

#[async_trait]
impl AnalysisRepository for RecordingAnalysisRepository {
    async fn upsert_indicator_definition(
        &self,
        indicator_id: &str,
        _version: &str,
        _name: &str,
        _origin: &str,
        _ocp_reference: Option<&str>,
        _priority: Option<&str>,
        _scope: &str,
        _unit: &str,
        _stage: &str,
        _formula: Option<&str>,
        _data_requirements: Value,
        _dependencies: Value,
        _status: &str,
    ) -> Result<(), StorageError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("definition:{indicator_id}"));
        Ok(())
    }

    async fn create_analysis_run(
        &self,
        _ocid: Option<&str>,
        _release_id: Option<&str>,
        engine: &str,
        _engine_version: Option<&str>,
        _status: &str,
        _parameters: Value,
        _import_run_id: Option<i64>,
        _import_batch_id: Option<i64>,
        _population_id: Option<i64>,
        _data_snapshot_hash: Option<&str>,
        _code_version: Option<&str>,
        _configuration_hash: Option<&str>,
    ) -> Result<i64, StorageError> {
        self.calls.lock().unwrap().push(format!("run:{engine}"));
        Ok(41)
    }

    async fn persist_indicator_result(
        &self,
        _analysis_run_id: i64,
        indicator_id: &str,
        _indicator_version: Option<&str>,
        status: &str,
        _unit_key: Option<&str>,
        _formula_version: Option<&str>,
        _source_process_id: Option<&str>,
        _source_contract_id: Option<&str>,
        _denominator: Option<f64>,
        _comparison_group: Value,
        _inputs: Value,
        _threshold: Value,
        _result: Value,
        _limitations: Value,
        _population_id: Option<i64>,
    ) -> Result<i64, StorageError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("result:{indicator_id}:{status}"));
        Ok(100)
    }

    async fn persist_evidence_citation(
        &self,
        _indicator_result_id: i64,
        _document_source: Option<&str>,
        _document_id: Option<&str>,
        _page_start: Option<i32>,
        _page_end: Option<i32>,
        _fragment: Option<&str>,
        _citation: Value,
    ) -> Result<(), StorageError> {
        self.calls.lock().unwrap().push("citation".to_owned());
        Ok(())
    }
}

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
            id: "P-1".to_owned(),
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

#[tokio::test]
async fn registers_the_native_indicator_definitions() {
    let repository = RecordingAnalysisRepository::default();

    register_native_indicator_definitions(&repository)
        .await
        .expect("definitions should be persisted");

    let calls = repository.calls.lock().unwrap();
    assert_eq!(calls.as_slice(), ["definition:B002", "definition:R018"]);
}

#[tokio::test]
async fn executes_the_application_analysis_use_case_from_a_dataset() {
    let repository = RecordingAnalysisRepository::default();
    let data_source = StaticAnalysisDataSource::new(AnalysisDataset {
        releases: vec![release()],
        population_id: Some(8),
        import_run_id: Some(7),
        import_batch_id: Some(9),
        data_snapshot_hash: Some("sha256:test".to_owned()),
    });
    let request = AnalysisRequest {
        scope: AnalysisScope::Package,
        engine_id: "vigia-native".to_owned(),
        indicators: None,
        parameters: json!({"source": "test"}),
        code_version: Some("test".to_owned()),
        configuration_hash: Some("sha256:config".to_owned()),
    };

    let persisted = execute_indicator_analysis(&VigiaEngine, &data_source, &request, &repository)
        .await
        .expect("analysis use case should persist the run");

    assert_eq!(persisted.evaluated_results, 2);
    let calls = repository.calls.lock().unwrap();
    assert_eq!(calls[0], "definition:B002");
    assert!(calls.iter().any(|call| call == "run:vigia-native"));
}

#[tokio::test]
async fn evaluates_and_persists_a_complete_indicator_run() {
    let releases = [release()];
    let input = EvaluationInput {
        releases: &releases,
        population_id: Some("population-v1"),
        data_snapshot_hash: Some("sha256:test"),
    };
    let repository = RecordingAnalysisRepository::default();
    let context = AnalysisContext {
        ocid: Some("ocds-test-1".to_owned()),
        release_id: Some("release-1".to_owned()),
        parameters: json!({"scope": "population-v1"}),
        import_run_id: Some(7),
        import_batch_id: Some(9),
        population_id: Some(8),
        code_version: Some("test".to_owned()),
        configuration_hash: Some("sha256:config".to_owned()),
    };

    let persisted = evaluate_and_persist_indicators(&VigiaEngine, &input, &context, &repository)
        .await
        .expect("indicator run should be persisted");

    assert_eq!(persisted.analysis_run_id, 41);
    assert_eq!(persisted.result_ids.len(), 2);
    assert_eq!(persisted.evaluated_results, 2);
    let calls = repository.calls.lock().unwrap();
    assert_eq!(calls[0], "run:vigia-native");
    assert_eq!(calls.len(), 3);
    assert!(calls.iter().any(|call| call.starts_with("result:B002:")));
    assert!(calls.iter().any(|call| call.starts_with("result:R018:")));
}

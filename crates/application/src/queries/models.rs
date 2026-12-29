use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct QueryPage<T> {
    pub items: Vec<T>,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PopulationView {
    pub id: i64,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub criteria: Value,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub manifest_hash: Option<String>,
    pub metadata: Value,
    pub created_at: String,
    pub member_count: i64,
    pub imported_member_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PopulationMemberView {
    pub population_id: i64,
    pub source: String,
    pub process_id: String,
    pub inclusion_status: String,
    pub modality_raw: Option<String>,
    pub modality_normalized: Option<String>,
    pub subtype: Option<String>,
    pub publication_date: Option<String>,
    pub quality_status: Option<String>,
    pub import_status: String,
    pub reason: Option<String>,
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportBatchView {
    pub id: i64,
    pub source: String,
    pub population_id: Option<i64>,
    pub command: String,
    pub status: String,
    pub requested_at: String,
    pub completed_at: Option<String>,
    pub data_snapshot_hash: Option<String>,
    pub code_version: Option<String>,
    pub configuration_hash: Option<String>,
    pub metadata: Value,
    pub import_run_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportRunView {
    pub id: i64,
    pub source: String,
    pub requested_process_id: Option<String>,
    pub import_batch_id: Option<i64>,
    pub status: String,
    pub requested_at: String,
    pub completed_at: Option<String>,
    pub error_message: Option<String>,
    pub process_count: i64,
    pub release_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AnalysisRunView {
    pub id: i64,
    pub source: String,
    pub ocid: Option<String>,
    pub release_id: Option<String>,
    pub engine: String,
    pub engine_version: Option<String>,
    pub status: String,
    pub parameters: Value,
    pub import_run_id: Option<i64>,
    pub import_batch_id: Option<i64>,
    pub population_id: Option<i64>,
    pub data_snapshot_hash: Option<String>,
    pub code_version: Option<String>,
    pub configuration_hash: Option<String>,
    pub created_at: String,
    pub result_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct IndicatorDefinitionView {
    pub indicator_id: String,
    pub version: String,
    pub name: String,
    pub origin: String,
    pub ocp_reference: Option<String>,
    pub priority: Option<String>,
    pub scope: String,
    pub unit: String,
    pub stage: String,
    pub formula: Option<String>,
    pub data_requirements: Value,
    pub dependencies: Value,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct IndicatorResultView {
    pub id: i64,
    pub analysis_run_id: i64,
    pub indicator_id: String,
    pub indicator_version: Option<String>,
    pub status: String,
    pub result: Value,
    pub population_id: Option<i64>,
    pub source_process_id: Option<String>,
    pub source_contract_id: Option<String>,
    pub unit_key: Option<String>,
    pub formula_version: Option<String>,
    pub denominator: Option<f64>,
    pub comparison_group: Value,
    pub inputs: Value,
    pub threshold: Value,
    pub limitations: Value,
    pub evidence: Value,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessReleaseView {
    pub process_id: String,
    pub import_run_id: i64,
    pub ocid: Option<String>,
    pub release_id: String,
    pub payload: Value,
}

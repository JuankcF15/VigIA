use serde::{Deserialize, Serialize};
use serde_json::Value;

use domain::OcdsRelease;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IndicatorStatus {
    Flagged,
    NotFlagged,
    NotEvaluable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    Structured,
    Document,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndicatorSource {
    pub dataset: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retrieved_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidenceCitation {
    pub kind: EvidenceKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_start: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_end: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EngineMetadata {
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IndicatorResult {
    pub indicator_id: String,
    pub status: IndicatorStatus,
    pub unit_type: String,
    pub unit_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    pub formula_version: String,
    pub input_fields: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comparison_group: Option<Value>,
    pub sources: Vec<IndicatorSource>,
    pub evidence: Vec<EvidenceCitation>,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IndicatorRun {
    pub engine: EngineMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub population_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_snapshot_hash: Option<String>,
    pub results: Vec<IndicatorResult>,
    pub metadata: Value,
}

pub struct EvaluationInput<'a> {
    pub releases: &'a [OcdsRelease],
    pub population_id: Option<&'a str>,
    pub data_snapshot_hash: Option<&'a str>,
}

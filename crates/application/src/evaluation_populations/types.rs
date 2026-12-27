use serde::{Deserialize, Serialize};
use serde_json::Value;

fn default_inclusion_status() -> String {
    "included".to_owned()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationPopulationMember {
    pub process_id: String,
    #[serde(default = "default_inclusion_status")]
    pub inclusion_status: String,
    #[serde(default)]
    pub modality_raw: Option<String>,
    #[serde(default, alias = "modality_group")]
    pub modality_normalized: Option<String>,
    #[serde(default, alias = "contract_subtype")]
    pub subtype: Option<String>,
    #[serde(default)]
    pub contract_type: Option<String>,
    #[serde(default)]
    pub entity: Option<String>,
    #[serde(default)]
    pub nit_entity: Option<String>,
    #[serde(default, alias = "status")]
    pub status: Option<String>,
    #[serde(default)]
    pub phase: Option<String>,
    #[serde(default)]
    pub adjudicated: Option<String>,
    #[serde(default)]
    pub publication_date: Option<String>,
    #[serde(default)]
    pub metadata: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopulationManifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub criteria: Value,
    #[serde(default)]
    pub population_definition: Option<Value>,
    #[serde(default)]
    pub summary: Option<Value>,
    #[serde(default)]
    pub valid_from: Option<String>,
    #[serde(default)]
    pub valid_to: Option<String>,
    #[serde(default)]
    pub metadata: Value,
    pub members: Vec<EvaluationPopulationMember>,
}

impl PopulationManifest {
    pub fn effective_criteria(&self) -> Value {
        if !self.criteria.is_null() {
            return self.criteria.clone();
        }

        serde_json::json!({
            "population_definition": self.population_definition,
            "summary": self.summary,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PopulationImportStatus {
    Pending,
    Imported,
    Partial,
    Failed,
    Rejected,
}

impl PopulationImportStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Imported => "imported",
            Self::Partial => "partial",
            Self::Failed => "failed",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PopulationMemberImportReceipt {
    pub process_id: String,
    pub status: PopulationImportStatus,
    pub import_id: Option<i64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PopulationImportReceipt {
    pub population_id: i64,
    pub total_members: usize,
    pub imported_members: usize,
    pub partial_members: usize,
    pub failed_members: usize,
    pub rejected_members: usize,
    pub statuses: Vec<PopulationMemberImportReceipt>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegisteredEvaluationPopulation {
    pub population_id: i64,
    pub manifest_hash: String,
}

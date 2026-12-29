use serde::{Deserialize, Serialize};

pub use domain::{
    EvaluationPopulation as PopulationManifest, PopulationMember as EvaluationPopulationMember,
};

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
    pub import_batch_id: i64,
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

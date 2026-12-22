use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityDisposition {
    Accepted,
    Flagged,
    Rejected,
    Quarantined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QualitySeverity {
    Info,
    Warning,
    Error,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QualityIssue {
    pub code: String,
    pub severity: QualitySeverity,
    pub field: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QualityRecord {
    pub dataset_id: String,
    pub row_index: usize,
    pub disposition: QualityDisposition,
    pub record: Value,
    pub issues: Vec<QualityIssue>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QualityReport {
    pub dataset_id: String,
    pub scanned_rows: usize,
    pub accepted_rows: usize,
    pub flagged_rows: usize,
    pub rejected_rows: usize,
    pub quarantined_rows: usize,
    pub issues: Vec<QualityIssue>,
    /// Only non-accepted records are retained here to keep the report bounded.
    pub records: Vec<QualityRecord>,
}

impl QualityReport {
    pub fn new(dataset_id: impl Into<String>) -> Self {
        Self {
            dataset_id: dataset_id.into(),
            scanned_rows: 0,
            accepted_rows: 0,
            flagged_rows: 0,
            rejected_rows: 0,
            quarantined_rows: 0,
            issues: Vec::new(),
            records: Vec::new(),
        }
    }

    pub fn record<T: Serialize>(
        &mut self,
        row_index: usize,
        disposition: QualityDisposition,
        value: &T,
        issues: Vec<QualityIssue>,
    ) {
        self.scanned_rows += 1;
        match disposition {
            QualityDisposition::Accepted => self.accepted_rows += 1,
            QualityDisposition::Flagged => self.flagged_rows += 1,
            QualityDisposition::Rejected => self.rejected_rows += 1,
            QualityDisposition::Quarantined => self.quarantined_rows += 1,
        }
        self.issues.extend(issues.iter().cloned());
        if disposition != QualityDisposition::Accepted {
            self.records.push(QualityRecord {
                dataset_id: self.dataset_id.clone(),
                row_index,
                disposition,
                record: serde_json::to_value(value).unwrap_or(Value::Null),
                issues,
            });
        }
    }
}

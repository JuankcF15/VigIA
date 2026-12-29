use domain::OcdsRelease;
use serde_json::Value;

use crate::model::{IndicatorResult, IndicatorSource, IndicatorStatus};

pub(super) const FORMULA_VERSION: &str = "vigia-native-0.1.0";

pub(super) fn source(release: &OcdsRelease) -> IndicatorSource {
    IndicatorSource {
        dataset: "ocds_release".to_owned(),
        record_id: Some(release.ocid.clone()),
        url: None,
        retrieved_at: None,
    }
}

pub(super) fn result_base(
    release: &OcdsRelease,
    indicator_id: &str,
    status: IndicatorStatus,
    value: Option<f64>,
    input_fields: Value,
    threshold: Option<Value>,
    limitations: Vec<String>,
) -> IndicatorResult {
    IndicatorResult {
        indicator_id: indicator_id.to_owned(),
        status,
        unit_type: "process".to_owned(),
        unit_id: release.ocid.clone(),
        value,
        formula_version: FORMULA_VERSION.to_owned(),
        input_fields,
        threshold,
        comparison_group: None,
        sources: vec![source(release)],
        evidence: Vec::new(),
        limitations,
    }
}

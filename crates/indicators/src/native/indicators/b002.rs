use serde_json::json;

use super::super::single_bidder::BidderEvidence;
use super::super::{VIGIA_ENGINE_VERSION, common};
use crate::model::{IndicatorDefinition, IndicatorResult, IndicatorStatus};
use domain::OcdsRelease;

pub const INDICATOR_ID: &str = "B002";

pub(super) fn definition() -> IndicatorDefinition {
    IndicatorDefinition {
        indicator_id: INDICATOR_ID.to_owned(),
        version: VIGIA_ENGINE_VERSION.to_owned(),
        name: "Número de ofertas válidas".to_owned(),
        origin: "secop_vigia_extension".to_owned(),
        ocp_reference: None,
        priority: Some("P1".to_owned()),
        scope: "process".to_owned(),
        unit: "process".to_owned(),
        stage: "tender".to_owned(),
        formula: Some("count(valid bids)".to_owned()),
        data_requirements: json!(["bids.details", "bids.details.tenderers"]),
        dependencies: json!([]),
        status: "active".to_owned(),
    }
}

pub(super) fn evaluate(
    release: &OcdsRelease,
    evidence: Option<&BidderEvidence>,
) -> IndicatorResult {
    match evidence {
        Some(evidence) => common::result_base(
            release,
            INDICATOR_ID,
            IndicatorStatus::NotFlagged,
            Some(evidence.valid_bid_count as f64),
            json!({
                "bids.valid": evidence.valid_bid_count,
                "bids.distinct_tenderers": evidence.bidder_ids.len()
            }),
            None,
            Vec::new(),
        ),
        None => common::result_base(
            release,
            INDICATOR_ID,
            IndicatorStatus::NotEvaluable,
            None,
            json!({
                "bids.valid": null,
                "bids.distinct_tenderers": null
            }),
            None,
            vec!["No hay ofertas individuales válidas".to_owned()],
        ),
    }
}

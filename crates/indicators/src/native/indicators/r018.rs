use serde_json::json;

use super::super::single_bidder::BidderEvidence;
use super::super::{VIGIA_ENGINE_VERSION, common};
use crate::model::{IndicatorDefinition, IndicatorResult, IndicatorStatus};
use domain::OcdsRelease;

pub const INDICATOR_ID: &str = "R018";

pub(super) fn definition() -> IndicatorDefinition {
    IndicatorDefinition {
        indicator_id: INDICATOR_ID.to_owned(),
        version: VIGIA_ENGINE_VERSION.to_owned(),
        name: "Proceso competitivo con un solo oferente".to_owned(),
        origin: "ocp_derived".to_owned(),
        ocp_reference: Some("R018".to_owned()),
        priority: Some("P1".to_owned()),
        scope: "process".to_owned(),
        unit: "process".to_owned(),
        stage: "tender".to_owned(),
        formula: Some("competitive procurement and distinct valid bidders = 1".to_owned()),
        data_requirements: json!([
            "tender.procurementMethod",
            "bids.details",
            "bids.details.tenderers"
        ]),
        dependencies: json!(["B002"]),
        status: "active".to_owned(),
    }
}

pub(super) fn evaluate(
    release: &OcdsRelease,
    evidence: Option<&BidderEvidence>,
) -> IndicatorResult {
    match evidence {
        None => common::result_base(
            release,
            INDICATOR_ID,
            IndicatorStatus::NotEvaluable,
            None,
            json!({
                "tender.procurementMethod": release.tender.procurement_method.as_deref(),
                "bids.distinct_tenderers": null
            }),
            Some(json!({ "distinct_valid_bidders": 1 })),
            vec!["No hay ofertas individuales válidas".to_owned()],
        ),
        Some(evidence) if !is_competitive(release.tender.procurement_method.as_deref()) => {
            common::result_base(
                release,
                INDICATOR_ID,
                IndicatorStatus::NotEvaluable,
                None,
                json!({
                    "tender.procurementMethod": release.tender.procurement_method.as_deref(),
                    "bids.distinct_tenderers": evidence.bidder_ids.len()
                }),
                Some(json!({ "distinct_valid_bidders": 1 })),
                vec!["El método de contratación no es competitivo".to_owned()],
            )
        }
        Some(evidence) => {
            let bidder_count = evidence.bidder_ids.len();
            let status = if bidder_count == 1 {
                IndicatorStatus::Flagged
            } else {
                IndicatorStatus::NotFlagged
            };
            common::result_base(
                release,
                INDICATOR_ID,
                status,
                Some(bidder_count as f64),
                json!({
                    "tender.procurementMethod": release.tender.procurement_method,
                    "bids.valid": evidence.valid_bid_count,
                    "bids.distinct_tenderers": bidder_count
                }),
                Some(json!({ "distinct_valid_bidders": 1 })),
                Vec::new(),
            )
        }
    }
}

fn is_competitive(method: Option<&str>) -> bool {
    matches!(
        method.map(str::trim).map(|method| method.to_ascii_lowercase()),
        Some(method) if matches!(method.as_str(), "open" | "selective")
    )
}

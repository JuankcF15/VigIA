mod b002;
mod r018;

use domain::OcdsRelease;

use super::single_bidder::BidderEvidence;
use crate::model::{IndicatorDefinition, IndicatorResult};

pub(super) fn definitions() -> Vec<IndicatorDefinition> {
    vec![b002::definition(), r018::definition()]
}

pub(super) fn evaluate(
    release: &OcdsRelease,
    evidence: Option<&BidderEvidence>,
) -> Vec<IndicatorResult> {
    vec![
        b002::evaluate(release, evidence),
        r018::evaluate(release, evidence),
    ]
}

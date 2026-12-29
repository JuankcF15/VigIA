use std::collections::HashSet;

use domain::OcdsRelease;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BidderEvidence {
    pub valid_bid_count: usize,
    pub bidder_ids: Vec<String>,
}

pub(super) fn assess(release: &OcdsRelease) -> Option<BidderEvidence> {
    let bids = release.bids.as_ref()?;
    let mut bidder_ids = HashSet::new();
    let mut valid_bid_count = 0;

    for bid in &bids.details {
        if bid.id.trim().is_empty() {
            continue;
        }
        let ids = bid
            .tenderers
            .iter()
            .map(|tenderer| tenderer.id.trim())
            .filter(|id| !id.is_empty())
            .collect::<Vec<_>>();
        if ids.is_empty() {
            continue;
        }
        valid_bid_count += 1;
        bidder_ids.extend(ids.into_iter().map(str::to_owned));
    }

    if bidder_ids.is_empty() {
        return None;
    }

    let mut bidder_ids = bidder_ids.into_iter().collect::<Vec<_>>();
    bidder_ids.sort();
    Some(BidderEvidence {
        valid_bid_count,
        bidder_ids,
    })
}

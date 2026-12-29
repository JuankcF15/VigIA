use domain::{OcdsBid, OcdsBids, OcdsBuyer, OcdsRelease, OcdsSupplier, OcdsTender};
use indicators::{EvaluationInput, IndicatorEngine, IndicatorStatus, VigiaEngine};

fn release(method: Option<&str>, bids: Option<Vec<OcdsBid>>) -> OcdsRelease {
    OcdsRelease {
        ocid: "ocds-test-P-1".to_owned(),
        id: "release-P-1".to_owned(),
        date: "2026-01-01T00:00:00Z".to_owned(),
        tag: vec!["tender".to_owned()],
        initiation_type: "tender".to_owned(),
        language: "es".to_owned(),
        parties: Vec::new(),
        buyer: OcdsBuyer {
            id: "CO-NIT-1".to_owned(),
            name: "Entidad".to_owned(),
        },
        tender: OcdsTender {
            id: "P-1".to_owned(),
            title: "Proceso".to_owned(),
            status: Some("active".to_owned()),
            description: None,
            procuring_entity: OcdsBuyer {
                id: "CO-NIT-1".to_owned(),
                name: "Entidad".to_owned(),
            },
            items: Vec::new(),
            value: None,
            procurement_method: method.map(str::to_owned),
            procurement_method_details: None,
            procurement_method_rationale: None,
            main_procurement_category: None,
            tender_period: None,
            milestones: Vec::new(),
            tenderers: Vec::new(),
            number_of_tenderers: None,
            documents: Vec::new(),
        },
        planning: None,
        awards: Vec::new(),
        contracts: Vec::new(),
        bids: bids.map(|details| OcdsBids {
            details,
            statistics: Vec::new(),
        }),
    }
}

fn bid(id: &str, supplier: &str) -> OcdsBid {
    OcdsBid {
        id: id.to_owned(),
        submission_type: Some("bid".to_owned()),
        date: Some("2026-01-10T00:00:00Z".to_owned()),
        tenderers: vec![OcdsSupplier {
            id: supplier.to_owned(),
        }],
        value: None,
    }
}

fn evaluate(release: OcdsRelease) -> indicators::IndicatorRun {
    let releases = [release];
    VigiaEngine
        .evaluate(&EvaluationInput {
            releases: &releases,
            population_id: Some("licitaciones-2026"),
            data_snapshot_hash: Some("sha256:test"),
        })
        .expect("native engine should evaluate the fixture")
}

#[test]
fn flags_r018_when_one_valid_bidder_is_found_in_a_competitive_process() {
    let run = evaluate(release(Some("open"), Some(vec![bid("B-1", "SUP-1")])));

    let b002 = run
        .results
        .iter()
        .find(|result| result.indicator_id == "B002")
        .expect("B002 result should exist");
    let r018 = run
        .results
        .iter()
        .find(|result| result.indicator_id == "R018")
        .expect("R018 result should exist");

    assert_eq!(b002.status, IndicatorStatus::NotFlagged);
    assert_eq!(b002.value, Some(1.0));
    assert_eq!(r018.status, IndicatorStatus::Flagged);
    assert_eq!(r018.value, Some(1.0));
    assert_eq!(r018.unit_type, "process");
    assert_eq!(r018.unit_id, "ocds-test-P-1");
    assert_eq!(run.population_id.as_deref(), Some("licitaciones-2026"));
}

#[test]
fn counts_valid_offers_and_uses_distinct_bidders_for_r018() {
    let run = evaluate(release(
        Some("selective"),
        Some(vec![
            bid("B-1", "SUP-1"),
            bid("B-2", "SUP-1"),
            bid("B-3", "SUP-2"),
        ]),
    ));

    let b002 = run
        .results
        .iter()
        .find(|result| result.indicator_id == "B002")
        .unwrap();
    let r018 = run
        .results
        .iter()
        .find(|result| result.indicator_id == "R018")
        .unwrap();

    assert_eq!(b002.value, Some(3.0));
    assert_eq!(r018.status, IndicatorStatus::NotFlagged);
    assert_eq!(r018.value, Some(2.0));
}

#[test]
fn leaves_r018_not_evaluable_for_noncompetitive_methods() {
    let run = evaluate(release(Some("direct"), Some(vec![bid("B-1", "SUP-1")])));
    let r018 = run
        .results
        .iter()
        .find(|result| result.indicator_id == "R018")
        .unwrap();

    assert_eq!(r018.status, IndicatorStatus::NotEvaluable);
    assert_eq!(r018.value, None);
    assert!(
        r018.limitations
            .iter()
            .any(|limitation| limitation.contains("competitivo"))
    );
}

#[test]
fn marks_b002_and_r018_not_evaluable_without_valid_bids() {
    let run = evaluate(release(Some("open"), None));

    assert!(run.results.iter().all(|result| {
        result.status == IndicatorStatus::NotEvaluable && result.value.is_none()
    }));
    assert_eq!(run.results.len(), 2);
}

#[test]
fn rejects_an_empty_evaluation_input() {
    let error = VigiaEngine
        .evaluate(&EvaluationInput {
            releases: &[],
            population_id: None,
            data_snapshot_hash: None,
        })
        .expect_err("empty input should be rejected");

    assert!(error.to_string().contains("at least one OCDS release"));
}

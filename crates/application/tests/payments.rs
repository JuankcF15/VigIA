use application::{ProcessRelations, QualityEngine, adapt_process_with_relations};
use domain::{RawSecopContract, RawSecopPayment, RawSecopProcess};
use serde_json::json;

fn process() -> RawSecopProcess {
    serde_json::from_value(json!({
        "id_del_proceso": "P-PAYMENTS",
        "entidad": "Entidad pagadora",
        "nit_entidad": "900498879",
        "nombre_del_procedimiento": "Contrato con pagos",
        "fecha_de_publicacion_del": "2026-01-01",
        "id_adjudicacion": "AWARD-1"
    }))
    .expect("process should be valid")
}

fn contract() -> RawSecopContract {
    RawSecopContract {
        id_contrato: Some("CO1.PCCNTR.1".to_owned()),
        proceso_de_compra: Some("P-PAYMENTS".to_owned()),
        proveedor_adjudicado: Some("Proveedor de prueba".to_owned()),
        documento_proveedor: Some("1024568817".to_owned()),
        valor_del_contrato: Some(100_000_000.0),
        valor_pagado: Some(69_016_710.0),
        ultima_actualizacion: Some("2026-01-29T12:33:57.413".to_owned()),
        ..Default::default()
    }
}

fn payment(status: &str, id: &str, date: Option<&str>) -> RawSecopPayment {
    RawSecopPayment {
        id_del_contrato: Some("CO1.PCCNTR.1".to_owned()),
        id_de_pago: Some(id.to_owned()),
        numero_de_factura: Some("FACT-1".to_owned()),
        fecha_de_emision: Some("2026-03-01T00:00:00.000".to_owned()),
        fecha_real_de_pago: date.map(str::to_owned),
        valor_a_pagar: Some(5_473_000.0),
        estado: Some(status.to_owned()),
        nit_entidad: Some("900498879".to_owned()),
        nombre_entidad: Some("Entidad pagadora".to_owned()),
        documento_proveedor: Some("1024568817".to_owned()),
        nombre_proveedor: Some("Astrid Carolina Rozo Campos".to_owned()),
        ..Default::default()
    }
}

#[test]
fn maps_only_effective_paid_payments_and_deduplicates_stable_ids() {
    let release = adapt_process_with_relations(
        &process(),
        &ProcessRelations {
            contracts: vec![contract()],
            payments: vec![
                payment("Pagado", "2", Some("2026-03-06T06:40:24")),
                payment("Pagado", "2", Some("2026-03-06T06:40:24")),
                payment("Aprobado", "3", Some("2026-03-07")),
                payment("Pagado", "4", None),
            ],
            ..Default::default()
        },
    )
    .expect("relations should be adapted");

    let implementation = release.contracts[0]
        .implementation
        .as_ref()
        .expect("paid payment should create implementation");
    assert_eq!(implementation.transactions.len(), 1);
    let transaction = &implementation.transactions[0];
    assert_eq!(transaction.id, "2");
    assert_eq!(transaction.date.as_deref(), Some("2026-03-06T06:40:24Z"));
    assert_eq!(transaction.value.amount, 5_473_000.0);
    assert_eq!(transaction.value.currency, "COP");
    assert_eq!(transaction.payer.as_ref().unwrap().id, "CO-NIT-900498879");
    assert_eq!(
        transaction.payee.as_ref().unwrap().id,
        "CO-PROVIDER-1024568817"
    );
    assert_eq!(
        transaction.source.as_deref(),
        Some("https://www.datos.gov.co/resource/uymx-8p3j")
    );
    assert!(
        serde_json::to_value(&release).unwrap()["contracts"][0]["implementation"]
            .get("transactions")
            .is_some()
    );
}

#[test]
fn flags_unknown_payment_status_without_publishing_it_as_a_transaction() {
    let relations = ProcessRelations {
        contracts: vec![contract()],
        payments: vec![payment("Estado no documentado", "9", Some("2026-03-08"))],
        ..Default::default()
    };
    let release =
        adapt_process_with_relations(&process(), &relations).expect("relations should be adapted");
    assert!(release.contracts[0].implementation.is_none());

    let report = QualityEngine::assess_all(&[process()], &relations)
        .into_iter()
        .find(|report| report.dataset_id == "secop-payments")
        .expect("payment quality report should exist");
    assert!(
        report
            .issues
            .iter()
            .any(|issue| { issue.code == "PAYMENT_STATUS_UNKNOWN" })
    );
}

#[test]
fn omits_implementation_when_contract_has_no_execution_documents_or_payments() {
    let release = adapt_process_with_relations(
        &process(),
        &ProcessRelations {
            contracts: vec![RawSecopContract {
                valor_pagado: None,
                ..contract()
            }],
            ..Default::default()
        },
    )
    .expect("relations should be adapted");

    assert!(release.contracts[0].implementation.is_none());
    assert_eq!(release.tag, vec!["tender", "award", "contract"]);
}

#[test]
fn creates_a_flagged_synthetic_summary_when_only_contract_paid_total_exists() {
    let relations = ProcessRelations {
        contracts: vec![contract()],
        ..Default::default()
    };
    let release =
        adapt_process_with_relations(&process(), &relations).expect("relations should be adapted");
    let transaction = &release.contracts[0]
        .implementation
        .as_ref()
        .expect("summary should create implementation")
        .transactions[0];

    assert_eq!(transaction.id, "secop-summary-paid-CO1.PCCNTR.1");
    assert_eq!(transaction.value.amount, 69_016_710.0);
    assert_eq!(
        transaction.date.as_deref(),
        Some("2026-01-29T12:33:57.413Z")
    );
    assert_eq!(
        transaction.source.as_deref(),
        Some("https://www.datos.gov.co/resource/jbjy-vk9h")
    );

    let report = QualityEngine::assess_all(&[process()], &relations)
        .into_iter()
        .find(|report| report.dataset_id == "secop-payments")
        .expect("payment quality report should exist");
    assert!(
        report
            .issues
            .iter()
            .any(|issue| { issue.code == "PAYMENT_SUMMARY_SYNTHETIC" })
    );
}

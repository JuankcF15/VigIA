use secop_application::ProcessRelations;
use secop_application::quality::{QualityDisposition, QualityEngine, QualitySeverity};
use secop_domain::{
    RawSecopBid, RawSecopContract, RawSecopExecution, RawSecopPaa, RawSecopProcess,
};

fn process(id: &str) -> RawSecopProcess {
    RawSecopProcess {
        id_del_proceso: Some(id.to_owned()),
        id_del_portafolio: Some(format!("PORT-{id}")),
        entidad: Some("Entidad".to_owned()),
        nit_entidad: Some("900123456".to_owned()),
        nombre_del_procedimiento: Some("Compra".to_owned()),
        fecha_de_publicacion_del: Some("2025-01-15T12:00:00".to_owned()),
        ..Default::default()
    }
}

#[test]
fn reports_required_process_fields_and_invalid_dates() {
    let mut invalid_id = process("P-1");
    invalid_id.id_del_proceso = None;
    let mut invalid_date = process("P-2");
    invalid_date.fecha_de_publicacion_del = Some("15 de enero".to_owned());

    let report = QualityEngine::assess_processes(&[invalid_id, invalid_date]);

    assert_eq!(report.scanned_rows, 2);
    assert_eq!(report.rejected_rows, 2);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "PROCESS_ID_MISSING")
    );
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "PROCESS_DATE_INVALID")
    );
    assert!(
        report
            .records
            .iter()
            .all(|record| { record.disposition == QualityDisposition::Rejected })
    );
}

#[test]
fn quarantines_duplicate_and_unusable_bids() {
    let rows = vec![
        RawSecopBid {
            id_del_proceso_de_compra: Some("P-1".to_owned()),
            identificador_de_la_oferta: Some("B-1".to_owned()),
            valor_de_la_oferta: Some(100.0),
            nombre_proveedor: Some("Proveedor".to_owned()),
            ..Default::default()
        },
        RawSecopBid {
            id_del_proceso_de_compra: Some("P-1".to_owned()),
            identificador_de_la_oferta: Some("B-1".to_owned()),
            valor_de_la_oferta: Some(110.0),
            nombre_proveedor: Some("Proveedor".to_owned()),
            ..Default::default()
        },
        RawSecopBid {
            id_del_proceso_de_compra: Some("P-1".to_owned()),
            identificador_de_la_oferta: Some("B-2".to_owned()),
            valor_de_la_oferta: Some(120.0),
            nombre_proveedor: Some("CONFIDENCIAL".to_owned()),
            ..Default::default()
        },
    ];

    let report = QualityEngine::assess_bids(&rows, &[process("P-1")]);

    assert_eq!(report.accepted_rows, 1);
    assert_eq!(report.quarantined_rows, 2);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "BID_DUPLICATE")
    );
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "BID_PROVIDER_INVALID")
    );
}

#[test]
fn quarantines_contract_without_traceable_award_and_checks_relations() {
    let processes = vec![process("P-1")];
    let contracts = vec![RawSecopContract {
        id_contrato: Some("C-1".to_owned()),
        proceso_de_compra: Some("P-1".to_owned()),
        proveedor_adjudicado: Some("Proveedor".to_owned()),
        documento_proveedor: Some("900000001".to_owned()),
        valor_del_contrato: Some(100.0),
        ..Default::default()
    }];
    let executions = vec![RawSecopExecution {
        identificadorcontrato: Some("C-NOT-FOUND".to_owned()),
        ..Default::default()
    }];

    let reports = QualityEngine::assess_all(
        &processes,
        &ProcessRelations {
            contracts,
            executions,
            ..Default::default()
        },
    );

    let contract_report = reports
        .iter()
        .find(|report| report.dataset_id == "secop-contracts")
        .expect("contract report");
    assert_eq!(contract_report.quarantined_rows, 1);
    assert!(
        contract_report
            .issues
            .iter()
            .any(|issue| issue.code == "CONTRACT_AWARD_UNRESOLVED")
    );

    let relation_report = reports
        .iter()
        .find(|report| report.dataset_id == "secop-relations")
        .expect("relation report");
    assert!(
        relation_report
            .issues
            .iter()
            .any(|issue| issue.code == "EXECUTION_CONTRACT_UNRESOLVED")
    );
}

#[test]
fn distinguishes_exact_month_only_and_invalid_paa_dates() {
    let paa = vec![
        RawSecopPaa {
            identificador_unico: Some("PAA-1".to_owned()),
            fecha_esperada_de_inicio: Some("2025-09-15".to_owned()),
            ..Default::default()
        },
        RawSecopPaa {
            identificador_unico: Some("PAA-2".to_owned()),
            fecha_esperada_de_inicio: Some("Septiembre".to_owned()),
            ..Default::default()
        },
        RawSecopPaa {
            identificador_unico: Some("PAA-3".to_owned()),
            fecha_esperada_de_inicio: Some("2025-99-99".to_owned()),
            ..Default::default()
        },
    ];

    let report = QualityEngine::assess_paa(&paa);

    assert_eq!(report.accepted_rows, 1);
    assert_eq!(report.flagged_rows, 1);
    assert_eq!(report.quarantined_rows, 1);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "PAA_DATE_MONTH_ONLY"
                && issue.severity == QualitySeverity::Warning)
    );
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "PAA_DATE_INVALID")
    );
}

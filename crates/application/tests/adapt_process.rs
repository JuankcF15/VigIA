use application::adapt_process;
use domain::RawSecopProcess;
use serde_json::json;

fn process(value: serde_json::Value) -> RawSecopProcess {
    serde_json::from_value(value).expect("test process should be valid")
}

#[test]
fn adapts_a_base_secop_process_to_an_ocds_release() {
    let process = process(json!({
        "id_del_proceso": "CO1.REQ.530647",
        "id_del_portafolio": "CO1.BDOS.530647",
        "nombre_del_procedimiento": "INTERVENTORIA DE VIAS TERCIARIAS",
        "descripci_n_del_procedimiento": "Interventoría técnica y administrativa.",
        "entidad": "INSTITUTO NACIONAL DE VIAS",
        "nit_entidad": "800215807",
        "precio_base": 251701850,
        "modalidad_de_contratacion": "Concurso de méritos abierto",
        "justificacion_modalidad_de": "Servicios profesionales de ingeniería",
        "codigo_de_categoria_principal": "81101500",
        "fecha_de_publicacion_del": "2018-09-07T23:13:02.000Z",
        "fecha_de_recepcion_de": "2018-10-01T15:00:00.000Z",
        "estado_del_procedimiento": "Adjudicado",
        "fecha_de_adjudicacion": "2018-11-06T14:01:00.000Z",
        "id_adjudicacion": "CO1.PCCNTR.646415",
        "valor_total_adjudicacion": 251529229,
        "urlproceso": "https://community.secop.gov.co/proceso/530647",
        "proveedores_unicos_con_ofertas": 11
    }));

    let release = adapt_process(&process).expect("the process should be adaptable");

    assert_eq!(release.ocid, "ocds-k50g02-CO1.BDOS.530647");
    assert_eq!(release.id, "secop-CO1.REQ.530647-snapshot");
    assert_eq!(release.buyer.id, "CO-NIT-800215807");
    assert_eq!(release.tag, vec!["planning", "tender", "award"]);
    assert_eq!(release.tender.id, "CO1.REQ.530647");
    assert_eq!(release.tender.procurement_method.as_deref(), Some("open"));
    assert_eq!(release.tender.status.as_deref(), Some("complete"));
    assert_eq!(
        release
            .tender
            .tender_period
            .as_ref()
            .unwrap()
            .start_date
            .as_deref(),
        Some("2018-09-07T23:13:02.000Z")
    );
    assert_eq!(
        release.tender.procurement_method_rationale.as_deref(),
        Some("Servicios profesionales de ingeniería")
    );
    assert_eq!(release.tender.value.as_ref().unwrap().amount, 251701850.0);
    assert_eq!(
        release
            .tender
            .tender_period
            .as_ref()
            .unwrap()
            .end_date
            .as_deref(),
        Some("2018-10-01T15:00:00.000Z")
    );
    assert_eq!(
        release.tender.documents[0].id,
        "secop-process-CO1.REQ.530647"
    );
    assert_eq!(release.tender.documents[0].document_type, "tenderNotice");
    assert_eq!(release.awards[0].id, "CO1.PCCNTR.646415");
    assert_eq!(release.awards[0].status.as_deref(), Some("active"));
    assert_eq!(release.awards[0].items[0].id, "81101500");
    let serialized = serde_json::to_value(&release).expect("release should serialize");
    assert_eq!(serialized["tender"]["status"], "complete");
    assert_eq!(
        serialized["tender"]["tenderPeriod"]["startDate"],
        "2018-09-07T23:13:02.000Z"
    );
    assert_eq!(serialized["awards"][0]["items"][0]["id"], "81101500");
    assert_eq!(
        release.awards[0].value.as_ref().unwrap().amount,
        251529229.0
    );
    assert!(release.contracts.is_empty());
    assert!(release.tender.number_of_tenderers.is_none());
    assert_eq!(release.tender.items[0].classification.id, "81101500");
}

#[test]
fn base_adapter_uses_process_ids_when_portfolio_ids_repeat() {
    let make_process = |process_id: &str| {
        process(json!({
            "id_del_proceso": process_id,
            "id_del_portafolio": "PORTFOLIO-1",
            "entidad": "Entidad",
            "nit_entidad": "900123456",
            "nombre_del_procedimiento": "Compra",
            "fecha_de_publicacion_del": "2026-01-01"
        }))
    };

    let first = adapt_process(&make_process("PROCESS-1")).expect("first process should adapt");
    let second = adapt_process(&make_process("PROCESS-2")).expect("second process should adapt");

    assert_ne!(first.id, second.id);
    assert_eq!(first.ocid, second.ocid);
}

#[test]
fn base_adapter_normalizes_current_socrata_shapes_without_false_awards() {
    let process = process(json!({
        "id_del_proceso": "CO1.REQ.10000000",
        "id_del_portafolio": "CO1.BDOS.9831050",
        "referencia_del_proceso": "RE 01 2026",
        "nombre_del_procedimiento": "Servicios profesionales de contabilidad",
        "entidad": "COLEGIO ANTONIO BARAYA",
        "nit_entidad": "800206329",
        "precio_base": "10213200",
        "modalidad_de_contratacion": "Contratación régimen especial",
        "codigo_principal_de_categoria": "V1.84111502",
        "fecha_de_publicacion_del": "2026-01-28T16:44:57.653",
        "id_adjudicacion": "No Adjudicado",
        "nombre_del_proveedor": "No Definido",
        "nit_del_proveedor_adjudicado": "No Definido",
        "urlproceso": {
            "url": "https://community.secop.gov.co/Public/Tendering/OpportunityDetail/Index?noticeUID=CO1.NTC.9851252"
        }
    }));

    let release = adapt_process(&process).expect("current Socrata row should be adaptable");

    assert_eq!(release.date, "2026-01-28T16:44:57.653Z");
    assert_eq!(release.tender.id, "RE 01 2026");
    assert_eq!(
        release.tender.documents[0].url,
        "https://community.secop.gov.co/Public/Tendering/OpportunityDetail/Index?noticeUID=CO1.NTC.9851252"
    );
    assert!(release.awards.is_empty());
    assert_eq!(release.tag, vec!["planning", "tender"]);
    assert_eq!(release.parties.len(), 1);
}

#[test]
fn base_adapter_normalizes_date_only_values_without_inventing_time() {
    let process = process(json!({
        "id_del_proceso": "P-1",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra de bienes",
        "fecha_de_publicacion_del": "2024-01-15"
    }));

    let release = adapt_process(&process).expect("date-only process should be adaptable");

    assert_eq!(release.date, "2024-01-15T00:00:00.000Z");
}

#[test]
fn base_adapter_reports_missing_process_identifiers_specifically() {
    let process = process(json!({
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra de bienes",
        "fecha_de_publicacion_del": "2024-01-15"
    }));

    assert_eq!(
        adapt_process(&process),
        Err(application::AdapterError::MissingField(
            "id_del_proceso".to_owned()
        ))
    );
}

#[test]
fn base_adapter_accepts_string_amounts_and_missing_portfolios() {
    let process = process(json!({
        "id_del_proceso": "P-2",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra de bienes",
        "precio_base": "1000000.50",
        "fecha_de_publicacion_del": "2024-01-15"
    }));

    let release = adapt_process(&process).expect("string amounts should be accepted");

    assert_eq!(release.ocid, "ocds-k50g02-P-2");
    assert_eq!(release.tender.value.as_ref().unwrap().amount, 1000000.5);
}

#[test]
fn raw_process_model_preserves_unknown_source_fields() {
    let process: RawSecopProcess = serde_json::from_value(json!({
        "id_del_proceso": "P-RAW",
        "campo_publicado_nuevo": "se conserva",
    }))
    .expect("process should be valid");

    assert_eq!(process.extra["campo_publicado_nuevo"], "se conserva");
}

#[test]
fn base_adapter_serializes_a_release_without_a_package_wrapper() {
    let process = process(json!({
        "id_del_proceso": "P-3",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra de bienes",
        "fecha_de_publicacion_del": "2024-01-15"
    }));

    let release = adapt_process(&process).expect("process should be adaptable");
    let json = serde_json::to_value(&release).expect("release should be serializable");

    assert!(json.get("releases").is_none());
    assert_eq!(json["id"], "secop-P-3-snapshot");
}

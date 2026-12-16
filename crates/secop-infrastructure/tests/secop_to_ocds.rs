use secop_infrastructure::secop_to_ocds::{AdapterError, adapt_process};
use serde_json::json;

#[test]
fn maps_a_secop_process_to_an_ocds_release_package() {
    let process = json!({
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
        "fecha_de_adjudicacion": "2018-11-06T14:01:00.000Z",
        "id_adjudicacion": "CO1.PCCNTR.646415",
        "valor_total_adjudicacion": 251529229,
        "urlproceso": "https://community.secop.gov.co/proceso/530647",
        "proveedores_unicos_con_ofertas": 11
    });

    let package = adapt_process(&process).expect("the process should be adaptable");
    let release = &package["releases"][0];

    assert_eq!(package["version"], "1.1");
    assert_eq!(release["ocid"], "ocds-k50g02-CO1.BDOS.530647");
    assert_eq!(release["id"], "CO1.BDOS.530647");
    assert_eq!(release["buyer"]["id"], "CO-NIT-800215807");
    assert_eq!(release["tender"]["id"], "CO1.REQ.530647");
    assert_eq!(release["tender"]["procurementMethod"], "open");
    assert_eq!(
        release["tender"]["procurementMethodRationale"],
        "Servicios profesionales de ingeniería"
    );
    assert_eq!(release["tender"]["value"]["amount"], 251701850.0);
    assert_eq!(
        release["tender"]["tenderPeriod"]["endDate"],
        "2018-10-01T15:00:00.000Z"
    );
    assert_eq!(
        release["tender"]["documents"][0]["documentType"],
        "tenderNotice"
    );
    assert_eq!(release["awards"][0]["id"], "CO1.PCCNTR.646415");
    assert_eq!(release["awards"][0]["value"]["amount"], 251529229.0);
    assert_eq!(release["contracts"], json!([]));
    assert!(release["tender"].get("numberOfTenderers").is_none());
    assert_eq!(
        release["tender"]["items"][0]["classification"]["id"],
        "81101500"
    );
}

#[test]
fn adapts_current_socrata_shapes_without_creating_false_awards() {
    let process = json!({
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
    });

    let package = adapt_process(&process).expect("current Socrata row should be adaptable");
    let release = &package["releases"][0];

    assert_eq!(release["date"], "2026-01-28T16:44:57.653Z");
    assert_eq!(release["tender"]["id"], "RE 01 2026");
    assert_eq!(
        release["tender"]["documents"][0]["url"],
        "https://community.secop.gov.co/Public/Tendering/OpportunityDetail/Index?noticeUID=CO1.NTC.9851252"
    );
    assert_eq!(release["awards"], json!([]));
    assert_eq!(
        release["parties"].as_array().expect("parties array").len(),
        1
    );
}

#[test]
fn normalizes_date_only_values_without_inventing_a_non_midnight_time() {
    let process = json!({
        "id_del_proceso": "P-1",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra de bienes",
        "fecha_de_publicacion_del": "2024-01-15"
    });

    let package = adapt_process(&process).expect("date-only process should be adaptable");

    assert_eq!(package["releases"][0]["date"], "2024-01-15T00:00:00.000Z");
}

#[test]
fn returns_a_specific_error_when_the_process_identifier_is_missing() {
    let process = json!({
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra de bienes",
        "fecha_de_publicacion_del": "2024-01-15"
    });

    assert_eq!(
        adapt_process(&process),
        Err(AdapterError::MissingField("id_del_proceso".to_owned()))
    );
}

#[test]
fn accepts_string_amounts_and_uses_the_process_id_when_portfolio_id_is_absent() {
    let process = json!({
        "id_del_proceso": "P-2",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra de bienes",
        "precio_base": "1000000.50",
        "fecha_de_publicacion_del": "2024-01-15"
    });

    let package = adapt_process(&process).expect("string amounts should be accepted");

    assert_eq!(package["releases"][0]["ocid"], "ocds-k50g02-P-2");
    assert_eq!(
        package["releases"][0]["tender"]["value"]["amount"],
        1000000.5
    );
}

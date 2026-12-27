use application::{ProcessRelations, adapt_process_with_relations};
use domain::{
    RawSecopAmendment, RawSecopBid, RawSecopContract, RawSecopDocument, RawSecopExecution,
    RawSecopPaa, RawSecopProcess, RawSecopTenderer, RawSecopUrl,
};
use serde_json::json;

fn process() -> RawSecopProcess {
    serde_json::from_value(json!({
        "id_del_proceso": "P-1",
        "id_del_portafolio": "PORT-1",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra de bienes",
        "fecha_de_publicacion_del": "2024-01-15",
        "fecha_de_apertura_de_respuesta": "2024-01-25T10:00:00",
        "fecha_de_apertura_efectiva": "2024-01-27T10:00:00",
        "id_adjudicacion": "AWARD-1",
        "fecha_de_adjudicacion": "2024-01-30"
    }))
    .expect("process should be valid")
}

#[test]
fn enriches_tenderers_contract_amendments_and_documents() {
    let release = adapt_process_with_relations(
        &process(),
        &ProcessRelations {
            tenderers: vec![
                RawSecopTenderer {
                    id_procedimiento: Some("P-1".to_owned()),
                    proveedor: Some("Proveedor Uno".to_owned()),
                    nit_proveedor: Some("900000001".to_owned()),
                    codigo_proveedor: Some("SUP-1".to_owned()),
                    ..Default::default()
                },
                RawSecopTenderer {
                    id_procedimiento: Some("P-1".to_owned()),
                    proveedor: Some("Proveedor Uno".to_owned()),
                    nit_proveedor: Some("900000001".to_owned()),
                    codigo_proveedor: Some("SUP-1".to_owned()),
                    ..Default::default()
                },
            ],
            bids: vec![
                RawSecopBid {
                    id_del_proceso_de_compra: Some("PORT-1".to_owned()),
                    identificador_de_la_oferta: Some("BID-1".to_owned()),
                    fecha_de_registro: Some("2024-01-20".to_owned()),
                    valor_de_la_oferta: Some(950.0),
                    nombre_proveedor: Some("Proveedor Uno".to_owned()),
                    nit_del_proveedor: Some("900000001".to_owned()),
                    c_digo_proveedor: Some("SUP-1".to_owned()),
                    ..Default::default()
                },
                RawSecopBid {
                    id_del_proceso_de_compra: Some("PORT-1".to_owned()),
                    identificador_de_la_oferta: Some("BID-1".to_owned()),
                    valor_de_la_oferta: Some(950.0),
                    nombre_proveedor: Some("Proveedor Uno".to_owned()),
                    c_digo_proveedor: Some("SUP-1".to_owned()),
                    ..Default::default()
                },
                RawSecopBid {
                    id_del_proceso_de_compra: Some("PORT-1".to_owned()),
                    identificador_de_la_oferta: None,
                    valor_de_la_oferta: Some(900.0),
                    nombre_proveedor: Some("Sin identificador".to_owned()),
                    ..Default::default()
                },
            ],
            contracts: vec![RawSecopContract {
                id_contrato: Some("C-1".to_owned()),
                proceso_de_compra: Some("P-1".to_owned()),
                fecha_de_firma: Some("2024-02-01".to_owned()),
                estado_contrato: Some("En ejecución".to_owned()),
                fecha_de_inicio_del_contrato: Some("2024-02-02".to_owned()),
                fecha_de_fin_del_contrato: Some("2024-12-31".to_owned()),
                proveedor_adjudicado: Some("Proveedor Uno".to_owned()),
                documento_proveedor: Some("900000001".to_owned()),
                valor_del_contrato: Some(1000.0),
                ..Default::default()
            }],
            amendments: vec![RawSecopAmendment {
                identificador: Some("A-1".to_owned()),
                id_contrato: Some("C-1".to_owned()),
                tipo: Some("Suspensión".to_owned()),
                descripcion: Some("Suspensión temporal".to_owned()),
                fecharegistro: Some("2024-03-01".to_owned()),
                ..Default::default()
            }],
            executions: vec![RawSecopExecution {
                identificadorcontrato: Some("C-1".to_owned()),
                nombreplan: Some("Entrega inicial".to_owned()),
                fechadeentregaesperada: Some("2024-06-01".to_owned()),
                fechadeentregareal: Some("2024-06-03".to_owned()),
                ..Default::default()
            }],
            payments: Vec::new(),
            paa: vec![RawSecopPaa {
                identificador_unico: Some("PAA-1".to_owned()),
                procesos_relacionados: Some("P-1".to_owned()),
                descripcion: Some("Compra planeada".to_owned()),
                fecha_esperada_de_inicio: Some("2024-02-15".to_owned()),
                fecha_esperada_de_recepcion: Some("2024-12-15".to_owned()),
                valor_total_esperado: Some(1200.0),
                version_del_paa: Some(2.0),
                ..Default::default()
            }],
            related_processes: Vec::new(),
            documents: vec![
                RawSecopDocument {
                    id_documento: Some("D-1".to_owned()),
                    proceso: Some("P-1".to_owned()),
                    nombre_archivo: Some("Estudios previos.pdf".to_owned()),
                    extensi_n: Some("pdf".to_owned()),
                    url_descarga_documento: Some(RawSecopUrl::Text(
                        "https://example.test/d-1".to_owned(),
                    )),
                    ..Default::default()
                },
                RawSecopDocument {
                    id_documento: Some("D-2".to_owned()),
                    n_mero_de_contrato: Some("C-1".to_owned()),
                    nombre_archivo: Some("Acta de inicio.pdf".to_owned()),
                    extensi_n: Some("pdf".to_owned()),
                    url_descarga_documento: Some(RawSecopUrl::Text(
                        "https://example.test/d-2".to_owned(),
                    )),
                    ..Default::default()
                },
            ],
        },
    )
    .expect("relations should be adapted");

    assert_eq!(release.tender.tenderers.len(), 1);
    assert_eq!(release.tender.number_of_tenderers, Some(1));
    assert_eq!(release.bids.as_ref().unwrap().details.len(), 1);
    assert_eq!(release.bids.as_ref().unwrap().details[0].id, "BID-1");
    assert_eq!(
        release.bids.as_ref().unwrap().details[0]
            .value
            .as_ref()
            .unwrap()
            .amount,
        950.0
    );
    assert_eq!(release.bids.as_ref().unwrap().statistics.len(), 2);
    assert_eq!(release.tender.tenderers.len(), 1);
    assert_eq!(release.tender.milestones.len(), 1);
    assert_eq!(
        release.tender.milestones[0].milestone_type.as_deref(),
        Some("assessment")
    );
    assert_eq!(
        release.tender.milestones[0].date_met.as_deref(),
        Some("2024-01-27T10:00:00Z")
    );
    assert_eq!(release.contracts.len(), 1);
    assert_eq!(release.awards.len(), 1);
    assert_eq!(release.awards[0].id, "AWARD-1");
    assert_eq!(release.awards[0].suppliers[0].id, "CO-PROVIDER-900000001");
    assert_eq!(release.contracts[0].award_id, "AWARD-1");
    assert_eq!(release.contracts[0].status.as_deref(), Some("active"));
    assert!(
        release.parties.iter().any(|party| {
            party.id == "CO-PROVIDER-900000001" && party.roles == vec!["supplier"]
        })
    );
    assert_eq!(
        release.tag,
        vec!["planning", "tender", "award", "contract", "implementation"]
    );
    assert_eq!(release.contracts[0].amendments.len(), 1);
    assert_eq!(release.contracts[0].milestones.len(), 1);
    assert_eq!(
        release.contracts[0].milestones[0].milestone_type.as_deref(),
        Some("approval")
    );
    assert_eq!(
        release.planning.as_ref().unwrap().budget.amount.amount,
        1200.0
    );
    assert_eq!(
        release.planning.as_ref().unwrap().budget.id.as_deref(),
        Some("PAA-1")
    );
    assert_eq!(
        release
            .planning
            .as_ref()
            .unwrap()
            .budget
            .description
            .as_deref(),
        Some("Compra planeada")
    );
    assert_eq!(
        release.planning.as_ref().unwrap().rationale.as_deref(),
        Some("Compra planeada")
    );
    assert_eq!(release.planning.as_ref().unwrap().milestones.len(), 2);
    assert_eq!(
        release.planning.as_ref().unwrap().milestones[0]
            .milestone_type
            .as_deref(),
        Some("preProcurement")
    );
    assert_eq!(
        release.contracts[0]
            .implementation
            .as_ref()
            .unwrap()
            .milestones
            .len(),
        1
    );
    assert_eq!(
        release.contracts[0]
            .implementation
            .as_ref()
            .unwrap()
            .milestones[0]
            .milestone_type
            .as_deref(),
        Some("delivery")
    );
    assert_eq!(release.contracts[0].documents.len(), 0);
    assert_eq!(
        release.contracts[0]
            .implementation
            .as_ref()
            .unwrap()
            .documents[0]
            .id,
        "D-2"
    );
    assert_eq!(release.planning.as_ref().unwrap().documents[0].id, "D-1");
}

#[test]
fn adds_bid_only_tenderers_to_parties() {
    let release = adapt_process_with_relations(
        &serde_json::from_value(json!({
            "id_del_proceso": "P-BID-ONLY",
            "id_del_portafolio": "PORT-BID-ONLY",
            "entidad": "Entidad de prueba",
            "nit_entidad": "900123456",
            "nombre_del_procedimiento": "Compra con ofertas",
            "fecha_de_publicacion_del": "2024-01-15"
        }))
        .expect("process should be valid"),
        &ProcessRelations {
            bids: vec![RawSecopBid {
                id_del_proceso_de_compra: Some("PORT-BID-ONLY".to_owned()),
                identificador_de_la_oferta: Some("BID-ONLY-1".to_owned()),
                nombre_proveedor: Some("Proveedor de oferta".to_owned()),
                nit_del_proveedor: Some("900000099".to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        },
    )
    .expect("bid relation should be adapted");

    assert!(release.parties.iter().any(|party| {
        party.id == "CO-PROVIDER-900000099"
            && party.name == "Proveedor de oferta"
            && party.roles.iter().any(|role| role == "tenderer")
    }));
}

#[test]
fn omits_contracts_without_a_traceable_award() {
    let release = adapt_process_with_relations(
        &serde_json::from_value(json!({
            "id_del_proceso": "P-NO-AWARD",
            "entidad": "Entidad de prueba",
            "nit_entidad": "900123456",
            "nombre_del_procedimiento": "Compra sin adjudicación",
            "fecha_de_publicacion_del": "2024-01-15"
        }))
        .expect("process should be valid"),
        &ProcessRelations {
            contracts: vec![RawSecopContract {
                id_contrato: Some("C-ORPHAN".to_owned()),
                proceso_de_compra: Some("P-NO-AWARD".to_owned()),
                proveedor_adjudicado: Some("Proveedor sin award".to_owned()),
                documento_proveedor: Some("900000002".to_owned()),
                id_adjudicacion: Some("No Adjudicado".to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        },
    )
    .expect("unresolved contract should not reject the process");

    assert!(release.awards.is_empty());
    assert!(release.contracts.is_empty());
    assert!(
        !release
            .parties
            .iter()
            .any(|party| party.roles.iter().any(|role| role == "supplier"))
    );
}

#[test]
fn resolves_a_newer_award_from_a_related_portfolio_process() {
    let process: RawSecopProcess = serde_json::from_value(json!({
        "id_del_proceso": "P-STALE",
        "id_del_portafolio": "PORT-STALE",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra consolidada",
        "fecha_de_publicacion_del": "2024-01-15",
        "id_adjudicacion": "No Adjudicado"
    }))
    .expect("process should be valid");
    let related_process: RawSecopProcess = serde_json::from_value(json!({
        "id_del_proceso": "P-AWARDED",
        "id_del_portafolio": "PORT-STALE",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra consolidada",
        "fecha_de_publicacion_del": "2024-02-15",
        "id_adjudicacion": "AWARD-RELATED",
        "fecha_adjudicacion": "2024-02-14"
    }))
    .expect("related process should be valid");

    let release = adapt_process_with_relations(
        &process,
        &ProcessRelations {
            contracts: vec![RawSecopContract {
                id_contrato: Some("C-RELATED".to_owned()),
                proceso_de_compra: Some("PORT-STALE".to_owned()),
                proveedor_adjudicado: Some("Proveedor relacionado".to_owned()),
                documento_proveedor: Some("900000004".to_owned()),
                ..Default::default()
            }],
            related_processes: vec![related_process],
            ..Default::default()
        },
    )
    .expect("related process should provide the award");

    assert_eq!(release.awards[0].id, "AWARD-RELATED");
    assert_eq!(release.contracts[0].award_id, "AWARD-RELATED");
}

#[test]
fn creates_an_award_from_an_explicit_contract_award_reference() {
    let process: RawSecopProcess = serde_json::from_value(json!({
        "id_del_proceso": "P-EXPLICIT-AWARD",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra con relación explícita",
        "fecha_de_publicacion_del": "2024-01-15"
    }))
    .expect("process should be valid");

    let release = adapt_process_with_relations(
        &process,
        &ProcessRelations {
            contracts: vec![RawSecopContract {
                id_contrato: Some("C-EXPLICIT".to_owned()),
                proceso_de_compra: Some("P-EXPLICIT-AWARD".to_owned()),
                id_adjudicacion: Some("AWARD-EXPLICIT".to_owned()),
                proveedor_adjudicado: Some("Proveedor explícito".to_owned()),
                documento_proveedor: Some("900000003".to_owned()),
                ..Default::default()
            }],
            ..Default::default()
        },
    )
    .expect("explicit award relation should be adapted");

    assert_eq!(release.awards[0].id, "AWARD-EXPLICIT");
    assert_eq!(release.contracts[0].award_id, "AWARD-EXPLICIT");
    assert_eq!(release.awards[0].suppliers[0].id, "CO-PROVIDER-900000003");
}

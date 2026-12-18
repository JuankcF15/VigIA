use secop_application::{ProcessRelations, adapt_process_with_relations};
use secop_domain::{
    RawSecopAmendment, RawSecopContract, RawSecopDocument, RawSecopProcess, RawSecopTenderer,
    RawSecopUrl,
};
use serde_json::json;

fn process() -> RawSecopProcess {
    serde_json::from_value(json!({
        "id_del_proceso": "P-1",
        "id_del_portafolio": "PORT-1",
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra de bienes",
        "fecha_de_publicacion_del": "2024-01-15"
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
                },
                RawSecopTenderer {
                    id_procedimiento: Some("P-1".to_owned()),
                    proveedor: Some("Proveedor Uno".to_owned()),
                    nit_proveedor: Some("900000001".to_owned()),
                    codigo_proveedor: Some("SUP-1".to_owned()),
                },
            ],
            contracts: vec![RawSecopContract {
                id_contrato: Some("C-1".to_owned()),
                proceso_de_compra: Some("P-1".to_owned()),
                fecha_de_firma: Some("2024-02-01".to_owned()),
                fecha_de_inicio_del_contrato: Some("2024-02-02".to_owned()),
                fecha_de_fin_del_contrato: Some("2024-12-31".to_owned()),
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
    assert_eq!(release.contracts.len(), 1);
    assert_eq!(release.contracts[0].amendments.len(), 1);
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
    assert_eq!(release.tender.documents[0].id, "D-1");
}

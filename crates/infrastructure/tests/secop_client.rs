use domain::{RawSecopBid, RawSecopPaa, RawSecopProcess};
use infrastructure::secop_client::SocrataClient;
use infrastructure::socrata_config::SocrataConfig;
use mockito::{Matcher, Server};

#[tokio::test]
async fn fetches_processes_with_pagination_and_app_token_header() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/resource/p6dx-8zbt.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "10".into()),
            Matcher::UrlEncoded("$offset".into(), "25".into()),
            Matcher::UrlEncoded("$order".into(), "id_del_proceso".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"[{"id_del_proceso":"P-1"}]"#)
        .create();
    let base_url = server.url();
    let config = SocrataConfig::from_values(Some("test-token"), Some(&base_url), None, None, None)
        .expect("test config should be valid");
    let client = SocrataClient::new(config).expect("test client should be created");

    let rows = client
        .fetch_processes_page(25, 10)
        .await
        .expect("mock response should be accepted");

    assert_eq!(rows[0].id_del_proceso.as_deref(), Some("P-1"));
    assert!(matches!(rows[0], RawSecopProcess { .. }));
    assert!(!format!("{client:?}").contains("test-token"));
    mock.assert();
}

#[tokio::test]
async fn fetches_process_versions_for_portfolios() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/resource/p6dx-8zbt.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "50000".into()),
            Matcher::UrlEncoded("$order".into(), "id_del_proceso".into()),
            Matcher::UrlEncoded(
                "$where".into(),
                "id_del_portafolio in ('PORT-1')".into(),
            ),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"[{"id_del_proceso":"P-2","id_del_portafolio":"PORT-1","id_adjudicacion":"AWARD-1"}]"#,
        )
        .create();
    let config =
        SocrataConfig::from_values(Some("test-token"), Some(&server.url()), None, None, None)
            .expect("test config should be valid");
    let client = SocrataClient::new(config).expect("test client should be created");

    let rows = client
        .fetch_processes_for_portfolios(&["PORT-1".to_owned()])
        .await
        .expect("related process rows should be fetched");

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id_adjudicacion.as_deref(), Some("AWARD-1"));
    mock.assert();
}

#[tokio::test]
async fn fetches_paa_rows_when_a_process_reference_is_embedded_in_text() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/resource/9sue-ezhx.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "50000".into()),
            Matcher::UrlEncoded("$order".into(), "identificador_unico".into()),
            Matcher::UrlEncoded(
                "$where".into(),
                "procesos_relacionados like '%CO1.REQ.1%' OR procesos_relacionados like '%CO1.BDOS.1%'".into(),
            ),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"[{"identificador_unico":"PAA-1","procesos_relacionados":"CPS 1\tCO1.BDOS.1"}]"#,
        )
        .create();
    let config =
        SocrataConfig::from_values(Some("test-token"), Some(&server.url()), None, None, None)
            .expect("test config should be valid");
    let client = SocrataClient::new(config).expect("test client should be created");

    let rows = client
        .fetch_paa_for_processes(&["CO1.REQ.1".to_owned(), "CO1.BDOS.1".to_owned()])
        .await
        .expect("PAA response should be accepted");

    assert_eq!(rows.len(), 1);
    assert!(matches!(rows[0], RawSecopPaa { .. }));
    mock.assert();
}

#[tokio::test]
async fn fetches_contextual_paa_rows_with_entity_and_year_filters() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/resource/9sue-ezhx.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "50000".into()),
            Matcher::UrlEncoded("$order".into(), "identificador_unico".into()),
            Matcher::UrlEncoded(
                "$where".into(),
                "nit_entidad = '900123456' AND annio = 2023 AND (procesos_relacionados like '%P-1%' OR procesos_relacionados like '%PORT-1%')".into(),
            ),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"[{"identificador_unico":"PAA-1","procesos_relacionados":"P-1"}]"#)
        .create();
    let config =
        SocrataConfig::from_values(Some("test-token"), Some(&server.url()), None, None, None)
            .expect("test config should be valid");
    let client = SocrataClient::new(config).expect("test client should be created");
    let process: RawSecopProcess = serde_json::from_value(serde_json::json!({
        "id_del_proceso": "P-1",
        "id_del_portafolio": "PORT-1",
        "nit_entidad": "900123456",
        "fecha_de_publicacion_del": "2023-08-31"
    }))
    .expect("test process should be valid");

    let rows = client
        .fetch_paa_for_process_context(&process)
        .await
        .expect("contextual PAA response should be accepted");

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].identificador_unico.as_deref(), Some("PAA-1"));
    mock.assert();
}

#[tokio::test]
async fn fetches_contextual_paa_rows_for_a_process_batch() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/resource/9sue-ezhx.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "50000".into()),
            Matcher::UrlEncoded("$order".into(), "identificador_unico".into()),
            Matcher::UrlEncoded(
                "$where".into(),
                "nit_entidad = '900123456' AND annio = 2023 AND (procesos_relacionados like '%P-1%' OR procesos_relacionados like '%PORT-1%' OR procesos_relacionados like '%P-2%' OR procesos_relacionados like '%PORT-2%')".into(),
            ),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"[{"identificador_unico":"PAA-1","procesos_relacionados":"P-1"},{"identificador_unico":"PAA-2","procesos_relacionados":"P-2"}]"#,
        )
        .create();
    let config =
        SocrataConfig::from_values(Some("test-token"), Some(&server.url()), None, None, None)
            .expect("test config should be valid");
    let client = SocrataClient::new(config).expect("test client should be created");
    let processes = vec![
        serde_json::from_value(serde_json::json!({
            "id_del_proceso": "P-1",
            "id_del_portafolio": "PORT-1",
            "nit_entidad": "900123456",
            "fecha_de_publicacion_del": "2023-08-31"
        }))
        .expect("first process should be valid"),
        serde_json::from_value(serde_json::json!({
            "id_del_proceso": "P-2",
            "id_del_portafolio": "PORT-2",
            "nit_entidad": "900123456",
            "fecha_de_publicacion_del": "2023-09-01"
        }))
        .expect("second process should be valid"),
    ];

    let rows = client
        .fetch_paa_for_process_contexts(&processes)
        .await
        .expect("contextual PAA batch response should be accepted");

    assert_eq!(rows.len(), 2);
    mock.assert();
}

#[tokio::test]
async fn fetches_typed_contract_rows_with_pagination() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/resource/jbjy-vk9h.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "5".into()),
            Matcher::UrlEncoded("$offset".into(), "10".into()),
            Matcher::UrlEncoded("$order".into(), "id_contrato".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"[{"id_contrato":"CO1.PCCNTR.1","proceso_de_compra":"CO1.REQ.1","valor_del_contrato":"1000.50"}]"#,
        )
        .create();
    let config =
        SocrataConfig::from_values(Some("test-token"), Some(&server.url()), None, None, None)
            .expect("test config should be valid");
    let client = SocrataClient::new(config).expect("test client should be created");

    let rows = client
        .fetch_contracts_page(10, 5)
        .await
        .expect("mock response should be accepted");

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id_contrato.as_deref(), Some("CO1.PCCNTR.1"));
    assert_eq!(rows[0].valor_del_contrato, Some(1000.5));
    mock.assert();
}

#[tokio::test]
async fn fetches_related_rows_in_a_batch_and_deduplicates_documents() {
    let mut server = Server::new_async().await;
    let common_query = |field: &str| {
        Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "50000".into()),
            Matcher::UrlEncoded("$order".into(), field.into()),
        ])
    };
    let bid_mock = server
        .mock("GET", "/resource/bids-2025.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "50000".into()),
            Matcher::UrlEncoded("$order".into(), "identificador_de_la_oferta".into()),
            Matcher::UrlEncoded(
                "$where".into(),
                "id_del_proceso_de_compra in ('P-1', 'P-2')".into(),
            ),
        ]))
        .with_status(200)
        .with_body(
            r#"[{"id_del_proceso_de_compra":"P-1","identificador_de_la_oferta":"BID-1","valor_de_la_oferta":"1000","nombre_proveedor":"Proveedor"}]"#,
        )
        .create();
    let tenderer_mock = server
        .mock("GET", "/resource/hgi6-6wh3.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            common_query("id_procedimiento"),
            Matcher::UrlEncoded("$where".into(), "id_procedimiento in ('P-1', 'P-2')".into()),
        ]))
        .with_status(200)
        .with_body(
            r#"[{"id_procedimiento":"P-1","proveedor":"Proveedor","codigo_proveedor":"SUP-1"}]"#,
        )
        .create();
    let amendment_mock = server
        .mock("GET", "/resource/cb9c-h8sn.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            common_query("fecharegistro"),
            Matcher::UrlEncoded("$where".into(), "id_contrato in ('C-1')".into()),
        ]))
        .with_status(200)
        .with_body(r#"[{"identificador":"A-1","id_contrato":"C-1","tipo":"Suspensión"}]"#)
        .create();
    let modification_mock = server
        .mock("GET", "/resource/u8cx-r425.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            common_query("fecha_version"),
            Matcher::UrlEncoded("$where".into(), "id_contrato in ('C-1')".into()),
        ]))
        .with_status(200)
        .with_body(r#"[{"identificador_modificacion":"A-1","id_contrato":"C-1","valor_modificacion":"25.5"}]"#)
        .create();
    let document_mock = server
        .mock("GET", "/resource/docs-2024.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            common_query("id_documento"),
            Matcher::UrlEncoded(
                "$where".into(),
                "proceso in ('P-1', 'P-2')".into(),
            ),
        ]))
        .with_status(200)
        .with_body(
            r#"[{"id_documento":"D-1","proceso":"P-1","url_descarga_documento":"https://example.test/D-1"},{"id_documento":"D-1","proceso":"P-1","url_descarga_documento":"https://example.test/D-1"}]"#,
        )
        .create();

    let config = SocrataConfig::from_values_with_related_datasets_and_bids(
        Some("test-token"),
        Some(&server.url()),
        None,
        None,
        None,
        None,
        None,
        None,
        Some("docs-2024"),
        Some("bids-2025"),
    )
    .expect("test config should be valid");
    let client = SocrataClient::new(config).expect("test client should be created");

    let process_ids = vec!["P-1".to_owned(), "P-2".to_owned()];
    let bids = client
        .fetch_bids_for_processes(&process_ids)
        .await
        .expect("bids should be fetched");
    let tenderers = client
        .fetch_tenderers_for_processes(&process_ids)
        .await
        .expect("tenderers should be fetched");
    let amendments = client
        .fetch_amendments_for_contracts(&["C-1".to_owned()])
        .await
        .expect("amendments should be fetched");
    let documents = client
        .fetch_documents_for_processes(&process_ids)
        .await
        .expect("documents should be fetched");

    assert_eq!(bids.len(), 1);
    assert_eq!(bids[0].identificador_de_la_oferta.as_deref(), Some("BID-1"));
    assert!(matches!(bids[0], RawSecopBid { .. }));
    assert_eq!(tenderers.len(), 1);
    assert_eq!(amendments.len(), 1);
    assert!(
        amendments
            .iter()
            .any(|amendment| amendment.valor_modificacion == Some(25.5))
    );
    assert_eq!(documents.len(), 1);
    assert_eq!(documents[0].id_documento.as_deref(), Some("D-1"));
    bid_mock.assert();
    tenderer_mock.assert();
    amendment_mock.assert();
    modification_mock.assert();
    document_mock.assert();
}

#[tokio::test]
async fn fetches_one_process_by_id_with_an_escaped_where_clause() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/resource/p6dx-8zbt.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$where".into(), "id_del_proceso = 'P-''quoted'".into()),
            Matcher::UrlEncoded("$limit".into(), "1".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"[{"id_del_proceso":"P-'quoted"}]"#)
        .create();
    let config =
        SocrataConfig::from_values(Some("test-token"), Some(&server.url()), None, None, None)
            .expect("test config should be valid");
    let client = SocrataClient::new(config).expect("test client should be created");

    let process = client
        .fetch_process_by_id("P-'quoted")
        .await
        .expect("mock response should be accepted")
        .expect("process should exist");

    assert_eq!(process.id_del_proceso.as_deref(), Some("P-'quoted"));
    mock.assert();
}

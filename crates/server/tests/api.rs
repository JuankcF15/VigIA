use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use infrastructure::{secop_client::SocrataClient, socrata_config::SocrataConfig};
use mockito::{Matcher, Server};
use serde_json::Value;
use server::{AppState, router};
use tower::ServiceExt;

fn client_for(base_url: &str) -> SocrataClient {
    let config = SocrataConfig::from_values(Some("test-token"), Some(base_url), None, None, None)
        .expect("test config should be valid");
    SocrataClient::new(config).expect("test client should be created")
}

async fn response_json(response: axum::response::Response) -> Value {
    let body = to_bytes(response.into_body(), 2 * 1024 * 1024)
        .await
        .expect("response body should be readable");
    serde_json::from_slice(&body).expect("response should be JSON")
}

#[tokio::test]
async fn health_endpoint_returns_ok_without_calling_socrata() {
    let app = router(AppState::new(client_for("http://127.0.0.1:9")));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .expect("request should be valid"),
        )
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_json(response).await["data"]["status"], "ok");
}

#[tokio::test]
async fn search_endpoint_forwards_query_and_returns_processes() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/resource/p6dx-8zbt.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$q".into(), "hospital".into()),
            Matcher::UrlEncoded("$limit".into(), "20".into()),
            Matcher::UrlEncoded("$offset".into(), "0".into()),
            Matcher::UrlEncoded("$order".into(), "id_del_proceso".into()),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"[{"id_del_proceso":"P-1","entidad":"Hospital"}]"#)
        .create();
    let app = router(AppState::new(client_for(&server.url())));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/processes?q=hospital&limit=20")
                .body(Body::empty())
                .expect("request should be valid"),
        )
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"][0]["id_del_proceso"], "P-1");
    assert_eq!(body["meta"]["count"], 1);
    mock.assert();
}

#[tokio::test]
async fn search_endpoint_rejects_an_invalid_limit_without_calling_socrata() {
    let app = router(AppState::new(client_for("http://127.0.0.1:9")));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/processes?limit=0")
                .body(Body::empty())
                .expect("request should be valid"),
        )
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = response_json(response).await;
    assert_eq!(body["error"]["code"], "invalid_request");
}

#[tokio::test]
async fn import_endpoint_imports_one_process_by_id_with_relations() {
    let mut server = Server::new_async().await;
    let process_mock = server
        .mock("GET", "/resource/processes.json")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "1".into()),
            Matcher::UrlEncoded("$where".into(), "id_del_proceso = 'P-1'".into()),
        ]))
        .with_status(200)
        .with_body(
            r#"[{"id_del_proceso":"P-1","entidad":"Entidad","nit_entidad":"900123456","nombre_del_procedimiento":"Compra","fecha_de_publicacion_del":"2026-01-01"}]"#,
        )
        .create();
    let bids_mock = server
        .mock("GET", "/resource/bids.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "id_del_proceso_de_compra in ('P-1')".into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();
    let paa_mock = server
        .mock("GET", "/resource/9sue-ezhx.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "nit_entidad = '900123456' AND annio = 2026 AND (procesos_relacionados like '%P-1%')"
                .into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();
    let contracts_mock = server
        .mock("GET", "/resource/contracts.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "proceso_de_compra in ('P-1')".into(),
        ))
        .with_status(200)
        .with_body(r#"[{"id_contrato":"C-1","proceso_de_compra":"P-1"}]"#)
        .create();
    let execution_mock = server
        .mock("GET", "/resource/mfmm-jqmq.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "identificadorcontrato in ('C-1')".into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();
    let payments_mock = server
        .mock("GET", "/resource/uymx-8p3j.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "id_del_contrato in ('C-1')".into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();
    let tenderers_mock = server
        .mock("GET", "/resource/tenderers.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "id_procedimiento in ('P-1')".into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();
    let amendments_mock = server
        .mock("GET", "/resource/amendments.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "id_contrato in ('C-1')".into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();
    let modifications_mock = server
        .mock("GET", "/resource/modifications.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "id_contrato in ('C-1')".into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();
    let process_documents_mock = server
        .mock("GET", "/resource/documents.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "proceso in ('P-1')".into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();
    let contract_documents_mock = server
        .mock("GET", "/resource/documents.json")
        .match_query(Matcher::UrlEncoded(
            "$where".into(),
            "n_mero_de_contrato in ('C-1')".into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();

    let config = SocrataConfig::from_values_with_related_datasets_and_bids(
        Some("test-token"),
        Some(&server.url()),
        Some("processes"),
        Some("contracts"),
        None,
        Some("tenderers"),
        Some("amendments"),
        Some("modifications"),
        Some("documents"),
        Some("bids"),
    )
    .expect("test config should be valid");
    let app = router(AppState::new(
        SocrataClient::new(config).expect("test client should be created"),
    ));

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/imports/processes/P-1")
                .body(Body::empty())
                .expect("request should be valid"),
        )
        .await
        .expect("router should respond");

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["data"]["imported_rows"], 1);
    assert_eq!(
        body["data"]["package"]["releases"][0]["ocid"],
        "ocds-k50g02-P-1"
    );
    process_mock.assert();
    bids_mock.assert();
    paa_mock.assert();
    contracts_mock.assert();
    execution_mock.assert();
    payments_mock.assert();
    tenderers_mock.assert();
    amendments_mock.assert();
    modifications_mock.assert();
    process_documents_mock.assert();
    contract_documents_mock.assert();
}

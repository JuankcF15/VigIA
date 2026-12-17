use mockito::{Matcher, Server};
use secop_domain::RawSecopProcess;
use secop_infrastructure::secop_client::SocrataClient;
use secop_infrastructure::socrata_config::SocrataConfig;

#[test]
fn fetches_processes_with_pagination_and_app_token_header() {
    let mut server = Server::new();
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
        .expect("mock response should be accepted");

    assert_eq!(rows[0].id_del_proceso.as_deref(), Some("P-1"));
    assert!(matches!(rows[0], RawSecopProcess { .. }));
    assert!(!format!("{client:?}").contains("test-token"));
    mock.assert();
}

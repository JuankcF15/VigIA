use domain::RawSecopPayment;
use infrastructure::secop_client::SocrataClient;
use infrastructure::socrata_config::SocrataConfig;
use mockito::{Matcher, Server};

#[tokio::test]
async fn fetches_payments_for_contracts_from_the_configured_dataset() {
    let mut server = Server::new_async().await;
    let mock = server
        .mock("GET", "/resource/uymx-8p3j.json")
        .match_header("x-app-token", "test-token")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("$limit".into(), "50000".into()),
            Matcher::UrlEncoded("$order".into(), "id_de_pago".into()),
            Matcher::UrlEncoded(
                "$where".into(),
                "id_del_contrato in ('C-1', 'C-2')".into(),
            ),
        ]))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"[{"id_del_contrato":"C-1","id_de_pago":2,"estado":"Pagado","valor_a_pagar":"5473000","fecha_real_de_pago":"2026-03-06T06:40:24.000"}]"#,
        )
        .create();
    let config =
        SocrataConfig::from_values(Some("test-token"), Some(&server.url()), None, None, None)
            .expect("test config should be valid");
    let client = SocrataClient::new(config).expect("test client should be created");

    let rows = client
        .fetch_payments_for_contracts(&["C-1".to_owned(), "C-2".to_owned()])
        .await
        .expect("payment response should be accepted");

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id_de_pago.as_deref(), Some("2"));
    assert!(matches!(rows[0], RawSecopPayment { .. }));
    mock.assert();
}

#[test]
fn exposes_the_default_payment_dataset_id() {
    let config = SocrataConfig::from_values(Some("test-token"), None, None, None, None)
        .expect("test config should be valid");

    assert_eq!(config.payments_dataset_id(), "uymx-8p3j");
}

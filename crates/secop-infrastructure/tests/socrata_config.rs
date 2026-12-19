use secop_infrastructure::socrata_config::{SocrataConfig, SocrataConfigError};

#[test]
fn builds_config_with_socrata_defaults() {
    let config = SocrataConfig::from_values(Some("test-token"), None, None, None, None)
        .expect("valid config should be accepted");

    assert_eq!(config.base_url(), "https://www.datos.gov.co");
    assert_eq!(config.processes_dataset_id(), "p6dx-8zbt");
    assert_eq!(config.contracts_dataset_id(), "jbjy-vk9h");
    assert_eq!(config.bids_dataset_ids(), &["b28v-edj8", "wi7w-2nvm"]);
    assert_eq!(config.execution_dataset_id(), "mfmm-jqmq");
    assert_eq!(config.paa_dataset_id(), "9sue-ezhx");
    assert_eq!(config.sanctions_dataset_id(), "it5q-hg94");
    assert_eq!(config.integrated_dataset_id(), "rpmr-utcd");
    assert_eq!(config.secop_i_processes_dataset_id(), "f789-7hwg");
    assert_eq!(config.rues_dataset_id(), "c82u-588k");
    assert_eq!(config.page_size(), 5_000);
    assert!(config.has_app_token());
}

#[test]
fn rejects_missing_app_token() {
    let error = SocrataConfig::from_values(None, None, None, None, None)
        .expect_err("the app token is required");

    assert_eq!(
        error,
        SocrataConfigError::MissingVariable("SOCRATA_APP_TOKEN")
    );
}

#[test]
fn rejects_invalid_page_size() {
    let error = SocrataConfig::from_values(Some("test-token"), None, None, None, Some("0"))
        .expect_err("zero is not a valid page size");

    assert!(matches!(
        error,
        SocrataConfigError::InvalidVariable {
            variable: "SOCRATA_PAGE_SIZE",
            ..
        }
    ));
}

#[test]
fn debug_output_redacts_the_token() {
    let config = SocrataConfig::from_values(Some("super-secret-token"), None, None, None, None)
        .expect("valid config should be accepted");

    let debug = format!("{config:?}");

    assert!(!debug.contains("super-secret-token"));
    assert!(debug.contains("REDACTED"));
}

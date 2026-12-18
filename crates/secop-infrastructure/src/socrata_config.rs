use std::fmt;

use thiserror::Error;

const DEFAULT_BASE_URL: &str = "https://www.datos.gov.co";
const DEFAULT_PROCESSES_DATASET_ID: &str = "p6dx-8zbt";
const DEFAULT_CONTRACTS_DATASET_ID: &str = "jbjy-vk9h";
const DEFAULT_TENDERERS_DATASET_ID: &str = "hgi6-6wh3";
const DEFAULT_AMENDMENTS_DATASET_ID: &str = "cb9c-h8sn";
const DEFAULT_MODIFICATIONS_DATASET_ID: &str = "u8cx-r425";
const DEFAULT_DOCUMENT_DATASET_IDS: &[&str] = &[
    "dmgg-8hin",
    "h4m3-b4e2",
    "nbae-kzan",
    "3skv-9na7",
    "kgcd-kt7i",
    "f8va-cf4m",
];
const DEFAULT_PAGE_SIZE: u32 = 5_000;
const MAX_PAGE_SIZE: u32 = 50_000;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SocrataConfigError {
    #[error("required environment variable is missing: {0}")]
    MissingVariable(&'static str),
    #[error("invalid value for environment variable {variable}: {value}")]
    InvalidVariable {
        variable: &'static str,
        value: String,
    },
}

#[derive(Clone, PartialEq, Eq)]
pub struct SocrataConfig {
    base_url: String,
    processes_dataset_id: String,
    contracts_dataset_id: String,
    tenderers_dataset_id: String,
    amendments_dataset_id: String,
    modifications_dataset_id: String,
    documents_dataset_ids: Vec<String>,
    app_token: String,
    page_size: u32,
}

impl fmt::Debug for SocrataConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter
            .debug_struct("SocrataConfig")
            .field("base_url", &self.base_url)
            .field("processes_dataset_id", &self.processes_dataset_id)
            .field("contracts_dataset_id", &self.contracts_dataset_id)
            .field("tenderers_dataset_id", &self.tenderers_dataset_id)
            .field("amendments_dataset_id", &self.amendments_dataset_id)
            .field("modifications_dataset_id", &self.modifications_dataset_id)
            .field("documents_dataset_ids", &self.documents_dataset_ids)
            .field("app_token", &"[REDACTED]")
            .field("page_size", &self.page_size)
            .finish()
    }
}

impl SocrataConfig {
    pub fn from_env() -> Result<Self, SocrataConfigError> {
        let _ = dotenvy::dotenv();
        let app_token = std::env::var("SOCRATA_APP_TOKEN").ok();
        let base_url = std::env::var("SOCRATA_BASE_URL").ok();
        let processes_dataset_id = std::env::var("SECOP_PROCESSES_DATASET_ID").ok();
        let contracts_dataset_id = std::env::var("SECOP_CONTRACTS_DATASET_ID").ok();
        let tenderers_dataset_id = std::env::var("SECOP_TENDERERS_DATASET_ID").ok();
        let amendments_dataset_id = std::env::var("SECOP_AMENDMENTS_DATASET_ID").ok();
        let modifications_dataset_id = std::env::var("SECOP_MODIFICATIONS_DATASET_ID").ok();
        let documents_dataset_ids = std::env::var("SECOP_DOCUMENTS_DATASET_IDS").ok();
        let page_size = std::env::var("SOCRATA_PAGE_SIZE").ok();

        Self::from_values_with_related_datasets(
            app_token.as_deref(),
            base_url.as_deref(),
            processes_dataset_id.as_deref(),
            contracts_dataset_id.as_deref(),
            page_size.as_deref(),
            tenderers_dataset_id.as_deref(),
            amendments_dataset_id.as_deref(),
            modifications_dataset_id.as_deref(),
            documents_dataset_ids.as_deref(),
        )
    }

    pub fn from_values(
        app_token: Option<&str>,
        base_url: Option<&str>,
        processes_dataset_id: Option<&str>,
        contracts_dataset_id: Option<&str>,
        page_size: Option<&str>,
    ) -> Result<Self, SocrataConfigError> {
        Self::from_values_with_related_datasets(
            app_token,
            base_url,
            processes_dataset_id,
            contracts_dataset_id,
            page_size,
            None,
            None,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn from_values_with_related_datasets(
        app_token: Option<&str>,
        base_url: Option<&str>,
        processes_dataset_id: Option<&str>,
        contracts_dataset_id: Option<&str>,
        page_size: Option<&str>,
        tenderers_dataset_id: Option<&str>,
        amendments_dataset_id: Option<&str>,
        modifications_dataset_id: Option<&str>,
        documents_dataset_ids: Option<&str>,
    ) -> Result<Self, SocrataConfigError> {
        let app_token = required_value(app_token, "SOCRATA_APP_TOKEN")?;
        let base_url = optional_value(base_url, DEFAULT_BASE_URL, "SOCRATA_BASE_URL")?;
        let processes_dataset_id = optional_value(
            processes_dataset_id,
            DEFAULT_PROCESSES_DATASET_ID,
            "SECOP_PROCESSES_DATASET_ID",
        )?;
        let contracts_dataset_id = optional_value(
            contracts_dataset_id,
            DEFAULT_CONTRACTS_DATASET_ID,
            "SECOP_CONTRACTS_DATASET_ID",
        )?;
        let tenderers_dataset_id = optional_value(
            tenderers_dataset_id,
            DEFAULT_TENDERERS_DATASET_ID,
            "SECOP_TENDERERS_DATASET_ID",
        )?;
        let amendments_dataset_id = optional_value(
            amendments_dataset_id,
            DEFAULT_AMENDMENTS_DATASET_ID,
            "SECOP_AMENDMENTS_DATASET_ID",
        )?;
        let modifications_dataset_id = optional_value(
            modifications_dataset_id,
            DEFAULT_MODIFICATIONS_DATASET_ID,
            "SECOP_MODIFICATIONS_DATASET_ID",
        )?;
        let documents_dataset_ids = parse_dataset_ids(documents_dataset_ids)?;
        let page_size = parse_page_size(page_size)?;

        Ok(Self {
            base_url,
            processes_dataset_id,
            contracts_dataset_id,
            tenderers_dataset_id,
            amendments_dataset_id,
            modifications_dataset_id,
            documents_dataset_ids,
            app_token,
            page_size,
        })
    }

    pub fn app_token(&self) -> &str {
        &self.app_token
    }

    pub fn has_app_token(&self) -> bool {
        !self.app_token.is_empty()
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn processes_dataset_id(&self) -> &str {
        &self.processes_dataset_id
    }

    pub fn contracts_dataset_id(&self) -> &str {
        &self.contracts_dataset_id
    }

    pub fn tenderers_dataset_id(&self) -> &str {
        &self.tenderers_dataset_id
    }

    pub fn amendments_dataset_id(&self) -> &str {
        &self.amendments_dataset_id
    }

    pub fn modifications_dataset_id(&self) -> &str {
        &self.modifications_dataset_id
    }

    pub fn documents_dataset_ids(&self) -> &[String] {
        &self.documents_dataset_ids
    }

    pub fn page_size(&self) -> u32 {
        self.page_size
    }
}

fn required_value(
    value: Option<&str>,
    variable: &'static str,
) -> Result<String, SocrataConfigError> {
    let value = value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(SocrataConfigError::MissingVariable(variable))?;

    Ok(value.to_owned())
}

fn optional_value(
    value: Option<&str>,
    default: &str,
    variable: &'static str,
) -> Result<String, SocrataConfigError> {
    let value = value.unwrap_or(default).trim();
    if value.is_empty() || value.chars().any(char::is_whitespace) {
        return Err(SocrataConfigError::InvalidVariable {
            variable,
            value: value.to_owned(),
        });
    }

    Ok(value.to_owned())
}

fn parse_dataset_ids(value: Option<&str>) -> Result<Vec<String>, SocrataConfigError> {
    let values: Vec<String> = value
        .map(|raw| {
            raw.split(',')
                .map(|value| value.trim().to_owned())
                .collect()
        })
        .unwrap_or_else(|| {
            DEFAULT_DOCUMENT_DATASET_IDS
                .iter()
                .map(|value| (*value).to_owned())
                .collect()
        });

    if values.is_empty()
        || values
            .iter()
            .any(|value| value.is_empty() || value.chars().any(char::is_whitespace))
    {
        return Err(SocrataConfigError::InvalidVariable {
            variable: "SECOP_DOCUMENTS_DATASET_IDS",
            value: value.unwrap_or_default().to_owned(),
        });
    }

    Ok(values)
}

fn parse_page_size(value: Option<&str>) -> Result<u32, SocrataConfigError> {
    let Some(value) = value else {
        return Ok(DEFAULT_PAGE_SIZE);
    };

    let parsed = value
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|page_size| (1..=MAX_PAGE_SIZE).contains(page_size));

    parsed.ok_or_else(|| SocrataConfigError::InvalidVariable {
        variable: "SOCRATA_PAGE_SIZE",
        value: value.to_owned(),
    })
}

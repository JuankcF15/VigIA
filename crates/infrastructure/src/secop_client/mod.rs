mod dedup;
mod ports;
mod queries;
mod transport;

use std::time::Duration;

use application::SourceError;
use reqwest::Client;
use thiserror::Error;

use crate::socrata_config::SocrataConfig;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_RESPONSE_BYTES: usize = 20 * 1024 * 1024;
const MAX_RELATED_IDS_PER_QUERY: usize = 100;
const MAX_PAGE_SIZE: u32 = 50_000;
const PROCESSES_ORDER: &str = "id_del_proceso";
const CONTRACTS_ORDER: &str = "id_contrato";
const TENDERERS_ORDER: &str = "id_procedimiento";
const BIDS_ORDER: &str = "identificador_de_la_oferta";
const AMENDMENTS_ORDER: &str = "fecharegistro";
const DOCUMENTS_ORDER: &str = "id_documento";
const EXECUTION_ORDER: &str = "fechacreacion";
const PAYMENTS_ORDER: &str = "id_de_pago";
const PAA_ORDER: &str = "identificador_unico";

#[derive(Debug, Error)]
pub enum SocrataClientError {
    #[error("failed to create Socrata HTTP client: {0}")]
    HttpClient(#[source] reqwest::Error),
    #[error("failed to build Socrata request: {0}")]
    Request(#[source] reqwest::Error),
    #[error("Socrata returned HTTP status {status}")]
    HttpStatus { status: u16 },
    #[error("Socrata page limit must be between 1 and 50000: {limit}")]
    InvalidLimit { limit: u32 },
    #[error("Socrata app token cannot be represented as an HTTP header")]
    InvalidTokenHeader,
    #[error("Socrata response exceeded the configured safety limit")]
    ResponseTooLarge,
    #[error("failed to decode Socrata JSON response: {0}")]
    Json(#[source] serde_json::Error),
}

#[derive(Debug, Clone)]
pub struct SocrataClient {
    pub(super) config: SocrataConfig,
    pub(super) http: Client,
}

impl SocrataClient {
    pub fn new(config: SocrataConfig) -> Result<Self, SocrataClientError> {
        let http = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .user_agent("VigIA/infrastructure")
            .build()
            .map_err(SocrataClientError::HttpClient)?;

        Ok(Self { config, http })
    }
}

pub(crate) fn source_error(error: SocrataClientError) -> SourceError {
    SourceError::new(error.to_string())
}

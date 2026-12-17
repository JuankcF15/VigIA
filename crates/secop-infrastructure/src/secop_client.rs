use std::time::Duration;

use reqwest::blocking::{Client, Request};
use reqwest::header::HeaderValue;
use secop_application::{ProcessSource, SourceError};
use secop_domain::RawSecopProcess;
use serde_json::Value;
use thiserror::Error;

use crate::socrata_config::SocrataConfig;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_RESPONSE_BYTES: usize = 20 * 1024 * 1024;
const PROCESSES_ORDER: &str = "id_del_proceso";
const CONTRACTS_ORDER: &str = "id_contrato";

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
    #[error("Socrata response is not an array of rows")]
    UnexpectedPayload,
}

#[derive(Debug, Clone)]
pub struct SocrataClient {
    config: SocrataConfig,
    http: Client,
}

impl SocrataClient {
    pub fn new(config: SocrataConfig) -> Result<Self, SocrataClientError> {
        let http = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .user_agent("VigIA/secop-infrastructure")
            .build()
            .map_err(SocrataClientError::HttpClient)?;

        Ok(Self { config, http })
    }

    pub fn fetch_processes_page(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<RawSecopProcess>, SocrataClientError> {
        let request = self.build_processes_request(offset, limit)?;
        self.send_process_rows(request)
    }

    pub fn fetch_contracts_page(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<Value>, SocrataClientError> {
        let request = self.build_contracts_request(offset, limit)?;
        self.send_rows(request)
    }

    fn build_processes_request(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<Request, SocrataClientError> {
        self.build_request(
            self.config.processes_dataset_id(),
            PROCESSES_ORDER,
            offset,
            limit,
        )
    }

    fn build_contracts_request(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<Request, SocrataClientError> {
        self.build_request(
            self.config.contracts_dataset_id(),
            CONTRACTS_ORDER,
            offset,
            limit,
        )
    }

    fn build_request(
        &self,
        dataset_id: &str,
        order: &str,
        offset: u64,
        limit: u32,
    ) -> Result<Request, SocrataClientError> {
        if limit == 0 || limit > 50_000 {
            return Err(SocrataClientError::InvalidLimit { limit });
        }

        let url = format!(
            "{}/resource/{dataset_id}.json",
            self.config.base_url().trim_end_matches('/')
        );
        let token = HeaderValue::from_str(self.config.app_token())
            .map_err(|_| SocrataClientError::InvalidTokenHeader)?;

        self.http
            .get(url)
            .header("X-App-Token", token)
            .query(&[
                ("$limit", limit.to_string()),
                ("$offset", offset.to_string()),
                ("$order", order.to_owned()),
            ])
            .build()
            .map_err(SocrataClientError::Request)
    }

    fn send_process_rows(
        &self,
        request: Request,
    ) -> Result<Vec<RawSecopProcess>, SocrataClientError> {
        let body = self.send(request)?;
        serde_json::from_slice(&body).map_err(SocrataClientError::Json)
    }

    fn send_rows(&self, request: Request) -> Result<Vec<Value>, SocrataClientError> {
        let body = self.send(request)?;
        parse_rows(&body)
    }

    fn send(&self, request: Request) -> Result<Vec<u8>, SocrataClientError> {
        let response = self
            .http
            .execute(request)
            .map_err(SocrataClientError::Request)?;
        let status = response.status();
        let body = response
            .bytes()
            .map_err(SocrataClientError::Request)?
            .to_vec();

        if body.len() > MAX_RESPONSE_BYTES {
            return Err(SocrataClientError::ResponseTooLarge);
        }
        if !status.is_success() {
            return Err(SocrataClientError::HttpStatus {
                status: status.as_u16(),
            });
        }

        Ok(body)
    }
}

impl ProcessSource for SocrataClient {
    fn fetch_page(&self, offset: u64, limit: u32) -> Result<Vec<RawSecopProcess>, SourceError> {
        self.fetch_processes_page(offset, limit)
            .map_err(|error| SourceError::new(error.to_string()))
    }
}

fn parse_rows(body: &[u8]) -> Result<Vec<Value>, SocrataClientError> {
    let payload: Value = serde_json::from_slice(body).map_err(SocrataClientError::Json)?;
    payload
        .as_array()
        .cloned()
        .ok_or(SocrataClientError::UnexpectedPayload)
}

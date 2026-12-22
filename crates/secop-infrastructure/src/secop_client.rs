use std::collections::{HashMap, HashSet};
use std::time::Duration;

use async_trait::async_trait;
use reqwest::header::HeaderValue;
use reqwest::{Client, Request};
use secop_application::{
    AmendmentSource, BidSource, ContractSource, DocumentSource, ExecutionSource, PaaSource,
    ProcessSource, SourceError, TendererSource,
};
use secop_domain::{
    RawSecopAmendment, RawSecopBid, RawSecopContract, RawSecopDocument, RawSecopExecution,
    RawSecopPaa, RawSecopProcess, RawSecopTenderer,
};
use serde::de::DeserializeOwned;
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

    pub async fn fetch_processes_page(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<RawSecopProcess>, SocrataClientError> {
        let request = self.build_page_request(
            self.config.processes_dataset_id(),
            PROCESSES_ORDER,
            offset,
            limit,
        )?;
        self.send_json(request).await
    }

    pub async fn search_processes(
        &self,
        query: &str,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<RawSecopProcess>, SocrataClientError> {
        if limit == 0 || limit > MAX_PAGE_SIZE {
            return Err(SocrataClientError::InvalidLimit { limit });
        }

        let request = self.build_request(
            self.config.processes_dataset_id(),
            &[
                ("$limit".to_owned(), limit.to_string()),
                ("$offset".to_owned(), offset.to_string()),
                ("$order".to_owned(), PROCESSES_ORDER.to_owned()),
                ("$q".to_owned(), query.trim().to_owned()),
            ],
        )?;
        self.send_json(request).await
    }

    pub async fn fetch_process_by_id(
        &self,
        process_id: &str,
    ) -> Result<Option<RawSecopProcess>, SocrataClientError> {
        let process_id = process_id.trim();
        if process_id.is_empty() {
            return Ok(None);
        }

        let request = self.build_request(
            self.config.processes_dataset_id(),
            &[
                ("$limit".to_owned(), "1".to_owned()),
                (
                    "$where".to_owned(),
                    soql_equal("id_del_proceso", process_id),
                ),
            ],
        )?;
        let mut rows = self.send_json::<Vec<RawSecopProcess>>(request).await?;
        Ok(rows.pop())
    }

    pub async fn fetch_processes_for_portfolios(
        &self,
        portfolio_ids: &[String],
    ) -> Result<Vec<RawSecopProcess>, SocrataClientError> {
        self.fetch_related_rows(
            self.config.processes_dataset_id(),
            "id_del_portafolio",
            PROCESSES_ORDER,
            portfolio_ids,
        )
        .await
    }

    pub async fn fetch_contracts_page(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<RawSecopContract>, SocrataClientError> {
        let request = self.build_page_request(
            self.config.contracts_dataset_id(),
            CONTRACTS_ORDER,
            offset,
            limit,
        )?;
        self.send_json(request).await
    }

    pub async fn fetch_tenderers_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopTenderer>, SocrataClientError> {
        self.fetch_related_rows(
            self.config.tenderers_dataset_id(),
            "id_procedimiento",
            TENDERERS_ORDER,
            process_ids,
        )
        .await
    }

    pub async fn fetch_bids_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopBid>, SocrataClientError> {
        let mut rows = Vec::new();
        for dataset_id in self.config.bids_dataset_ids() {
            rows.extend(
                self.fetch_related_rows(
                    dataset_id,
                    "id_del_proceso_de_compra",
                    BIDS_ORDER,
                    process_ids,
                )
                .await?,
            );
        }
        Ok(deduplicate_bids(rows))
    }

    pub async fn fetch_execution_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopExecution>, SocrataClientError> {
        self.fetch_related_rows(
            self.config.execution_dataset_id(),
            "identificadorcontrato",
            EXECUTION_ORDER,
            contract_ids,
        )
        .await
    }

    pub async fn fetch_paa_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopPaa>, SocrataClientError> {
        self.fetch_related_rows_like(
            self.config.paa_dataset_id(),
            "procesos_relacionados",
            PAA_ORDER,
            process_ids,
        )
        .await
    }

    pub async fn fetch_paa_for_process_context(
        &self,
        process: &RawSecopProcess,
    ) -> Result<Vec<RawSecopPaa>, SocrataClientError> {
        let process_ids = [
            process.id_del_proceso.as_deref(),
            process.id_del_portafolio.as_deref(),
            process.id_portafolio.as_deref(),
        ]
        .into_iter()
        .flatten()
        .map(str::to_owned)
        .collect::<Vec<_>>();
        let references = [
            process.referencia_del_proceso.as_deref(),
            process.referencia.as_deref(),
        ]
        .into_iter()
        .flatten()
        .map(str::to_owned)
        .collect::<Vec<_>>();

        let Some(nit) = process
            .nit_entidad
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            return self
                .fetch_paa_with_reference_fallback(&process_ids, &references)
                .await;
        };
        let Some(year) = process_year(process) else {
            return self
                .fetch_paa_with_reference_fallback(&process_ids, &references)
                .await;
        };

        let rows = self
            .fetch_paa_for_context_values(nit, year, &process_ids)
            .await?;
        if rows.is_empty() && !references.is_empty() {
            return self
                .fetch_paa_for_context_values(nit, year, &references)
                .await;
        }
        Ok(rows)
    }

    async fn fetch_paa_with_reference_fallback(
        &self,
        process_ids: &[String],
        references: &[String],
    ) -> Result<Vec<RawSecopPaa>, SocrataClientError> {
        let rows = self.fetch_paa_for_processes(process_ids).await?;
        if rows.is_empty() && !references.is_empty() {
            return self.fetch_paa_for_processes(references).await;
        }
        Ok(rows)
    }

    async fn fetch_paa_for_context_values(
        &self,
        nit: &str,
        year: u32,
        values: &[String],
    ) -> Result<Vec<RawSecopPaa>, SocrataClientError> {
        let values = unique_non_empty(values);
        if values.is_empty() {
            return Ok(Vec::new());
        }

        let mut rows = Vec::new();
        for chunk in values.chunks(MAX_RELATED_IDS_PER_QUERY) {
            let where_clause = soql_paa_context_clause(nit, year, chunk);
            rows.extend(
                self.fetch_related_rows_with_where(
                    self.config.paa_dataset_id(),
                    PAA_ORDER,
                    where_clause,
                )
                .await?,
            );
        }
        Ok(rows)
    }

    pub async fn fetch_contracts_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopContract>, SocrataClientError> {
        self.fetch_related_rows(
            self.config.contracts_dataset_id(),
            "proceso_de_compra",
            CONTRACTS_ORDER,
            process_ids,
        )
        .await
    }

    pub async fn fetch_amendments_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopAmendment>, SocrataClientError> {
        let mut rows = Vec::new();
        for (dataset_id, order) in [
            (self.config.amendments_dataset_id(), AMENDMENTS_ORDER),
            (self.config.modifications_dataset_id(), "fecha_version"),
        ] {
            rows.extend(
                self.fetch_related_rows(dataset_id, "id_contrato", order, contract_ids)
                    .await?,
            );
        }

        deduplicate_amendments(rows)
    }

    pub async fn fetch_documents_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SocrataClientError> {
        let mut rows = Vec::new();
        for dataset_id in self.config.documents_dataset_ids() {
            rows.extend(
                self.fetch_related_rows(dataset_id, "proceso", DOCUMENTS_ORDER, process_ids)
                    .await?,
            );
        }

        deduplicate_documents(rows)
    }

    pub async fn fetch_documents_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SocrataClientError> {
        let mut rows = Vec::new();
        for dataset_id in self.config.documents_dataset_ids() {
            rows.extend(
                self.fetch_related_rows(
                    dataset_id,
                    "n_mero_de_contrato",
                    DOCUMENTS_ORDER,
                    contract_ids,
                )
                .await?,
            );
        }

        deduplicate_documents(rows)
    }

    async fn fetch_related_rows<T: DeserializeOwned>(
        &self,
        dataset_id: &str,
        field: &str,
        order: &str,
        ids: &[String],
    ) -> Result<Vec<T>, SocrataClientError> {
        let ids = unique_non_empty(ids);
        let mut rows = Vec::new();
        for chunk in ids.chunks(MAX_RELATED_IDS_PER_QUERY) {
            rows.extend(
                self.fetch_related_rows_with_where(dataset_id, order, soql_in_clause(field, chunk))
                    .await?,
            );
        }
        Ok(rows)
    }

    async fn fetch_related_rows_like<T: DeserializeOwned>(
        &self,
        dataset_id: &str,
        field: &str,
        order: &str,
        ids: &[String],
    ) -> Result<Vec<T>, SocrataClientError> {
        let ids = unique_non_empty(ids);
        let mut rows = Vec::new();
        for chunk in ids.chunks(MAX_RELATED_IDS_PER_QUERY) {
            rows.extend(
                self.fetch_related_rows_with_where(
                    dataset_id,
                    order,
                    soql_like_clause(field, chunk),
                )
                .await?,
            );
        }
        Ok(rows)
    }

    async fn fetch_related_rows_with_where<T: DeserializeOwned>(
        &self,
        dataset_id: &str,
        order: &str,
        where_clause: String,
    ) -> Result<Vec<T>, SocrataClientError> {
        let mut rows = Vec::new();
        let mut offset = 0_u64;

        loop {
            let request = self.build_related_request(dataset_id, order, &where_clause, offset)?;
            let page = self.send_json::<Vec<T>>(request).await?;
            let page_len = page.len();
            rows.extend(page);

            if page_len < MAX_PAGE_SIZE as usize {
                break;
            }
            offset = offset.saturating_add(page_len as u64);
        }

        Ok(rows)
    }

    fn build_page_request(
        &self,
        dataset_id: &str,
        order: &str,
        offset: u64,
        limit: u32,
    ) -> Result<Request, SocrataClientError> {
        if limit == 0 || limit > MAX_PAGE_SIZE {
            return Err(SocrataClientError::InvalidLimit { limit });
        }

        self.build_request(
            dataset_id,
            &[
                ("$limit".to_owned(), limit.to_string()),
                ("$offset".to_owned(), offset.to_string()),
                ("$order".to_owned(), order.to_owned()),
            ],
        )
    }

    fn build_related_request(
        &self,
        dataset_id: &str,
        order: &str,
        where_clause: &str,
        offset: u64,
    ) -> Result<Request, SocrataClientError> {
        self.build_request(
            dataset_id,
            &[
                ("$limit".to_owned(), MAX_PAGE_SIZE.to_string()),
                ("$offset".to_owned(), offset.to_string()),
                ("$order".to_owned(), order.to_owned()),
                ("$where".to_owned(), where_clause.to_owned()),
            ],
        )
    }

    fn build_request(
        &self,
        dataset_id: &str,
        query: &[(String, String)],
    ) -> Result<Request, SocrataClientError> {
        let url = format!(
            "{}/resource/{dataset_id}.json",
            self.config.base_url().trim_end_matches('/')
        );
        let token = HeaderValue::from_str(self.config.app_token())
            .map_err(|_| SocrataClientError::InvalidTokenHeader)?;

        self.http
            .get(url)
            .header("X-App-Token", token)
            .query(query)
            .build()
            .map_err(SocrataClientError::Request)
    }

    async fn send_json<T: DeserializeOwned>(
        &self,
        request: Request,
    ) -> Result<T, SocrataClientError> {
        let body = self.send(request).await?;
        serde_json::from_slice(&body).map_err(SocrataClientError::Json)
    }

    async fn send(&self, request: Request) -> Result<Vec<u8>, SocrataClientError> {
        let response = self
            .http
            .execute(request)
            .await
            .map_err(SocrataClientError::Request)?;
        let status = response.status();
        let body = response
            .bytes()
            .await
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

#[async_trait]
impl ProcessSource for SocrataClient {
    async fn fetch_page(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<RawSecopProcess>, SourceError> {
        self.fetch_processes_page(offset, limit)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }

    async fn fetch_by_id(&self, process_id: &str) -> Result<Option<RawSecopProcess>, SourceError> {
        self.fetch_process_by_id(process_id)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }

    async fn fetch_for_portfolios(
        &self,
        portfolio_ids: &[String],
    ) -> Result<Vec<RawSecopProcess>, SourceError> {
        self.fetch_processes_for_portfolios(portfolio_ids)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }
}

#[async_trait]
impl BidSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopBid>, SourceError> {
        self.fetch_bids_for_processes(process_ids)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }
}

#[async_trait]
impl ExecutionSource for SocrataClient {
    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopExecution>, SourceError> {
        self.fetch_execution_for_contracts(contract_ids)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }
}

#[async_trait]
impl PaaSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopPaa>, SourceError> {
        self.fetch_paa_for_processes(process_ids)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }

    async fn fetch_for_process_context(
        &self,
        process: &RawSecopProcess,
    ) -> Result<Vec<RawSecopPaa>, SourceError> {
        self.fetch_paa_for_process_context(process)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }
}

#[async_trait]
impl ContractSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopContract>, SourceError> {
        self.fetch_contracts_for_processes(process_ids)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }
}

#[async_trait]
impl TendererSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopTenderer>, SourceError> {
        self.fetch_tenderers_for_processes(process_ids)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }
}

#[async_trait]
impl AmendmentSource for SocrataClient {
    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopAmendment>, SourceError> {
        self.fetch_amendments_for_contracts(contract_ids)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }
}

#[async_trait]
impl DocumentSource for SocrataClient {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError> {
        self.fetch_documents_for_processes(process_ids)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }

    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError> {
        self.fetch_documents_for_contracts(contract_ids)
            .await
            .map_err(|error| SourceError::new(error.to_string()))
    }
}

fn unique_non_empty(values: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .filter(|value| seen.insert((*value).to_owned()))
        .map(str::to_owned)
        .collect()
}

fn soql_equal(field: &str, value: &str) -> String {
    format!("{field} = '{}'", value.replace('\'', "''"))
}

fn soql_in_clause(field: &str, ids: &[String]) -> String {
    let values = ids
        .iter()
        .map(|value| format!("'{}'", value.replace('\'', "''")))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{field} in ({values})")
}

fn soql_like_clause(field: &str, ids: &[String]) -> String {
    ids.iter()
        .map(|value| {
            format!(
                "{field} like '%{}%'",
                value.replace('\\', "\\\\").replace('\'', "''")
            )
        })
        .collect::<Vec<_>>()
        .join(" OR ")
}

fn soql_paa_context_clause(nit: &str, year: u32, values: &[String]) -> String {
    format!(
        "{} AND annio = {year} AND ({})",
        soql_equal("nit_entidad", nit),
        soql_like_clause("procesos_relacionados", values),
    )
}

fn process_year(process: &RawSecopProcess) -> Option<u32> {
    [
        process.fecha_de_publicacion_del.as_deref(),
        process.fecha_de_publicacion.as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter_map(|value| value.trim().get(..4))
    .filter_map(|value| value.parse::<u32>().ok())
    .find(|year| (1900..=2100).contains(year))
}

fn deduplicate_bids(rows: Vec<RawSecopBid>) -> Vec<RawSecopBid> {
    let mut merged = HashMap::new();
    for row in rows {
        let key = row.identificador_de_la_oferta.clone().unwrap_or_else(|| {
            format!(
                "{}|{}|{}|{}",
                row.id_del_proceso_de_compra.as_deref().unwrap_or_default(),
                row.referencia_de_la_oferta.as_deref().unwrap_or_default(),
                row.nombre_proveedor.as_deref().unwrap_or_default(),
                row.valor_de_la_oferta
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
            )
        });
        merged.entry(key).or_insert(row);
    }
    merged.into_values().collect()
}

fn deduplicate_amendments(
    rows: Vec<RawSecopAmendment>,
) -> Result<Vec<RawSecopAmendment>, SocrataClientError> {
    let mut merged = HashMap::new();
    for row in rows {
        let key = row
            .identificador_modificacion
            .clone()
            .or_else(|| row.identificador.clone())
            .unwrap_or_else(|| {
                format!(
                    "{}|{}|{}|{}",
                    row.id_contrato.as_deref().unwrap_or_default(),
                    row.tipo.as_deref().unwrap_or_default(),
                    row.fecharegistro.as_deref().unwrap_or_default(),
                    row.descripcion.as_deref().unwrap_or_default()
                )
            });
        if let Some(existing) = merged.get_mut(&key) {
            merge_amendment(existing, row);
        } else {
            merged.insert(key, row);
        }
    }
    Ok(merged.into_values().collect())
}

fn merge_amendment(existing: &mut RawSecopAmendment, incoming: RawSecopAmendment) {
    existing.identificador_modificacion = existing
        .identificador_modificacion
        .take()
        .or(incoming.identificador_modificacion);
    existing.id_contrato = existing.id_contrato.take().or(incoming.id_contrato);
    existing.tipo = existing.tipo.take().or(incoming.tipo);
    existing.descripcion = existing.descripcion.take().or(incoming.descripcion);
    existing.fecharegistro = existing.fecharegistro.take().or(incoming.fecharegistro);
    existing.fecha_de_carga = existing.fecha_de_carga.take().or(incoming.fecha_de_carga);
    existing.valor_modificacion = existing.valor_modificacion.or(incoming.valor_modificacion);
    existing.dias_extendidos = existing.dias_extendidos.or(incoming.dias_extendidos);
    existing.fecha_inicio_contrato = existing
        .fecha_inicio_contrato
        .take()
        .or(incoming.fecha_inicio_contrato);
    existing.fecha_fin_contrato = existing
        .fecha_fin_contrato
        .take()
        .or(incoming.fecha_fin_contrato);
    existing.fecha_de_aprobacion = existing
        .fecha_de_aprobacion
        .take()
        .or(incoming.fecha_de_aprobacion);
    existing.fecha_version = existing.fecha_version.take().or(incoming.fecha_version);
    existing.estado_modificacion = existing
        .estado_modificacion
        .take()
        .or(incoming.estado_modificacion);
}

fn deduplicate_documents(
    rows: Vec<RawSecopDocument>,
) -> Result<Vec<RawSecopDocument>, SocrataClientError> {
    let mut merged = HashMap::new();
    for row in rows {
        let key = row.id_documento.clone().unwrap_or_else(|| {
            format!(
                "{}|{}|{}|{}|{}",
                row.proceso.as_deref().unwrap_or_default(),
                row.n_mero_de_contrato.as_deref().unwrap_or_default(),
                row.nombre_archivo.as_deref().unwrap_or_default(),
                row.tamanno_archivo
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
                row.url_descarga_documento
                    .as_ref()
                    .map(|url| url.as_str())
                    .unwrap_or_default()
            )
        });
        if let Some(existing) = merged.get_mut(&key) {
            merge_document(existing, row);
        } else {
            merged.insert(key, row);
        }
    }
    Ok(merged.into_values().collect())
}

fn merge_document(existing: &mut RawSecopDocument, incoming: RawSecopDocument) {
    existing.proceso = existing.proceso.take().or(incoming.proceso);
    existing.n_mero_de_contrato = existing
        .n_mero_de_contrato
        .take()
        .or(incoming.n_mero_de_contrato);
    existing.nombre_archivo = existing.nombre_archivo.take().or(incoming.nombre_archivo);
    existing.tamanno_archivo = existing.tamanno_archivo.or(incoming.tamanno_archivo);
    existing.extensi_n = existing.extensi_n.take().or(incoming.extensi_n);
    existing.descripci_n = existing.descripci_n.take().or(incoming.descripci_n);
    existing.fecha_carga = existing.fecha_carga.take().or(incoming.fecha_carga);
    existing.entidad = existing.entidad.take().or(incoming.entidad);
    existing.nit_entidad = existing.nit_entidad.take().or(incoming.nit_entidad);
    existing.url_descarga_documento = existing
        .url_descarga_documento
        .take()
        .or(incoming.url_descarga_documento);
}

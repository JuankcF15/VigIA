use std::collections::{HashMap, HashSet};

use domain::{
    RawSecopAmendment, RawSecopBid, RawSecopContract, RawSecopDocument, RawSecopExecution,
    RawSecopPaa, RawSecopPayment, RawSecopProcess, RawSecopTenderer,
};

use super::dedup::{deduplicate_amendments, deduplicate_bids, deduplicate_documents};
use super::transport::{
    fetch_related_rows, fetch_related_rows_like, fetch_related_rows_with_where,
    soql_paa_context_clause, unique_non_empty,
};
use super::{
    AMENDMENTS_ORDER, BIDS_ORDER, CONTRACTS_ORDER, DOCUMENTS_ORDER, MAX_RELATED_IDS_PER_QUERY,
    PAA_ORDER, PAYMENTS_ORDER, PROCESSES_ORDER, SocrataClient, SocrataClientError, TENDERERS_ORDER,
};

impl SocrataClient {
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
        if limit == 0 || limit > super::MAX_PAGE_SIZE {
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
                    super::transport::soql_equal("id_del_proceso", process_id),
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
        fetch_related_rows(
            self,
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
        fetch_related_rows(
            self,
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
                fetch_related_rows(
                    self,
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
        fetch_related_rows(
            self,
            self.config.execution_dataset_id(),
            "identificadorcontrato",
            super::EXECUTION_ORDER,
            contract_ids,
        )
        .await
    }

    pub async fn fetch_payments_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopPayment>, SocrataClientError> {
        fetch_related_rows(
            self,
            self.config.payments_dataset_id(),
            "id_del_contrato",
            PAYMENTS_ORDER,
            contract_ids,
        )
        .await
    }

    pub async fn fetch_paa_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopPaa>, SocrataClientError> {
        fetch_related_rows_like(
            self,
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

    pub async fn fetch_paa_for_process_contexts(
        &self,
        processes: &[RawSecopProcess],
    ) -> Result<Vec<RawSecopPaa>, SocrataClientError> {
        let mut contextual_values: HashMap<(String, u32), Vec<String>> = HashMap::new();
        let mut fallback_values = Vec::new();

        for process in processes {
            let values = [
                process.id_del_proceso.as_deref(),
                process.id_del_portafolio.as_deref(),
                process.id_portafolio.as_deref(),
                process.referencia_del_proceso.as_deref(),
                process.referencia.as_deref(),
            ]
            .into_iter()
            .flatten()
            .map(str::to_owned)
            .collect::<Vec<_>>();
            if values.is_empty() {
                continue;
            }

            let Some(nit) = process
                .nit_entidad
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            else {
                fallback_values.extend(values);
                continue;
            };
            let Some(year) = process_year(process) else {
                fallback_values.extend(values);
                continue;
            };

            contextual_values
                .entry((nit.to_owned(), year))
                .or_default()
                .extend(values);
        }

        let mut rows = Vec::new();
        for ((nit, year), values) in contextual_values {
            rows.extend(
                self.fetch_paa_for_context_values(&nit, year, &values)
                    .await?,
            );
        }
        if !fallback_values.is_empty() {
            rows.extend(
                self.fetch_paa_for_processes(&unique_non_empty(&fallback_values))
                    .await?,
            );
        }

        let mut seen = HashSet::new();
        Ok(rows
            .into_iter()
            .filter(|row| {
                let key = row
                    .identificador_unico
                    .clone()
                    .or_else(|| row.id.clone())
                    .unwrap_or_else(|| {
                        format!(
                            "{}|{}|{}|{}",
                            row.nit_entidad.as_deref().unwrap_or_default(),
                            row.annio.map(|value| value.to_string()).unwrap_or_default(),
                            row.procesos_relacionados.as_deref().unwrap_or_default(),
                            row.descripcion.as_deref().unwrap_or_default(),
                        )
                    });
                seen.insert(key)
            })
            .collect())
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
                fetch_related_rows_with_where(
                    self,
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
        fetch_related_rows(
            self,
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
                fetch_related_rows(self, dataset_id, "id_contrato", order, contract_ids).await?,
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
                fetch_related_rows(self, dataset_id, "proceso", DOCUMENTS_ORDER, process_ids)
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
                fetch_related_rows(
                    self,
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

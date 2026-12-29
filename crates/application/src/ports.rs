use std::path::Path;

use async_trait::async_trait;
use serde::Serialize;
use serde_json::Value;

use domain::{
    OcdsPackage, RawSecopAmendment, RawSecopBid, RawSecopContract, RawSecopDocument,
    RawSecopExecution, RawSecopPaa, RawSecopPayment, RawSecopProcess, RawSecopTenderer,
};
use thiserror::Error;

use crate::analysis::{AnalysisDataset, AnalysisScope};
use crate::import_processes::ProcessImport;

#[derive(Debug, Error, PartialEq, Eq)]
#[error("process source failed: {message}")]
pub struct SourceError {
    message: String,
}

impl SourceError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("package storage failed: {message}")]
pub struct StorageError {
    message: String,
}

impl StorageError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[async_trait]
pub trait ProcessSource {
    async fn fetch_page(
        &self,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<RawSecopProcess>, SourceError>;

    async fn fetch_by_id(&self, _process_id: &str) -> Result<Option<RawSecopProcess>, SourceError> {
        Ok(None)
    }

    async fn fetch_for_portfolios(
        &self,
        _portfolio_ids: &[String],
    ) -> Result<Vec<RawSecopProcess>, SourceError> {
        Ok(Vec::new())
    }
}

#[async_trait]
pub trait BidSource {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopBid>, SourceError>;
}

#[async_trait]
pub trait ExecutionSource {
    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopExecution>, SourceError>;
}

#[async_trait]
pub trait PaymentSource {
    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopPayment>, SourceError>;
}

#[async_trait]
pub trait PaaSource {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopPaa>, SourceError>;

    async fn fetch_for_processes_with_references(
        &self,
        process_ids: &[String],
        references: &[String],
    ) -> Result<Vec<RawSecopPaa>, SourceError> {
        let rows = self.fetch_for_processes(process_ids).await?;
        if rows.is_empty() && !references.is_empty() {
            return self.fetch_for_processes(references).await;
        }
        Ok(rows)
    }

    async fn fetch_for_process_contexts(
        &self,
        processes: &[RawSecopProcess],
    ) -> Result<Vec<RawSecopPaa>, SourceError> {
        let mut rows = Vec::new();
        for process in processes {
            rows.extend(self.fetch_for_process_context(process).await?);
        }
        Ok(rows)
    }

    async fn fetch_for_process_context(
        &self,
        process: &RawSecopProcess,
    ) -> Result<Vec<RawSecopPaa>, SourceError> {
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
        self.fetch_for_processes_with_references(&process_ids, &references)
            .await
    }
}

#[async_trait]
pub trait ContractSource {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopContract>, SourceError>;
}

#[async_trait]
pub trait TendererSource {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopTenderer>, SourceError>;
}

#[async_trait]
pub trait AmendmentSource {
    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopAmendment>, SourceError>;
}

#[async_trait]
pub trait DocumentSource {
    async fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError>;

    async fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError>;
}

#[async_trait]
pub trait AnalysisDataSource: Send + Sync {
    async fn load_analysis_dataset(
        &self,
        scope: &AnalysisScope,
    ) -> Result<AnalysisDataset, StorageError>;
}

pub trait PackageWriter {
    fn write(&self, package: &OcdsPackage, path: &Path) -> Result<(), StorageError>;
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportReceipt {
    pub import_id: i64,
    pub import_batch_id: i64,
    pub status: String,
    pub raw_records: usize,
    pub release_count: usize,
    pub quality_report_count: usize,
    pub rejection_count: usize,
}

#[async_trait]
pub trait ImportRepository: Send + Sync {
    async fn create_import_batch(
        &self,
        population_id: Option<i64>,
        command: &str,
    ) -> Result<i64, StorageError>;

    async fn persist_import(
        &self,
        import: &ProcessImport,
        import_batch_id: i64,
    ) -> Result<ImportReceipt, StorageError>;

    async fn complete_import_batch(
        &self,
        import_batch_id: i64,
        status: &str,
    ) -> Result<(), StorageError>;
}

#[async_trait]
pub trait PopulationRepository: Send + Sync {
    async fn register_population(
        &self,
        name: &str,
        version: &str,
        description: Option<&str>,
        criteria: Value,
        valid_from: Option<&str>,
        valid_to: Option<&str>,
        manifest_hash: &str,
        metadata: Value,
    ) -> Result<i64, StorageError>;

    async fn register_population_member(
        &self,
        population_id: i64,
        process_id: &str,
        inclusion_status: &str,
        modality_raw: Option<&str>,
        modality_normalized: Option<&str>,
        subtype: Option<&str>,
        publication_date: Option<&str>,
        metadata: Value,
    ) -> Result<(), StorageError>;

    async fn update_population_member_import_status(
        &self,
        population_id: i64,
        process_id: &str,
        import_status: &str,
        quality_status: Option<&str>,
        reason: Option<&str>,
        metadata: Value,
    ) -> Result<(), StorageError>;
}

#[async_trait]
pub trait AnalysisRepository: Send + Sync {
    async fn upsert_indicator_definition(
        &self,
        indicator_id: &str,
        version: &str,
        name: &str,
        origin: &str,
        ocp_reference: Option<&str>,
        priority: Option<&str>,
        scope: &str,
        unit: &str,
        stage: &str,
        formula: Option<&str>,
        data_requirements: Value,
        dependencies: Value,
        status: &str,
    ) -> Result<(), StorageError>;

    async fn create_analysis_run(
        &self,
        ocid: Option<&str>,
        release_id: Option<&str>,
        engine: &str,
        engine_version: Option<&str>,
        status: &str,
        parameters: Value,
        import_run_id: Option<i64>,
        import_batch_id: Option<i64>,
        population_id: Option<i64>,
        data_snapshot_hash: Option<&str>,
        code_version: Option<&str>,
        configuration_hash: Option<&str>,
    ) -> Result<i64, StorageError>;

    async fn persist_indicator_result(
        &self,
        analysis_run_id: i64,
        indicator_id: &str,
        indicator_version: Option<&str>,
        status: &str,
        unit_key: Option<&str>,
        formula_version: Option<&str>,
        source_process_id: Option<&str>,
        source_contract_id: Option<&str>,
        denominator: Option<f64>,
        comparison_group: Value,
        inputs: Value,
        threshold: Value,
        result: Value,
        limitations: Value,
        population_id: Option<i64>,
    ) -> Result<i64, StorageError>;

    async fn persist_evidence_citation(
        &self,
        indicator_result_id: i64,
        document_source: Option<&str>,
        document_id: Option<&str>,
        page_start: Option<i32>,
        page_end: Option<i32>,
        fragment: Option<&str>,
        citation: Value,
    ) -> Result<(), StorageError>;
}

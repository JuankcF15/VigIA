use std::path::Path;

use async_trait::async_trait;
use serde::Serialize;

use domain::{
    OcdsPackage, RawSecopAmendment, RawSecopBid, RawSecopContract, RawSecopDocument,
    RawSecopExecution, RawSecopPaa, RawSecopProcess, RawSecopTenderer,
};
use thiserror::Error;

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

pub trait PackageWriter {
    fn write(&self, package: &OcdsPackage, path: &Path) -> Result<(), StorageError>;
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportReceipt {
    pub import_id: i64,
    pub status: String,
    pub raw_records: usize,
    pub release_count: usize,
    pub quality_report_count: usize,
    pub rejection_count: usize,
}

#[async_trait]
pub trait ImportRepository: Send + Sync {
    async fn persist_import(&self, import: &ProcessImport) -> Result<ImportReceipt, StorageError>;
}

use std::path::Path;

use secop_domain::{
    OcdsPackage, RawSecopAmendment, RawSecopContract, RawSecopDocument, RawSecopProcess,
    RawSecopTenderer,
};
use thiserror::Error;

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

pub trait ProcessSource {
    fn fetch_page(&self, offset: u64, limit: u32) -> Result<Vec<RawSecopProcess>, SourceError>;
}

pub trait ContractSource {
    fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopContract>, SourceError>;
}

pub trait TendererSource {
    fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopTenderer>, SourceError>;
}

pub trait AmendmentSource {
    fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopAmendment>, SourceError>;
}

pub trait DocumentSource {
    fn fetch_for_processes(
        &self,
        process_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError>;

    fn fetch_for_contracts(
        &self,
        contract_ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError>;
}

pub trait PackageWriter {
    fn write(&self, package: &OcdsPackage, path: &Path) -> Result<(), StorageError>;
}

use std::path::Path;

use secop_domain::{OcdsPackage, RawSecopProcess};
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

pub trait PackageWriter {
    fn write(&self, package: &OcdsPackage, path: &Path) -> Result<(), StorageError>;
}

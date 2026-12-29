use thiserror::Error;

use crate::StorageError;

#[derive(Debug, Error)]
pub enum PopulationManifestError {
    #[error("population name cannot be empty")]
    EmptyName,
    #[error("population version cannot be empty")]
    EmptyVersion,
    #[error("population must contain at least one member")]
    EmptyMembers,
    #[error("population member at index {index} has an empty process_id")]
    EmptyProcessId { index: usize },
    #[error("population contains duplicate process_id {process_id}")]
    DuplicateProcessId { process_id: String },
    #[error("failed to serialize population manifest: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Debug, Error)]
pub enum PopulationRegistrationError {
    #[error("invalid population manifest: {0}")]
    Manifest(#[from] PopulationManifestError),
    #[error("population persistence failed: {0}")]
    Persistence(#[from] StorageError),
}

#[derive(Debug, Error)]
pub enum PopulationImportError {
    #[error("invalid population manifest: {0}")]
    Manifest(#[from] PopulationManifestError),
    #[error("population registration failed: {0}")]
    Registration(#[from] PopulationRegistrationError),
    #[error("population import batch failed: {0}")]
    Batch(#[source] StorageError),
    #[error("failed to update member {process_id}: {source}")]
    MemberStatus {
        process_id: String,
        #[source]
        source: StorageError,
    },
}

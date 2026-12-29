use crate::ProcessImport;
use crate::ports::{
    AmendmentSource, BidSource, ContractSource, DocumentSource, ExecutionSource, ImportReceipt,
    ImportRepository, PaaSource, PaymentSource, ProcessSource, StorageError, TendererSource,
};
use thiserror::Error;

use super::fetch::{
    import_process_by_code_with_relations, import_process_page, import_process_page_with_relations,
};
use super::relations::import_process_rows_with_relations;

#[derive(Debug, Error)]
pub enum ImportPersistenceError {
    #[error("import failed: {0}")]
    Import(#[source] anyhow::Error),
    #[error("persistence failed: {0}")]
    Persistence(#[source] StorageError),
}

/// Resultado de una importación que también fue persistida.
#[derive(Debug)]
pub struct PersistedImport {
    pub import: ProcessImport,
    pub receipt: ImportReceipt,
}

/// Persiste un paquete de importación a través del puerto de almacenamiento.
///
/// El llamador no necesita conocer qué adaptador implementa `ImportRepository`.
pub async fn persist_import<R: ImportRepository + ?Sized>(
    repository: &R,
    import: &ProcessImport,
) -> Result<ImportReceipt, StorageError> {
    let import_batch_id = repository.create_import_batch(None, "secop-import").await?;
    let receipt = persist_import_in_batch(repository, import, import_batch_id).await?;
    let batch_status = if receipt.status == "persisted_with_quality_issues" {
        "completed_with_issues"
    } else {
        "completed"
    };
    repository
        .complete_import_batch(import_batch_id, batch_status)
        .await?;
    Ok(receipt)
}

pub async fn persist_import_in_batch<R: ImportRepository + ?Sized>(
    repository: &R,
    import: &ProcessImport,
    import_batch_id: i64,
) -> Result<ImportReceipt, StorageError> {
    repository.persist_import(import, import_batch_id).await
}

/// Importa una página básica y la persiste.
pub async fn import_and_persist_page<S, R>(
    source: &S,
    repository: &R,
    offset: u64,
    limit: u32,
) -> Result<PersistedImport, ImportPersistenceError>
where
    S: ProcessSource,
    R: ImportRepository + ?Sized,
{
    let import = import_process_page(source, offset, limit)
        .await
        .map_err(ImportPersistenceError::Import)?;
    let receipt = persist_import(repository, &import)
        .await
        .map_err(ImportPersistenceError::Persistence)?;
    Ok(PersistedImport { import, receipt })
}

/// Importa una página con sus relaciones y la persiste.
pub async fn import_and_persist_page_with_relations<S, R>(
    source: &S,
    repository: &R,
    offset: u64,
    limit: u32,
) -> Result<PersistedImport, ImportPersistenceError>
where
    S: ProcessSource
        + BidSource
        + ContractSource
        + TendererSource
        + AmendmentSource
        + ExecutionSource
        + PaymentSource
        + PaaSource
        + DocumentSource
        + Sync,
    R: ImportRepository + ?Sized,
{
    let import = import_process_page_with_relations(source, offset, limit)
        .await
        .map_err(ImportPersistenceError::Import)?;
    let receipt = persist_import(repository, &import)
        .await
        .map_err(ImportPersistenceError::Persistence)?;
    Ok(PersistedImport { import, receipt })
}

/// Enriquece y persiste filas ya obtenidas por el adaptador de entrada.
///
/// Esta variante permite que un handler conserve el mapeo específico de
/// errores de entrada (por ejemplo, 404 cuando el proceso no existe) antes de
/// delegar la orquestación de relaciones y persistencia a application.
pub async fn import_and_persist_rows_with_relations<S, R>(
    source: &S,
    rows: Vec<domain::RawSecopProcess>,
    repository: &R,
) -> Result<PersistedImport, ImportPersistenceError>
where
    S: ProcessSource
        + BidSource
        + ContractSource
        + TendererSource
        + AmendmentSource
        + ExecutionSource
        + PaymentSource
        + PaaSource
        + DocumentSource
        + Sync,
    R: ImportRepository + ?Sized,
{
    let import = import_process_rows_with_relations(source, rows)
        .await
        .map_err(ImportPersistenceError::Import)?;
    let receipt = persist_import(repository, &import)
        .await
        .map_err(ImportPersistenceError::Persistence)?;
    Ok(PersistedImport { import, receipt })
}

/// Importa un proceso por código, incluyendo relaciones, y lo persiste.
pub async fn import_and_persist_process_by_code_with_relations<S, R>(
    source: &S,
    repository: &R,
    code: &str,
) -> Result<PersistedImport, ImportPersistenceError>
where
    S: ProcessSource
        + BidSource
        + ContractSource
        + TendererSource
        + AmendmentSource
        + ExecutionSource
        + PaymentSource
        + PaaSource
        + DocumentSource
        + Sync,
    R: ImportRepository + ?Sized,
{
    let import = import_process_by_code_with_relations(source, code)
        .await
        .map_err(ImportPersistenceError::Import)?;
    let receipt = persist_import(repository, &import)
        .await
        .map_err(ImportPersistenceError::Persistence)?;
    Ok(PersistedImport { import, receipt })
}

/// Importa un proceso y lo asocia a un batch ya creado, usado por la
/// importación de poblaciones que genera varios import_runs.
pub async fn import_and_persist_process_by_code_with_relations_in_batch<S, R>(
    source: &S,
    repository: &R,
    code: &str,
    import_batch_id: i64,
) -> Result<PersistedImport, ImportPersistenceError>
where
    S: ProcessSource
        + BidSource
        + ContractSource
        + TendererSource
        + AmendmentSource
        + ExecutionSource
        + PaymentSource
        + PaaSource
        + DocumentSource
        + Sync,
    R: ImportRepository + ?Sized,
{
    let import = import_process_by_code_with_relations(source, code)
        .await
        .map_err(ImportPersistenceError::Import)?;
    let receipt = persist_import_in_batch(repository, &import, import_batch_id)
        .await
        .map_err(ImportPersistenceError::Persistence)?;
    Ok(PersistedImport { import, receipt })
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use domain::{OcdsPackage, OcdsPublisher};

    use super::*;
    use crate::adapt_relations::ProcessRelations;
    use crate::import_processes::{ImportTimings, RawImportData};

    struct RecordingRepository {
        receipt: ImportReceipt,
    }

    #[async_trait]
    impl ImportRepository for RecordingRepository {
        async fn create_import_batch(
            &self,
            _population_id: Option<i64>,
            _command: &str,
        ) -> Result<i64, StorageError> {
            Ok(self.receipt.import_batch_id)
        }

        async fn persist_import(
            &self,
            _import: &ProcessImport,
            _import_batch_id: i64,
        ) -> Result<ImportReceipt, StorageError> {
            Ok(self.receipt.clone())
        }

        async fn complete_import_batch(
            &self,
            _import_batch_id: i64,
            _status: &str,
        ) -> Result<(), StorageError> {
            Ok(())
        }
    }

    fn empty_import() -> ProcessImport {
        ProcessImport {
            package: OcdsPackage {
                uri: "https://example.test/package".to_owned(),
                version: "1.0".to_owned(),
                published_date: "2026-01-01T00:00:00Z".to_owned(),
                publisher: OcdsPublisher {
                    name: "test".to_owned(),
                    uri: "https://example.test".to_owned(),
                },
                license: "https://example.test/license".to_owned(),
                extensions: Vec::new(),
                releases: Vec::new(),
            },
            rejections: Vec::new(),
            imported_rows: 0,
            quality_reports: Vec::new(),
            quarantine: Vec::new(),
            relation_errors: Vec::new(),
            raw: RawImportData {
                processes: Vec::new(),
                relations: ProcessRelations::default(),
            },
            timings: ImportTimings::default(),
        }
    }

    #[tokio::test]
    async fn delegates_persistence_to_the_repository_port() {
        let expected = ImportReceipt {
            import_id: 42,
            import_batch_id: 7,
            status: "completed".to_owned(),
            raw_records: 1,
            release_count: 1,
            quality_report_count: 1,
            rejection_count: 0,
        };
        let repository = RecordingRepository {
            receipt: expected.clone(),
        };

        let actual = persist_import(&repository, &empty_import())
            .await
            .expect("persistence should succeed");

        assert_eq!(actual.import_id, expected.import_id);
        assert_eq!(actual.status, expected.status);
        assert_eq!(actual.release_count, expected.release_count);
    }
}

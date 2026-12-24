use application::StorageError;
use domain::{RawSecopDocument, RawSecopProcess};
use serde::Serialize;
use sqlx::{Postgres, Row, Transaction};

use crate::postgres::helpers::content_hash;
use crate::postgres::{PostgresRepository, SOURCE};

impl PostgresRepository {
    async fn ensure_data_source(
        tx: &mut Transaction<'_, Postgres>,
        dataset_id: &str,
    ) -> Result<(), StorageError> {
        sqlx::query(
            r#"
            INSERT INTO data_sources
                (source, dataset_id, quality_status, last_observed_at)
            VALUES ($1, $2, 'observed', NOW())
            ON CONFLICT (source, dataset_id)
            DO UPDATE SET last_observed_at = NOW()
            "#,
        )
        .bind(SOURCE)
        .bind(dataset_id)
        .execute(&mut **tx)
        .await
        .map_err(|error| StorageError::new(format!("failed to register data source: {error}")))?;
        Ok(())
    }

    pub(super) async fn insert_raw<T: Serialize>(
        tx: &mut Transaction<'_, Postgres>,
        import_id: i64,
        dataset_id: &str,
        record_key: &str,
        record: &T,
    ) -> Result<i64, StorageError> {
        Self::ensure_data_source(tx, dataset_id).await?;
        let payload = serde_json::to_value(record).map_err(|error| {
            StorageError::new(format!("failed to serialize raw record: {error}"))
        })?;
        let content_hash = content_hash(&payload)?;
        let row = sqlx::query(
            r#"
            INSERT INTO raw_records
                (import_run_id, source, dataset_id, record_key, content_hash, payload)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (import_run_id, dataset_id, record_key, content_hash)
            DO UPDATE SET payload = EXCLUDED.payload
            RETURNING id
            "#,
        )
        .bind(import_id)
        .bind(SOURCE)
        .bind(dataset_id)
        .bind(record_key)
        .bind(content_hash)
        .bind(payload)
        .fetch_one(&mut **tx)
        .await
        .map_err(|error| StorageError::new(format!("failed to persist raw record: {error}")))?;

        row.try_get("id")
            .map_err(|error| StorageError::new(format!("failed to read raw record id: {error}")))
    }

    pub(super) async fn insert_normalized<T: Serialize>(
        tx: &mut Transaction<'_, Postgres>,
        import_id: i64,
        entity_type: &str,
        entity_key: &str,
        process_id: Option<&str>,
        contract_id: Option<&str>,
        raw_record_id: i64,
        record: &T,
    ) -> Result<(), StorageError> {
        let payload = serde_json::to_value(record).map_err(|error| {
            StorageError::new(format!("failed to serialize normalized record: {error}"))
        })?;
        let content_hash = content_hash(&payload)?;
        sqlx::query(
            r#"
            INSERT INTO normalized_records
                (source, entity_type, entity_key, process_id, contract_id,
                 import_run_id, raw_record_id, content_hash, payload)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (source, entity_type, entity_key)
            DO UPDATE SET
                process_id = EXCLUDED.process_id,
                contract_id = EXCLUDED.contract_id,
                import_run_id = EXCLUDED.import_run_id,
                raw_record_id = EXCLUDED.raw_record_id,
                content_hash = EXCLUDED.content_hash,
                payload = EXCLUDED.payload,
                updated_at = NOW()
            "#,
        )
        .bind(SOURCE)
        .bind(entity_type)
        .bind(entity_key)
        .bind(process_id)
        .bind(contract_id)
        .bind(import_id)
        .bind(raw_record_id)
        .bind(content_hash.clone())
        .bind(payload.clone())
        .execute(&mut **tx)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to persist normalized record: {error}"))
        })?;

        sqlx::query(
            r#"
            INSERT INTO normalized_record_versions
                (source, entity_type, entity_key, process_id, contract_id,
                 import_run_id, raw_record_id, content_hash, payload)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (import_run_id, source, entity_type, entity_key, content_hash)
            DO NOTHING
            "#,
        )
        .bind(SOURCE)
        .bind(entity_type)
        .bind(entity_key)
        .bind(process_id)
        .bind(contract_id)
        .bind(import_id)
        .bind(raw_record_id)
        .bind(content_hash)
        .bind(payload)
        .execute(&mut **tx)
        .await
        .map_err(|error| {
            StorageError::new(format!(
                "failed to persist normalized record version: {error}"
            ))
        })?;

        Ok(())
    }

    pub(super) async fn insert_process(
        tx: &mut Transaction<'_, Postgres>,
        import_id: i64,
        process: &RawSecopProcess,
        raw_record_id: i64,
    ) -> Result<(), StorageError> {
        let Some(process_id) = process.id_del_proceso.as_deref() else {
            return Ok(());
        };
        let payload = serde_json::to_value(process).map_err(|error| {
            StorageError::new(format!("failed to serialize normalized process: {error}"))
        })?;
        let content_hash = content_hash(&payload)?;
        let portfolio_id = process
            .id_del_portafolio
            .as_deref()
            .or(process.id_portafolio.as_deref());
        let ocid = format!("ocds-k50g02-{}", portfolio_id.unwrap_or(process_id));

        sqlx::query(
            r#"
            INSERT INTO processes
                (source, process_id, portfolio_id, ocid, raw_record_id, normalized_payload)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (source, process_id)
            DO UPDATE SET
                portfolio_id = EXCLUDED.portfolio_id,
                ocid = EXCLUDED.ocid,
                raw_record_id = EXCLUDED.raw_record_id,
                normalized_payload = EXCLUDED.normalized_payload,
                last_seen_at = NOW()
            "#,
        )
        .bind(SOURCE)
        .bind(process_id)
        .bind(portfolio_id)
        .bind(&ocid)
        .bind(raw_record_id)
        .bind(payload.clone())
        .execute(&mut **tx)
        .await
        .map_err(|error| StorageError::new(format!("failed to persist process: {error}")))?;

        sqlx::query(
            r#"
            INSERT INTO process_versions
                (source, process_id, portfolio_id, ocid, import_run_id,
                 raw_record_id, content_hash, normalized_payload, publication_date,
                 modality_raw, modality_normalized)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            ON CONFLICT (source, process_id, content_hash, import_run_id)
            DO NOTHING
            "#,
        )
        .bind(SOURCE)
        .bind(process_id)
        .bind(portfolio_id)
        .bind(&ocid)
        .bind(import_id)
        .bind(raw_record_id)
        .bind(content_hash)
        .bind(payload)
        .bind(process.fecha_de_publicacion_del.as_deref())
        .bind(process.modalidad_de_contratacion.as_deref())
        .bind(process.modalidad_de_contratacion.as_deref())
        .execute(&mut **tx)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to persist process version: {error}"))
        })?;

        Ok(())
    }

    pub(super) async fn insert_document(
        tx: &mut Transaction<'_, Postgres>,
        import_id: i64,
        document: &RawSecopDocument,
    ) -> Result<(), StorageError> {
        let Some(document_id) = document.id_documento.as_deref().or(document
            .url_descarga_documento
            .as_ref()
            .map(|url| url.as_str()))
        else {
            return Ok(());
        };
        let metadata = serde_json::to_value(document).map_err(|error| {
            StorageError::new(format!("failed to serialize document metadata: {error}"))
        })?;
        let metadata_hash = content_hash(&metadata)?;
        let source_url = document
            .url_descarga_documento
            .as_ref()
            .map(|url| url.as_str());

        sqlx::query(
            r#"
            INSERT INTO documents
                (source, document_id, process_id, contract_id, source_url, metadata)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (source, document_id)
            DO UPDATE SET
                process_id = EXCLUDED.process_id,
                contract_id = EXCLUDED.contract_id,
                source_url = EXCLUDED.source_url,
                metadata = EXCLUDED.metadata,
                last_seen_at = NOW()
            "#,
        )
        .bind(SOURCE)
        .bind(document_id)
        .bind(document.proceso.as_deref())
        .bind(document.n_mero_de_contrato.as_deref())
        .bind(source_url)
        .bind(metadata.clone())
        .execute(&mut **tx)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to persist document metadata: {error}"))
        })?;

        sqlx::query(
            r#"
            INSERT INTO document_versions
                (source, document_id, import_run_id, process_id, contract_id,
                 content_hash, source_url, metadata)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (source, document_id, content_hash, import_run_id)
            DO NOTHING
            "#,
        )
        .bind(SOURCE)
        .bind(document_id)
        .bind(import_id)
        .bind(document.proceso.as_deref())
        .bind(document.n_mero_de_contrato.as_deref())
        .bind(metadata_hash)
        .bind(source_url)
        .bind(metadata)
        .execute(&mut **tx)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to persist document version: {error}"))
        })?;

        Ok(())
    }
}

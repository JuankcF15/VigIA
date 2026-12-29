mod records;
mod relations;

use application::{ImportReceipt, ImportRepository, ProcessImport, StorageError};
use async_trait::async_trait;
use sqlx::Row;

use crate::postgres::helpers::content_hash;
use crate::postgres::{PostgresRepository, SOURCE};

use self::relations::{persist_entity_links, persist_relations};

#[async_trait]
impl ImportRepository for PostgresRepository {
    async fn create_import_batch(
        &self,
        population_id: Option<i64>,
        command: &str,
    ) -> Result<i64, StorageError> {
        let row = sqlx::query(
            r#"
            INSERT INTO import_batches (source, population_id, command, status)
            VALUES ($1, $2, $3, 'started')
            RETURNING id
            "#,
        )
        .bind(SOURCE)
        .bind(population_id)
        .bind(command)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StorageError::new(format!("failed to create import batch: {error}")))?;
        row.try_get("id")
            .map_err(|error| StorageError::new(format!("failed to read import batch id: {error}")))
    }

    async fn persist_import(
        &self,
        import: &ProcessImport,
        import_batch_id: i64,
    ) -> Result<ImportReceipt, StorageError> {
        let requested_process_id = import
            .raw
            .processes
            .first()
            .and_then(|process| process.id_del_proceso.as_deref());
        let mut tx = self.pool.begin().await.map_err(|error| {
            StorageError::new(format!("failed to begin import transaction: {error}"))
        })?;

        let row = sqlx::query(
            "INSERT INTO import_runs (source, requested_process_id, import_batch_id, status, command, options) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
        )
        .bind(SOURCE)
        .bind(requested_process_id)
        .bind(import_batch_id)
        .bind("started")
        .bind("secop-import")
        .bind(serde_json::json!({}))
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| StorageError::new(format!("failed to create import run: {error}")))?;
        let import_id: i64 = row
            .try_get("id")
            .map_err(|error| StorageError::new(format!("failed to read import run id: {error}")))?;

        let mut raw_records = 0;
        for process in &import.raw.processes {
            let key = process
                .id_del_proceso
                .as_deref()
                .unwrap_or("row-without-process-id");
            let raw_id =
                PostgresRepository::insert_raw(&mut tx, import_id, "secop-processes", key, process)
                    .await?;
            PostgresRepository::insert_process(&mut tx, import_id, process, raw_id).await?;
            raw_records += 1;
        }

        raw_records += persist_relations(&mut tx, import_id, &import.raw.relations).await?;
        persist_entity_links(
            &mut tx,
            import_id,
            &import.raw.processes,
            &import.raw.relations,
        )
        .await?;

        for release in &import.package.releases {
            let payload = serde_json::to_value(release).map_err(|error| {
                StorageError::new(format!("failed to serialize OCDS release: {error}"))
            })?;
            let source_hash = content_hash(&payload)?;
            sqlx::query(
                r#"
                INSERT INTO ocds_release_versions
                    (source, ocid, release_id, import_run_id, source_hash, payload, published_date)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                ON CONFLICT (source, release_id, source_hash, import_run_id)
                DO NOTHING
                "#,
            )
            .bind(SOURCE)
            .bind(&release.ocid)
            .bind(&release.id)
            .bind(import_id)
            .bind(source_hash.clone())
            .bind(payload.clone())
            .bind(&release.date)
            .execute(&mut *tx)
            .await
            .map_err(|error| {
                StorageError::new(format!("failed to persist OCDS release version: {error}"))
            })?;

            sqlx::query(
                r#"
                INSERT INTO ocds_releases
                    (source, ocid, release_id, import_run_id, source_hash, payload, published_date)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
                ON CONFLICT (source, release_id)
                DO UPDATE SET
                    ocid = EXCLUDED.ocid,
                    import_run_id = EXCLUDED.import_run_id,
                    source_hash = EXCLUDED.source_hash,
                    payload = EXCLUDED.payload,
                    published_date = EXCLUDED.published_date
                "#,
            )
            .bind(SOURCE)
            .bind(&release.ocid)
            .bind(&release.id)
            .bind(import_id)
            .bind(source_hash)
            .bind(payload)
            .bind(&release.date)
            .execute(&mut *tx)
            .await
            .map_err(|error| {
                StorageError::new(format!("failed to persist OCDS release: {error}"))
            })?;
        }

        for report in &import.quality_reports {
            let payload = serde_json::to_value(report).map_err(|error| {
                StorageError::new(format!("failed to serialize quality report: {error}"))
            })?;
            sqlx::query(
                r#"INSERT INTO quality_reports
                    (import_run_id, dataset_id, scanned_rows, accepted_rows, flagged_rows,
                     rejected_rows, quarantined_rows, payload)
                   VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
            )
            .bind(import_id)
            .bind(&report.dataset_id)
            .bind(report.scanned_rows as i64)
            .bind(report.accepted_rows as i64)
            .bind(report.flagged_rows as i64)
            .bind(report.rejected_rows as i64)
            .bind(report.quarantined_rows as i64)
            .bind(payload)
            .execute(&mut *tx)
            .await
            .map_err(|error| {
                StorageError::new(format!("failed to persist quality report: {error}"))
            })?;
        }

        for record in &import.quarantine {
            let payload = serde_json::to_value(record).map_err(|error| {
                StorageError::new(format!("failed to serialize quality record: {error}"))
            })?;
            let issue_codes = serde_json::to_value(
                record
                    .issues
                    .iter()
                    .map(|issue| issue.code.as_str())
                    .collect::<Vec<_>>(),
            )
            .map_err(|error| {
                StorageError::new(format!("failed to serialize issue codes: {error}"))
            })?;
            sqlx::query(
                r#"INSERT INTO quality_records
                    (import_run_id, dataset_id, row_index, disposition, issue_codes, payload)
                   VALUES ($1, $2, $3, $4, $5, $6)"#,
            )
            .bind(import_id)
            .bind(&record.dataset_id)
            .bind(record.row_index as i64)
            .bind(
                serde_json::to_string(&record.disposition).unwrap_or_else(|_| "unknown".to_owned()),
            )
            .bind(issue_codes)
            .bind(payload)
            .execute(&mut *tx)
            .await
            .map_err(|error| {
                StorageError::new(format!("failed to persist quarantine record: {error}"))
            })?;
        }

        for rejection in &import.rejections {
            sqlx::query(
                "INSERT INTO import_rejections (import_run_id, row_index, error_message, stage) VALUES ($1, $2, $3, $4)",
            )
            .bind(import_id)
            .bind(rejection.row_index as i64)
            .bind(&rejection.error)
            .bind("adaptation")
            .execute(&mut *tx)
            .await
            .map_err(|error| {
                StorageError::new(format!("failed to persist import rejection: {error}"))
            })?;
        }

        let status = if import.rejections.is_empty() && import.quarantine.is_empty() {
            "persisted"
        } else {
            "persisted_with_quality_issues"
        };
        sqlx::query("UPDATE import_runs SET status = $1, completed_at = NOW() WHERE id = $2")
            .bind(status)
            .bind(import_id)
            .execute(&mut *tx)
            .await
            .map_err(|error| {
                StorageError::new(format!("failed to complete import run: {error}"))
            })?;

        tx.commit()
            .await
            .map_err(|error| StorageError::new(format!("failed to commit import: {error}")))?;

        Ok(ImportReceipt {
            import_id,
            import_batch_id,
            status: status.to_owned(),
            raw_records,
            release_count: import.package.releases.len(),
            quality_report_count: import.quality_reports.len(),
            rejection_count: import.rejections.len(),
        })
    }

    async fn complete_import_batch(
        &self,
        import_batch_id: i64,
        status: &str,
    ) -> Result<(), StorageError> {
        let result = sqlx::query(
            "UPDATE import_batches SET status = $1, completed_at = NOW() WHERE id = $2",
        )
        .bind(status)
        .bind(import_batch_id)
        .execute(&self.pool)
        .await
        .map_err(|error| StorageError::new(format!("failed to complete import batch: {error}")))?;
        if result.rows_affected() != 1 {
            return Err(StorageError::new(format!(
                "import batch {import_batch_id} was not found"
            )));
        }
        Ok(())
    }
}

use application::{AnalysisDataSource, AnalysisDataset, AnalysisScope, StorageError};
use async_trait::async_trait;
use domain::OcdsRelease;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::Row;

use super::{PostgresRepository, SOURCE};

#[async_trait]
impl AnalysisDataSource for PostgresRepository {
    async fn load_analysis_dataset(
        &self,
        scope: &AnalysisScope,
    ) -> Result<AnalysisDataset, StorageError> {
        let (rows, population_id, import_run_id, import_batch_id) = match scope {
            AnalysisScope::Package => {
                return Err(StorageError::new(
                    "package scope requires a static analysis data source",
                ));
            }
            AnalysisScope::Process {
                process_id,
                import_run_id,
            } => {
                let rows = sqlx::query(
                    r#"
                    SELECT DISTINCT r.payload
                    FROM process_versions p
                    JOIN ocds_release_versions r
                      ON r.source = p.source
                     AND r.ocid = p.ocid
                     AND r.import_run_id = p.import_run_id
                    WHERE p.source = $1
                      AND p.process_id = $2
                      AND p.import_run_id = $3
                    ORDER BY r.payload
                    "#,
                )
                .bind(SOURCE)
                .bind(process_id)
                .bind(import_run_id)
                .fetch_all(&self.pool)
                .await
                .map_err(|error| {
                    StorageError::new(format!("failed to load process analysis data: {error}"))
                })?;
                (rows, None, Some(*import_run_id), None)
            }
            AnalysisScope::Population {
                population_id,
                import_batch_id,
            } => {
                let rows = sqlx::query(
                    r#"
                    SELECT DISTINCT r.payload
                    FROM population_members pm
                    JOIN processes p
                      ON p.source = pm.source
                     AND p.process_id = pm.process_id
                    JOIN ocds_release_versions r
                      ON r.source = p.source
                     AND r.ocid = p.ocid
                    JOIN import_runs ir
                      ON ir.id = r.import_run_id
                    JOIN import_batches ib
                      ON ib.id = ir.import_batch_id
                    WHERE pm.population_id = $1
                      AND pm.inclusion_status = 'included'
                      AND ir.import_batch_id = $2
                      AND ib.population_id = pm.population_id
                    ORDER BY r.payload
                    "#,
                )
                .bind(population_id)
                .bind(import_batch_id)
                .fetch_all(&self.pool)
                .await
                .map_err(|error| {
                    StorageError::new(format!("failed to load population analysis data: {error}"))
                })?;
                (rows, Some(*population_id), None, Some(*import_batch_id))
            }
        };

        let releases = rows
            .into_iter()
            .map(|row| {
                let payload: Value = row.try_get("payload").map_err(|error| {
                    StorageError::new(format!("failed to read OCDS analysis payload: {error}"))
                })?;
                serde_json::from_value(payload).map_err(|error| {
                    StorageError::new(format!(
                        "failed to deserialize OCDS analysis release: {error}"
                    ))
                })
            })
            .collect::<Result<Vec<OcdsRelease>, StorageError>>()?;

        if releases.is_empty() {
            return Err(StorageError::new(
                "analysis scope did not resolve any OCDS releases",
            ));
        }

        let snapshot_payload = serde_json::to_vec(&releases).map_err(|error| {
            StorageError::new(format!("failed to hash analysis snapshot: {error}"))
        })?;
        let data_snapshot_hash = Some(format!("sha256:{:x}", Sha256::digest(snapshot_payload)));

        Ok(AnalysisDataset {
            releases,
            population_id,
            import_run_id,
            import_batch_id,
            data_snapshot_hash,
        })
    }
}

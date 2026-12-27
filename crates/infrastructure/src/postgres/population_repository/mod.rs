use application::{PopulationRepository, StorageError};
use async_trait::async_trait;
use serde_json::Value;
use sqlx::Row;

use crate::postgres::{PostgresRepository, SOURCE};

#[async_trait]
impl PopulationRepository for PostgresRepository {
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
    ) -> Result<i64, StorageError> {
        if let Some(row) = sqlx::query(
            r#"
            INSERT INTO evaluation_populations
                (name, version, description, criteria, valid_from, valid_to,
                 manifest_hash, metadata)
            VALUES ($1, $2, $3, $4, $5::date, $6::date, $7, $8)
            ON CONFLICT (name, version) DO NOTHING
            RETURNING id
            "#,
        )
        .bind(name)
        .bind(version)
        .bind(description)
        .bind(criteria)
        .bind(valid_from)
        .bind(valid_to)
        .bind(manifest_hash)
        .bind(metadata)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to register evaluation population: {error}"))
        })? {
            return row.try_get("id").map_err(|error| {
                StorageError::new(format!("failed to read population id: {error}"))
            });
        }

        let row = sqlx::query(
            "SELECT id, manifest_hash FROM evaluation_populations WHERE name = $1 AND version = $2",
        )
        .bind(name)
        .bind(version)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to read existing population: {error}"))
        })?;
        let existing_hash: Option<String> = row.try_get("manifest_hash").map_err(|error| {
            StorageError::new(format!("failed to read population hash: {error}"))
        })?;
        if existing_hash.as_deref() != Some(manifest_hash) {
            return Err(StorageError::new(format!(
                "population {name}:{version} already exists with a different manifest hash"
            )));
        }
        row.try_get("id")
            .map_err(|error| StorageError::new(format!("failed to read population id: {error}")))
    }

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
    ) -> Result<(), StorageError> {
        sqlx::query(
            r#"
            INSERT INTO population_members
                (population_id, source, process_id, inclusion_status, modality_raw,
                 modality_normalized, subtype, publication_date, import_status,
                 metadata)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending', $9)
            ON CONFLICT (population_id, source, process_id) DO NOTHING
            "#,
        )
        .bind(population_id)
        .bind(SOURCE)
        .bind(process_id)
        .bind(inclusion_status)
        .bind(modality_raw)
        .bind(modality_normalized)
        .bind(subtype)
        .bind(publication_date)
        .bind(metadata)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to register population member: {error}"))
        })?;
        Ok(())
    }

    async fn update_population_member_import_status(
        &self,
        population_id: i64,
        process_id: &str,
        import_status: &str,
        quality_status: Option<&str>,
        reason: Option<&str>,
        metadata: Value,
    ) -> Result<(), StorageError> {
        let result = sqlx::query(
            r#"
            UPDATE population_members
            SET import_status = $3,
                quality_status = $4,
                reason = $5,
                metadata = $6,
                updated_at = NOW()
            WHERE population_id = $1 AND source = $2 AND process_id = $7
            "#,
        )
        .bind(population_id)
        .bind(SOURCE)
        .bind(import_status)
        .bind(quality_status)
        .bind(reason)
        .bind(metadata)
        .bind(process_id)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to update population member: {error}"))
        })?;
        if result.rows_affected() != 1 {
            return Err(StorageError::new(format!(
                "population member {process_id} was not registered"
            )));
        }
        Ok(())
    }
}

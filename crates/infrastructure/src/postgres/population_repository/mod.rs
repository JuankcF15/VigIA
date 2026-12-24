use application::{PopulationRepository, StorageError};
use async_trait::async_trait;
use serde_json::Value;
use sqlx::Row;

use crate::postgres::{PostgresRepository, SOURCE};

#[async_trait]
impl PopulationRepository for PostgresRepository {
    async fn upsert_population(
        &self,
        name: &str,
        version: &str,
        description: Option<&str>,
        criteria: Value,
        valid_from: Option<&str>,
        valid_to: Option<&str>,
    ) -> Result<i64, StorageError> {
        let row = sqlx::query(
            r#"
            INSERT INTO evaluation_populations
                (name, version, description, criteria, valid_from, valid_to)
            VALUES ($1, $2, $3, $4, $5::date, $6::date)
            ON CONFLICT (name, version)
            DO UPDATE SET
                description = EXCLUDED.description,
                criteria = EXCLUDED.criteria,
                valid_from = EXCLUDED.valid_from,
                valid_to = EXCLUDED.valid_to
            RETURNING id
            "#,
        )
        .bind(name)
        .bind(version)
        .bind(description)
        .bind(criteria)
        .bind(valid_from)
        .bind(valid_to)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to persist evaluation population: {error}"))
        })?;
        row.try_get("id")
            .map_err(|error| StorageError::new(format!("failed to read population id: {error}")))
    }

    async fn upsert_population_member(
        &self,
        population_id: i64,
        process_id: &str,
        inclusion_status: &str,
        modality_raw: Option<&str>,
        modality_normalized: Option<&str>,
        subtype: Option<&str>,
        publication_date: Option<&str>,
        quality_status: Option<&str>,
        reason: Option<&str>,
        metadata: Value,
    ) -> Result<(), StorageError> {
        sqlx::query(
            r#"
            INSERT INTO population_members
                (population_id, source, process_id, inclusion_status, modality_raw,
                 modality_normalized, subtype, publication_date, quality_status, reason, metadata)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            ON CONFLICT (population_id, source, process_id)
            DO UPDATE SET
                inclusion_status = EXCLUDED.inclusion_status,
                modality_raw = EXCLUDED.modality_raw,
                modality_normalized = EXCLUDED.modality_normalized,
                subtype = EXCLUDED.subtype,
                publication_date = EXCLUDED.publication_date,
                quality_status = EXCLUDED.quality_status,
                reason = EXCLUDED.reason,
                metadata = EXCLUDED.metadata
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
        .bind(quality_status)
        .bind(reason)
        .bind(metadata)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to persist population member: {error}"))
        })?;
        Ok(())
    }
}

use application::{AnalysisRepository, StorageError};
use async_trait::async_trait;
use serde_json::Value;
use sqlx::Row;

use crate::postgres::{PostgresRepository, SOURCE};

#[async_trait]
impl AnalysisRepository for PostgresRepository {
    async fn upsert_indicator_definition(
        &self,
        indicator_id: &str,
        version: &str,
        name: &str,
        origin: &str,
        ocp_reference: Option<&str>,
        priority: Option<&str>,
        scope: &str,
        unit: &str,
        stage: &str,
        formula: Option<&str>,
        data_requirements: Value,
        dependencies: Value,
        status: &str,
    ) -> Result<(), StorageError> {
        sqlx::query(
            r#"
            INSERT INTO indicator_definitions
                (indicator_id, version, name, origin, ocp_reference, priority, scope,
                 unit, stage, formula, data_requirements, dependencies, status)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            ON CONFLICT (indicator_id, version)
            DO UPDATE SET
                name = EXCLUDED.name,
                origin = EXCLUDED.origin,
                ocp_reference = EXCLUDED.ocp_reference,
                priority = EXCLUDED.priority,
                scope = EXCLUDED.scope,
                unit = EXCLUDED.unit,
                stage = EXCLUDED.stage,
                formula = EXCLUDED.formula,
                data_requirements = EXCLUDED.data_requirements,
                dependencies = EXCLUDED.dependencies,
                status = EXCLUDED.status
            "#,
        )
        .bind(indicator_id)
        .bind(version)
        .bind(name)
        .bind(origin)
        .bind(ocp_reference)
        .bind(priority)
        .bind(scope)
        .bind(unit)
        .bind(stage)
        .bind(formula)
        .bind(data_requirements)
        .bind(dependencies)
        .bind(status)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to persist indicator definition: {error}"))
        })?;
        Ok(())
    }

    async fn create_analysis_run(
        &self,
        ocid: Option<&str>,
        release_id: Option<&str>,
        engine: &str,
        engine_version: Option<&str>,
        status: &str,
        parameters: Value,
        import_run_id: Option<i64>,
        import_batch_id: Option<i64>,
        population_id: Option<i64>,
        data_snapshot_hash: Option<&str>,
        code_version: Option<&str>,
        configuration_hash: Option<&str>,
    ) -> Result<i64, StorageError> {
        let row = sqlx::query(
            r#"
            INSERT INTO analysis_runs
                (source, ocid, release_id, engine, engine_version, status, parameters,
                 import_run_id, import_batch_id, population_id, data_snapshot_hash, code_version, configuration_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            RETURNING id
            "#,
        )
        .bind(SOURCE)
        .bind(ocid)
        .bind(release_id)
        .bind(engine)
        .bind(engine_version)
        .bind(status)
        .bind(parameters)
        .bind(import_run_id)
        .bind(import_batch_id)
        .bind(population_id)
        .bind(data_snapshot_hash)
        .bind(code_version)
        .bind(configuration_hash)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| StorageError::new(format!("failed to persist analysis run: {error}")))?;
        row.try_get("id")
            .map_err(|error| StorageError::new(format!("failed to read analysis run id: {error}")))
    }

    async fn persist_indicator_result(
        &self,
        analysis_run_id: i64,
        indicator_id: &str,
        indicator_version: Option<&str>,
        status: &str,
        unit_key: Option<&str>,
        formula_version: Option<&str>,
        source_process_id: Option<&str>,
        source_contract_id: Option<&str>,
        denominator: Option<f64>,
        comparison_group: Value,
        inputs: Value,
        threshold: Value,
        result: Value,
        limitations: Value,
        population_id: Option<i64>,
    ) -> Result<i64, StorageError> {
        let row = sqlx::query(
            r#"
            INSERT INTO indicator_results
                (analysis_run_id, indicator_id, indicator_version, status, result,
                 population_id, source_process_id, source_contract_id, unit_key,
                 formula_version, denominator, comparison_group, inputs, threshold, limitations)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            RETURNING id
            "#,
        )
        .bind(analysis_run_id)
        .bind(indicator_id)
        .bind(indicator_version)
        .bind(status)
        .bind(result)
        .bind(population_id)
        .bind(source_process_id)
        .bind(source_contract_id)
        .bind(unit_key)
        .bind(formula_version)
        .bind(denominator)
        .bind(comparison_group)
        .bind(inputs)
        .bind(threshold)
        .bind(limitations)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to persist indicator result: {error}"))
        })?;
        row.try_get("id").map_err(|error| {
            StorageError::new(format!("failed to read indicator result id: {error}"))
        })
    }

    async fn persist_evidence_citation(
        &self,
        indicator_result_id: i64,
        document_source: Option<&str>,
        document_id: Option<&str>,
        page_start: Option<i32>,
        page_end: Option<i32>,
        fragment: Option<&str>,
        citation: Value,
    ) -> Result<(), StorageError> {
        sqlx::query(
            r#"
            INSERT INTO evidence_citations
                (indicator_result_id, document_source, document_id,
                 page_start_number, page_end_number, fragment, citation)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
        )
        .bind(indicator_result_id)
        .bind(document_source)
        .bind(document_id)
        .bind(page_start)
        .bind(page_end)
        .bind(fragment)
        .bind(citation)
        .execute(&self.pool)
        .await
        .map_err(|error| {
            StorageError::new(format!("failed to persist evidence citation: {error}"))
        })?;
        Ok(())
    }
}

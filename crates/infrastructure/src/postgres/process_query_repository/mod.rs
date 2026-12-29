//! PostgreSQL-backed read queries exposed to the web API.

use application::{
    AnalysisRunView, ImportBatchView, ImportRunView, IndicatorResultView, PopulationMemberView,
    PopulationView, ProcessReleaseView, QueryPage, QueryRepository, StorageError,
};
use async_trait::async_trait;

use sqlx::{Row, postgres::PgRow};

use crate::postgres::{PostgresRepository, SOURCE};

fn population_from_row(row: &PgRow) -> Result<PopulationView, StorageError> {
    Ok(PopulationView {
        id: row.try_get("id").map_err(read_error)?,
        name: row.try_get("name").map_err(read_error)?,
        version: row.try_get("version").map_err(read_error)?,
        description: row.try_get("description").map_err(read_error)?,
        criteria: row.try_get("criteria").map_err(read_error)?,
        valid_from: row.try_get("valid_from").map_err(read_error)?,
        valid_to: row.try_get("valid_to").map_err(read_error)?,
        manifest_hash: row.try_get("manifest_hash").map_err(read_error)?,
        metadata: row.try_get("metadata").map_err(read_error)?,
        created_at: row.try_get("created_at").map_err(read_error)?,
        member_count: row.try_get("member_count").map_err(read_error)?,
        imported_member_count: row.try_get("imported_member_count").map_err(read_error)?,
    })
}

fn read_error(error: sqlx::Error) -> StorageError {
    StorageError::new(format!("failed to read database query result: {error}"))
}

fn query_error(context: &str, error: sqlx::Error) -> StorageError {
    StorageError::new(format!("{context}: {error}"))
}

const POPULATION_COLUMNS: &str = r#"
    ep.id,
    ep.name,
    ep.version,
    ep.description,
    ep.criteria,
    to_char(ep.valid_from, 'YYYY-MM-DD') AS valid_from,
    to_char(ep.valid_to, 'YYYY-MM-DD') AS valid_to,
    ep.manifest_hash,
    ep.metadata,
    to_char(ep.created_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at,
    COUNT(pm.process_id)::bigint AS member_count,
    COUNT(pm.process_id) FILTER (WHERE pm.import_status = 'imported')::bigint
        AS imported_member_count
"#;

#[async_trait]
impl QueryRepository for PostgresRepository {
    async fn list_populations(
        &self,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<PopulationView>, StorageError> {
        let rows = sqlx::query(&format!(
            "SELECT {POPULATION_COLUMNS} FROM evaluation_populations ep
             LEFT JOIN population_members pm ON pm.population_id = ep.id
             GROUP BY ep.id
             ORDER BY ep.id DESC
             LIMIT $1 OFFSET $2"
        ))
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| query_error("failed to list evaluation populations", error))?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*)::bigint FROM evaluation_populations")
            .fetch_one(&self.pool)
            .await
            .map_err(|error| query_error("failed to count evaluation populations", error))?;

        let items = rows
            .iter()
            .map(population_from_row)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(QueryPage { items, total })
    }

    async fn get_population(
        &self,
        population_id: i64,
    ) -> Result<Option<PopulationView>, StorageError> {
        let row = sqlx::query(&format!(
            "SELECT {POPULATION_COLUMNS} FROM evaluation_populations ep
             LEFT JOIN population_members pm ON pm.population_id = ep.id
             WHERE ep.id = $1
             GROUP BY ep.id"
        ))
        .bind(population_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| query_error("failed to load evaluation population", error))?;

        row.as_ref().map(population_from_row).transpose()
    }

    async fn list_population_members(
        &self,
        population_id: i64,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<PopulationMemberView>, StorageError> {
        let rows = sqlx::query(
            r#"
            SELECT population_id, source, process_id, inclusion_status, modality_raw,
                   modality_normalized, subtype, publication_date, quality_status,
                   import_status, reason, metadata
            FROM population_members
            WHERE population_id = $1
            ORDER BY process_id
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(population_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| query_error("failed to list population members", error))?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM population_members WHERE population_id = $1",
        )
        .bind(population_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| query_error("failed to count population members", error))?;

        let items = rows
            .into_iter()
            .map(|row| {
                Ok(PopulationMemberView {
                    population_id: row.try_get("population_id").map_err(read_error)?,
                    source: row.try_get("source").map_err(read_error)?,
                    process_id: row.try_get("process_id").map_err(read_error)?,
                    inclusion_status: row.try_get("inclusion_status").map_err(read_error)?,
                    modality_raw: row.try_get("modality_raw").map_err(read_error)?,
                    modality_normalized: row.try_get("modality_normalized").map_err(read_error)?,
                    subtype: row.try_get("subtype").map_err(read_error)?,
                    publication_date: row.try_get("publication_date").map_err(read_error)?,
                    quality_status: row.try_get("quality_status").map_err(read_error)?,
                    import_status: row.try_get("import_status").map_err(read_error)?,
                    reason: row.try_get("reason").map_err(read_error)?,
                    metadata: row.try_get("metadata").map_err(read_error)?,
                })
            })
            .collect::<Result<Vec<_>, StorageError>>()?;
        Ok(QueryPage { items, total })
    }

    async fn list_import_batches(
        &self,
        population_id: Option<i64>,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<ImportBatchView>, StorageError> {
        let rows = sqlx::query(
            r#"
            SELECT ib.id, ib.source, ib.population_id, ib.command, ib.status,
                   to_char(ib.requested_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS requested_at,
                   to_char(ib.completed_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS completed_at,
                   ib.data_snapshot_hash, ib.code_version, ib.configuration_hash,
                   ib.metadata,
                   COUNT(ir.id)::bigint AS import_run_count
            FROM import_batches ib
            LEFT JOIN import_runs ir ON ir.import_batch_id = ib.id
            WHERE ($1::bigint IS NULL OR ib.population_id = $1)
            GROUP BY ib.id
            ORDER BY ib.id DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(population_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| query_error("failed to list import batches", error))?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM import_batches WHERE ($1::bigint IS NULL OR population_id = $1)",
        )
        .bind(population_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| query_error("failed to count import batches", error))?;

        let items = rows
            .into_iter()
            .map(|row| {
                Ok(ImportBatchView {
                    id: row.try_get("id").map_err(read_error)?,
                    source: row.try_get("source").map_err(read_error)?,
                    population_id: row.try_get("population_id").map_err(read_error)?,
                    command: row.try_get("command").map_err(read_error)?,
                    status: row.try_get("status").map_err(read_error)?,
                    requested_at: row.try_get("requested_at").map_err(read_error)?,
                    completed_at: row.try_get("completed_at").map_err(read_error)?,
                    data_snapshot_hash: row.try_get("data_snapshot_hash").map_err(read_error)?,
                    code_version: row.try_get("code_version").map_err(read_error)?,
                    configuration_hash: row.try_get("configuration_hash").map_err(read_error)?,
                    metadata: row.try_get("metadata").map_err(read_error)?,
                    import_run_count: row.try_get("import_run_count").map_err(read_error)?,
                })
            })
            .collect::<Result<Vec<_>, StorageError>>()?;
        Ok(QueryPage { items, total })
    }

    async fn list_indicator_definitions(
        &self,
    ) -> Result<Vec<application::IndicatorDefinitionView>, StorageError> {
        let rows = sqlx::query(
            r#"
            SELECT indicator_id, version, name, origin, ocp_reference, priority,
                   scope, unit, stage, formula, data_requirements, dependencies, status
            FROM indicator_definitions
            ORDER BY indicator_id, version DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| query_error("failed to list indicator definitions", error))?;

        rows.into_iter()
            .map(|row| {
                Ok(application::IndicatorDefinitionView {
                    indicator_id: row.try_get("indicator_id").map_err(read_error)?,
                    version: row.try_get("version").map_err(read_error)?,
                    name: row.try_get("name").map_err(read_error)?,
                    origin: row.try_get("origin").map_err(read_error)?,
                    ocp_reference: row.try_get("ocp_reference").map_err(read_error)?,
                    priority: row.try_get("priority").map_err(read_error)?,
                    scope: row.try_get("scope").map_err(read_error)?,
                    unit: row.try_get("unit").map_err(read_error)?,
                    stage: row.try_get("stage").map_err(read_error)?,
                    formula: row.try_get("formula").map_err(read_error)?,
                    data_requirements: row.try_get("data_requirements").map_err(read_error)?,
                    dependencies: row.try_get("dependencies").map_err(read_error)?,
                    status: row.try_get("status").map_err(read_error)?,
                })
            })
            .collect()
    }

    async fn get_import_batch(
        &self,
        import_batch_id: i64,
    ) -> Result<Option<ImportBatchView>, StorageError> {
        let row = sqlx::query(
            r#"
            SELECT ib.id, ib.source, ib.population_id, ib.command, ib.status,
                   to_char(ib.requested_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS requested_at,
                   to_char(ib.completed_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS completed_at,
                   ib.data_snapshot_hash, ib.code_version, ib.configuration_hash,
                   ib.metadata,
                   COUNT(ir.id)::bigint AS import_run_count
            FROM import_batches ib
            LEFT JOIN import_runs ir ON ir.import_batch_id = ib.id
            WHERE ib.id = $1
            GROUP BY ib.id
            "#,
        )
        .bind(import_batch_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| query_error("failed to load import batch", error))?;

        row.map(|row| {
            Ok(ImportBatchView {
                id: row.try_get("id").map_err(read_error)?,
                source: row.try_get("source").map_err(read_error)?,
                population_id: row.try_get("population_id").map_err(read_error)?,
                command: row.try_get("command").map_err(read_error)?,
                status: row.try_get("status").map_err(read_error)?,
                requested_at: row.try_get("requested_at").map_err(read_error)?,
                completed_at: row.try_get("completed_at").map_err(read_error)?,
                data_snapshot_hash: row.try_get("data_snapshot_hash").map_err(read_error)?,
                code_version: row.try_get("code_version").map_err(read_error)?,
                configuration_hash: row.try_get("configuration_hash").map_err(read_error)?,
                metadata: row.try_get("metadata").map_err(read_error)?,
                import_run_count: row.try_get("import_run_count").map_err(read_error)?,
            })
        })
        .transpose()
    }

    async fn list_import_runs(
        &self,
        import_batch_id: i64,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<ImportRunView>, StorageError> {
        let rows = sqlx::query(
            r#"
            SELECT ir.id, ir.source, ir.requested_process_id, ir.import_batch_id,
                   ir.status,
                   to_char(ir.requested_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS requested_at,
                   to_char(ir.completed_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS completed_at,
                   ir.error_message,
                   COUNT(DISTINCT pv.process_id)::bigint AS process_count,
                   COUNT(DISTINCT rv.release_id)::bigint AS release_count
            FROM import_runs ir
            LEFT JOIN process_versions pv ON pv.import_run_id = ir.id
            LEFT JOIN ocds_release_versions rv ON rv.import_run_id = ir.id
            WHERE ir.import_batch_id = $1
            GROUP BY ir.id
            ORDER BY ir.id
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(import_batch_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| query_error("failed to list import runs", error))?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM import_runs WHERE import_batch_id = $1",
        )
        .bind(import_batch_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| query_error("failed to count import runs", error))?;

        let items = rows
            .into_iter()
            .map(|row| {
                Ok(ImportRunView {
                    id: row.try_get("id").map_err(read_error)?,
                    source: row.try_get("source").map_err(read_error)?,
                    requested_process_id: row
                        .try_get("requested_process_id")
                        .map_err(read_error)?,
                    import_batch_id: row.try_get("import_batch_id").map_err(read_error)?,
                    status: row.try_get("status").map_err(read_error)?,
                    requested_at: row.try_get("requested_at").map_err(read_error)?,
                    completed_at: row.try_get("completed_at").map_err(read_error)?,
                    error_message: row.try_get("error_message").map_err(read_error)?,
                    process_count: row.try_get("process_count").map_err(read_error)?,
                    release_count: row.try_get("release_count").map_err(read_error)?,
                })
            })
            .collect::<Result<Vec<_>, StorageError>>()?;
        Ok(QueryPage { items, total })
    }

    async fn get_import_run(
        &self,
        import_run_id: i64,
    ) -> Result<Option<ImportRunView>, StorageError> {
        let row = sqlx::query(
            r#"
            SELECT ir.id, ir.source, ir.requested_process_id, ir.import_batch_id,
                   ir.status,
                   to_char(ir.requested_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS requested_at,
                   to_char(ir.completed_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS completed_at,
                   ir.error_message,
                   COUNT(DISTINCT pv.process_id)::bigint AS process_count,
                   COUNT(DISTINCT rv.release_id)::bigint AS release_count
            FROM import_runs ir
            LEFT JOIN process_versions pv ON pv.import_run_id = ir.id
            LEFT JOIN ocds_release_versions rv ON rv.import_run_id = ir.id
            WHERE ir.id = $1
            GROUP BY ir.id
            "#,
        )
        .bind(import_run_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| query_error("failed to load import run", error))?;

        row.map(|row| {
            Ok(ImportRunView {
                id: row.try_get("id").map_err(read_error)?,
                source: row.try_get("source").map_err(read_error)?,
                requested_process_id: row.try_get("requested_process_id").map_err(read_error)?,
                import_batch_id: row.try_get("import_batch_id").map_err(read_error)?,
                status: row.try_get("status").map_err(read_error)?,
                requested_at: row.try_get("requested_at").map_err(read_error)?,
                completed_at: row.try_get("completed_at").map_err(read_error)?,
                error_message: row.try_get("error_message").map_err(read_error)?,
                process_count: row.try_get("process_count").map_err(read_error)?,
                release_count: row.try_get("release_count").map_err(read_error)?,
            })
        })
        .transpose()
    }

    async fn list_analysis_runs(
        &self,
        population_id: Option<i64>,
        import_batch_id: Option<i64>,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<AnalysisRunView>, StorageError> {
        let rows = sqlx::query(
            r#"
            SELECT ar.id, ar.source, ar.ocid, ar.release_id, ar.engine,
                   ar.engine_version, ar.status, ar.parameters, ar.import_run_id,
                   ar.import_batch_id, ar.population_id, ar.data_snapshot_hash,
                   ar.code_version, ar.configuration_hash,
                   to_char(ar.created_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at,
                   COUNT(ir.id)::bigint AS result_count
            FROM analysis_runs ar
            LEFT JOIN indicator_results ir ON ir.analysis_run_id = ar.id
            WHERE ($1::bigint IS NULL OR ar.population_id = $1)
              AND ($2::bigint IS NULL OR ar.import_batch_id = $2)
            GROUP BY ar.id
            ORDER BY ar.id DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(population_id)
        .bind(import_batch_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| query_error("failed to list analysis runs", error))?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM analysis_runs
             WHERE ($1::bigint IS NULL OR population_id = $1)
               AND ($2::bigint IS NULL OR import_batch_id = $2)",
        )
        .bind(population_id)
        .bind(import_batch_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| query_error("failed to count analysis runs", error))?;

        let items = rows
            .into_iter()
            .map(|row| {
                Ok(AnalysisRunView {
                    id: row.try_get("id").map_err(read_error)?,
                    source: row.try_get("source").map_err(read_error)?,
                    ocid: row.try_get("ocid").map_err(read_error)?,
                    release_id: row.try_get("release_id").map_err(read_error)?,
                    engine: row.try_get("engine").map_err(read_error)?,
                    engine_version: row.try_get("engine_version").map_err(read_error)?,
                    status: row.try_get("status").map_err(read_error)?,
                    parameters: row.try_get("parameters").map_err(read_error)?,
                    import_run_id: row.try_get("import_run_id").map_err(read_error)?,
                    import_batch_id: row.try_get("import_batch_id").map_err(read_error)?,
                    population_id: row.try_get("population_id").map_err(read_error)?,
                    data_snapshot_hash: row.try_get("data_snapshot_hash").map_err(read_error)?,
                    code_version: row.try_get("code_version").map_err(read_error)?,
                    configuration_hash: row.try_get("configuration_hash").map_err(read_error)?,
                    created_at: row.try_get("created_at").map_err(read_error)?,
                    result_count: row.try_get("result_count").map_err(read_error)?,
                })
            })
            .collect::<Result<Vec<_>, StorageError>>()?;
        Ok(QueryPage { items, total })
    }

    async fn get_analysis_run(
        &self,
        analysis_run_id: i64,
    ) -> Result<Option<AnalysisRunView>, StorageError> {
        let row = sqlx::query(
            r#"
            SELECT ar.id, ar.source, ar.ocid, ar.release_id, ar.engine,
                   ar.engine_version, ar.status, ar.parameters, ar.import_run_id,
                   ar.import_batch_id, ar.population_id, ar.data_snapshot_hash,
                   ar.code_version, ar.configuration_hash,
                   to_char(ar.created_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at,
                   COUNT(ir.id)::bigint AS result_count
            FROM analysis_runs ar
            LEFT JOIN indicator_results ir ON ir.analysis_run_id = ar.id
            WHERE ar.id = $1
            GROUP BY ar.id
            "#,
        )
        .bind(analysis_run_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| query_error("failed to load analysis run", error))?;

        row.map(|row| {
            Ok(AnalysisRunView {
                id: row.try_get("id").map_err(read_error)?,
                source: row.try_get("source").map_err(read_error)?,
                ocid: row.try_get("ocid").map_err(read_error)?,
                release_id: row.try_get("release_id").map_err(read_error)?,
                engine: row.try_get("engine").map_err(read_error)?,
                engine_version: row.try_get("engine_version").map_err(read_error)?,
                status: row.try_get("status").map_err(read_error)?,
                parameters: row.try_get("parameters").map_err(read_error)?,
                import_run_id: row.try_get("import_run_id").map_err(read_error)?,
                import_batch_id: row.try_get("import_batch_id").map_err(read_error)?,
                population_id: row.try_get("population_id").map_err(read_error)?,
                data_snapshot_hash: row.try_get("data_snapshot_hash").map_err(read_error)?,
                code_version: row.try_get("code_version").map_err(read_error)?,
                configuration_hash: row.try_get("configuration_hash").map_err(read_error)?,
                created_at: row.try_get("created_at").map_err(read_error)?,
                result_count: row.try_get("result_count").map_err(read_error)?,
            })
        })
        .transpose()
    }

    async fn list_analysis_results(
        &self,
        analysis_run_id: i64,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<IndicatorResultView>, StorageError> {
        let rows = sqlx::query(
            r#"
            SELECT ir.id, ir.analysis_run_id, ir.indicator_id, ir.indicator_version,
                   ir.status, ir.result, ir.population_id, ir.source_process_id,
                   ir.source_contract_id, ir.unit_key, ir.formula_version,
                   ir.denominator::double precision AS denominator,
                   ir.comparison_group, ir.inputs, ir.threshold, ir.limitations,
                   COALESCE(
                       jsonb_agg(jsonb_build_object(
                           'id', ec.id,
                           'document_source', ec.document_source,
                           'document_id', ec.document_id,
                           'page_start', ec.page_start_number,
                           'page_end', ec.page_end_number,
                           'fragment', ec.fragment,
                           'citation', ec.citation
                       ) ORDER BY ec.id) FILTER (WHERE ec.id IS NOT NULL),
                       '[]'::jsonb
                   ) AS evidence,
                   to_char(ir.created_at, 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at
            FROM indicator_results ir
            LEFT JOIN evidence_citations ec ON ec.indicator_result_id = ir.id
            WHERE ir.analysis_run_id = $1
            GROUP BY ir.id
            ORDER BY ir.id
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(analysis_run_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| query_error("failed to list analysis results", error))?;

        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM indicator_results WHERE analysis_run_id = $1",
        )
        .bind(analysis_run_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|error| query_error("failed to count analysis results", error))?;

        let items = rows
            .into_iter()
            .map(|row| {
                Ok(IndicatorResultView {
                    id: row.try_get("id").map_err(read_error)?,
                    analysis_run_id: row.try_get("analysis_run_id").map_err(read_error)?,
                    indicator_id: row.try_get("indicator_id").map_err(read_error)?,
                    indicator_version: row.try_get("indicator_version").map_err(read_error)?,
                    status: row.try_get("status").map_err(read_error)?,
                    result: row.try_get("result").map_err(read_error)?,
                    population_id: row.try_get("population_id").map_err(read_error)?,
                    source_process_id: row.try_get("source_process_id").map_err(read_error)?,
                    source_contract_id: row.try_get("source_contract_id").map_err(read_error)?,
                    unit_key: row.try_get("unit_key").map_err(read_error)?,
                    formula_version: row.try_get("formula_version").map_err(read_error)?,
                    denominator: row.try_get("denominator").map_err(read_error)?,
                    comparison_group: row.try_get("comparison_group").map_err(read_error)?,
                    inputs: row.try_get("inputs").map_err(read_error)?,
                    threshold: row.try_get("threshold").map_err(read_error)?,
                    limitations: row.try_get("limitations").map_err(read_error)?,
                    evidence: row.try_get("evidence").map_err(read_error)?,
                    created_at: row.try_get("created_at").map_err(read_error)?,
                })
            })
            .collect::<Result<Vec<_>, StorageError>>()?;
        Ok(QueryPage { items, total })
    }

    async fn get_process_release(
        &self,
        process_id: &str,
        import_run_id: i64,
    ) -> Result<Option<ProcessReleaseView>, StorageError> {
        let row = sqlx::query(
            r#"
            SELECT p.process_id, r.import_run_id, p.ocid, r.release_id, r.payload
            FROM process_versions p
            JOIN ocds_release_versions r
              ON r.source = p.source
             AND r.ocid = p.ocid
             AND r.import_run_id = p.import_run_id
            WHERE p.source = $1
              AND p.process_id = $2
              AND p.import_run_id = $3
            ORDER BY r.created_at DESC
            LIMIT 1
            "#,
        )
        .bind(SOURCE)
        .bind(process_id)
        .bind(import_run_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| query_error("failed to load persisted process release", error))?;

        row.map(|row| {
            Ok(ProcessReleaseView {
                process_id: row.try_get("process_id").map_err(read_error)?,
                import_run_id: row.try_get("import_run_id").map_err(read_error)?,
                ocid: row.try_get("ocid").map_err(read_error)?,
                release_id: row.try_get("release_id").map_err(read_error)?,
                payload: row.try_get("payload").map_err(read_error)?,
            })
        })
        .transpose()
    }
}

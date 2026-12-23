use async_trait::async_trait;
use secop_application::{ImportReceipt, ImportRepository, ProcessImport, StorageError};
use secop_domain::{RawSecopDocument, RawSecopProcess};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, Row, Transaction, postgres::PgPoolOptions};

const SOURCE: &str = "datos.gov.co";

#[derive(Clone)]
pub struct PostgresRepository {
    pool: PgPool,
}

impl PostgresRepository {
    pub async fn connect(database_url: &str) -> Result<Self, StorageError> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await
            .map_err(|error| {
                StorageError::new(format!("failed to connect to PostgreSQL: {error}"))
            })?;

        sqlx::migrate!("../../migrations")
            .run(&pool)
            .await
            .map_err(|error| {
                StorageError::new(format!("failed to run database migrations: {error}"))
            })?;

        Ok(Self { pool })
    }

    pub async fn from_env() -> Result<Self, StorageError> {
        let _ = dotenvy::dotenv();
        let database_url = std::env::var("DATABASE_URL").map_err(|_| {
            StorageError::new("DATABASE_URL is required for PostgreSQL persistence")
        })?;
        Self::connect(&database_url).await
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn upsert_population(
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

    pub async fn upsert_population_member(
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

    pub async fn upsert_indicator_definition(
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

    pub async fn create_analysis_run(
        &self,
        ocid: Option<&str>,
        release_id: Option<&str>,
        engine: &str,
        engine_version: Option<&str>,
        status: &str,
        parameters: Value,
        import_run_id: Option<i64>,
        population_id: Option<i64>,
        data_snapshot_hash: Option<&str>,
        code_version: Option<&str>,
        configuration_hash: Option<&str>,
    ) -> Result<i64, StorageError> {
        let row = sqlx::query(
            r#"
            INSERT INTO analysis_runs
                (source, ocid, release_id, engine, engine_version, status, parameters,
                 import_run_id, population_id, data_snapshot_hash, code_version, configuration_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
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

    pub async fn persist_indicator_result(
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

    pub async fn persist_evidence_citation(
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

    async fn insert_raw<T: Serialize>(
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

    async fn insert_normalized<T: Serialize>(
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

    async fn insert_process(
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

    async fn insert_document(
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

#[async_trait]
impl ImportRepository for PostgresRepository {
    async fn persist_import(&self, import: &ProcessImport) -> Result<ImportReceipt, StorageError> {
        let requested_process_id = import
            .raw
            .processes
            .first()
            .and_then(|process| process.id_del_proceso.as_deref());
        let mut tx = self.pool.begin().await.map_err(|error| {
            StorageError::new(format!("failed to begin import transaction: {error}"))
        })?;

        let row = sqlx::query(
            "INSERT INTO import_runs (source, requested_process_id, status, command, options) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(SOURCE)
        .bind(requested_process_id)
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
        for (index, process) in import.raw.processes.iter().enumerate() {
            let key = process
                .id_del_proceso
                .as_deref()
                .unwrap_or_else(|| "row-without-process-id");
            let raw_id =
                Self::insert_raw(&mut tx, import_id, "secop-processes", key, process).await?;
            Self::insert_process(&mut tx, import_id, process, raw_id).await?;
            raw_records += 1;
            let _ = index;
        }

        raw_records += persist_relations(
            &mut tx,
            import_id,
            &import.raw.processes,
            &import.raw.relations,
        )
        .await?;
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
            .map_err(|error| StorageError::new(format!("failed to persist import rejection: {error}")))?;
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
            status: status.to_owned(),
            raw_records,
            release_count: import.package.releases.len(),
            quality_report_count: import.quality_reports.len(),
            rejection_count: import.rejections.len(),
        })
    }
}

async fn persist_relations(
    tx: &mut Transaction<'_, Postgres>,
    import_id: i64,
    _processes: &[RawSecopProcess],
    relations: &secop_application::ProcessRelations,
) -> Result<usize, StorageError> {
    let mut count = 0;

    for (index, row) in relations.related_processes.iter().enumerate() {
        let key = row_key(row.id_del_proceso.as_deref(), index);
        count += persist_relation(
            tx,
            import_id,
            "related-processes",
            key.as_str(),
            row,
            row.id_del_proceso.as_deref(),
            None,
        )
        .await?;
    }
    for (index, row) in relations.bids.iter().enumerate() {
        let key = row_key(row.identificador_de_la_oferta.as_deref(), index);
        count += persist_relation(
            tx,
            import_id,
            "bids",
            key.as_str(),
            row,
            row.id_del_proceso_de_compra.as_deref(),
            None,
        )
        .await?;
    }
    for (index, row) in relations.contracts.iter().enumerate() {
        let key = row_key(row.id_contrato.as_deref(), index);
        let raw_id = persist_relation(
            tx,
            import_id,
            "contracts",
            key.as_str(),
            row,
            row.proceso_de_compra.as_deref(),
            row.id_contrato.as_deref(),
        )
        .await?;
        count += raw_id;
    }
    for (index, row) in relations.tenderers.iter().enumerate() {
        let key = row_key(
            row.codigo_proveedor
                .as_deref()
                .or(row.nit_proveedor.as_deref()),
            index,
        );
        count += persist_relation(
            tx,
            import_id,
            "tenderers",
            key.as_str(),
            row,
            row.id_procedimiento.as_deref(),
            None,
        )
        .await?;
    }
    for (index, row) in relations.amendments.iter().enumerate() {
        let key = row_key(
            row.identificador_modificacion
                .as_deref()
                .or(row.identificador.as_deref()),
            index,
        );
        count += persist_relation(
            tx,
            import_id,
            "amendments",
            key.as_str(),
            row,
            None,
            row.id_contrato.as_deref(),
        )
        .await?;
    }
    for (index, row) in relations.executions.iter().enumerate() {
        let key = row_key(row.identificadorcontrato.as_deref(), index);
        count += persist_relation(
            tx,
            import_id,
            "execution",
            key.as_str(),
            row,
            None,
            row.identificadorcontrato.as_deref(),
        )
        .await?;
    }
    for (index, row) in relations.paa.iter().enumerate() {
        let key = row_key(
            row.identificador_unico.as_deref().or(row.id.as_deref()),
            index,
        );
        count += persist_relation(
            tx,
            import_id,
            "paa",
            key.as_str(),
            row,
            row.procesos_relacionados.as_deref(),
            None,
        )
        .await?;
    }
    for (index, row) in relations.documents.iter().enumerate() {
        let key = row_key(row.id_documento.as_deref(), index);
        let raw_id = persist_relation(
            tx,
            import_id,
            "documents",
            key.as_str(),
            row,
            row.proceso.as_deref(),
            row.n_mero_de_contrato.as_deref(),
        )
        .await?;
        PostgresRepository::insert_document(tx, import_id, row).await?;
        count += raw_id;
    }

    Ok(count)
}

async fn persist_entity_links(
    tx: &mut Transaction<'_, Postgres>,
    import_id: i64,
    processes: &[RawSecopProcess],
    relations: &secop_application::ProcessRelations,
) -> Result<(), StorageError> {
    for (index, bid) in relations.bids.iter().enumerate() {
        if let Some(process_ref) = bid
            .id_del_proceso_de_compra
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "bid",
                row_key(bid.identificador_de_la_oferta.as_deref(), index).as_str(),
                "process",
                process_ref,
                "bid_process",
                process_reference_is_known(processes, process_ref),
                serde_json::json!({"field": "id_del_proceso_de_compra"}),
            )
            .await?;
        }
    }

    for (index, contract) in relations.contracts.iter().enumerate() {
        let contract_key = row_key(contract.id_contrato.as_deref(), index);
        if let Some(process_ref) = contract
            .proceso_de_compra
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "contract",
                &contract_key,
                "process",
                process_ref,
                "contract_process",
                process_reference_is_known(processes, process_ref),
                serde_json::json!({"field": "proceso_de_compra"}),
            )
            .await?;
        }
        if let Some(award_id) = contract
            .id_adjudicacion
            .as_deref()
            .or(contract.id_de_adjudicacion.as_deref())
            .map(str::trim)
            .filter(|value| !value.is_empty() && !is_placeholder(value))
        {
            persist_entity_link(
                tx,
                import_id,
                "contract",
                &contract_key,
                "award",
                award_id,
                "contract_award",
                true,
                serde_json::json!({"field": "id_adjudicacion"}),
            )
            .await?;
        }
        if let Some(provider_id) = contract
            .documento_proveedor
            .as_deref()
            .or(contract.codigo_proveedor.as_deref())
            .map(str::trim)
            .filter(|value| !value.is_empty() && !is_placeholder(value))
        {
            persist_entity_link(
                tx,
                import_id,
                "contract",
                &contract_key,
                "supplier",
                provider_id,
                "contract_supplier",
                true,
                serde_json::json!({"field": "documento_proveedor"}),
            )
            .await?;
        }
    }

    for (index, tenderer) in relations.tenderers.iter().enumerate() {
        if let Some(process_ref) = tenderer
            .id_procedimiento
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "tenderer",
                row_key(
                    tenderer
                        .codigo_proveedor
                        .as_deref()
                        .or(tenderer.nit_proveedor.as_deref()),
                    index,
                )
                .as_str(),
                "process",
                process_ref,
                "tenderer_process",
                process_reference_is_known(processes, process_ref),
                serde_json::json!({"field": "id_procedimiento"}),
            )
            .await?;
        }
    }

    for (index, amendment) in relations.amendments.iter().enumerate() {
        if let Some(contract_id) = amendment
            .id_contrato
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "amendment",
                row_key(
                    amendment
                        .identificador_modificacion
                        .as_deref()
                        .or(amendment.identificador.as_deref()),
                    index,
                )
                .as_str(),
                "contract",
                contract_id,
                "amendment_contract",
                true,
                serde_json::json!({"field": "id_contrato"}),
            )
            .await?;
        }
    }

    for (index, execution) in relations.executions.iter().enumerate() {
        if let Some(contract_id) = execution
            .identificadorcontrato
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "execution",
                row_key(execution.identificadorcontrato.as_deref(), index).as_str(),
                "contract",
                contract_id,
                "execution_contract",
                true,
                serde_json::json!({"field": "identificadorcontrato"}),
            )
            .await?;
        }
    }

    for (index, paa) in relations.paa.iter().enumerate() {
        let Some(reference_text) = paa
            .procesos_relacionados
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            continue;
        };
        let paa_key = row_key(
            paa.identificador_unico.as_deref().or(paa.id.as_deref()),
            index,
        );
        let matched_process = processes.iter().find(|process| {
            process_reference_values(process)
                .into_iter()
                .flatten()
                .any(|value| reference_text.contains(value))
        });
        let target = matched_process
            .and_then(|process| process.id_del_proceso.as_deref())
            .unwrap_or(reference_text);
        persist_entity_link(
            tx,
            import_id,
            "paa",
            &paa_key,
            "process",
            target,
            "paa_process",
            matched_process.is_some(),
            serde_json::json!({"field": "procesos_relacionados", "raw": reference_text}),
        )
        .await?;
    }

    for (index, document) in relations.documents.iter().enumerate() {
        let document_key = row_key(document.id_documento.as_deref(), index);
        if let Some(process_id) = document
            .proceso
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "document",
                &document_key,
                "process",
                process_id.trim(),
                "document_process",
                process_reference_is_known(processes, process_id),
                serde_json::json!({"field": "proceso"}),
            )
            .await?;
        }
        if let Some(contract_id) = document
            .n_mero_de_contrato
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "document",
                &document_key,
                "contract",
                contract_id.trim(),
                "document_contract",
                true,
                serde_json::json!({"field": "n_mero_de_contrato"}),
            )
            .await?;
        }
    }

    Ok(())
}

async fn persist_entity_link(
    tx: &mut Transaction<'_, Postgres>,
    import_id: i64,
    from_entity_type: &str,
    from_entity_key: &str,
    to_entity_type: &str,
    to_entity_key: &str,
    relation_type: &str,
    resolved: bool,
    evidence: Value,
) -> Result<(), StorageError> {
    sqlx::query(
        r#"
        INSERT INTO entity_links
            (source, from_entity_type, from_entity_key, to_entity_type,
             to_entity_key, relation_type, import_run_id, resolution_status, evidence)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        ON CONFLICT (
            source, from_entity_type, from_entity_key, to_entity_type,
            to_entity_key, relation_type, import_run_id
        ) DO NOTHING
        "#,
    )
    .bind(SOURCE)
    .bind(from_entity_type)
    .bind(from_entity_key)
    .bind(to_entity_type)
    .bind(to_entity_key)
    .bind(relation_type)
    .bind(import_id)
    .bind(if resolved { "resolved" } else { "unresolved" })
    .bind(evidence)
    .execute(&mut **tx)
    .await
    .map_err(|error| StorageError::new(format!("failed to persist entity link: {error}")))?;
    Ok(())
}

fn process_reference_is_known(processes: &[RawSecopProcess], reference: &str) -> bool {
    processes.iter().any(|process| {
        process_reference_values(process)
            .into_iter()
            .flatten()
            .any(|value| value == reference.trim())
    })
}

fn process_reference_values(process: &RawSecopProcess) -> [Option<&str>; 5] {
    [
        process.id_del_proceso.as_deref(),
        process.id_del_portafolio.as_deref(),
        process.id_portafolio.as_deref(),
        process.referencia_del_proceso.as_deref(),
        process.referencia.as_deref(),
    ]
}

fn is_placeholder(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "no definido" | "no adjudicado" | "no aplica" | "n/a" | "null" | "0"
    )
}

async fn persist_relation<T: Serialize>(
    tx: &mut Transaction<'_, Postgres>,
    import_id: i64,
    dataset_id: &str,
    entity_key: &str,
    record: &T,
    process_id: Option<&str>,
    contract_id: Option<&str>,
) -> Result<usize, StorageError> {
    let raw_id =
        PostgresRepository::insert_raw(tx, import_id, dataset_id, entity_key, record).await?;
    PostgresRepository::insert_normalized(
        tx,
        import_id,
        dataset_id,
        entity_key,
        process_id,
        contract_id,
        raw_id,
        record,
    )
    .await?;
    Ok(1)
}

fn row_key(value: Option<&str>, index: usize) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("row-{index}"))
}

fn content_hash(value: &Value) -> Result<String, StorageError> {
    let bytes = serde_json::to_vec(value)
        .map_err(|error| StorageError::new(format!("failed to hash JSON payload: {error}")))?;
    let digest = Sha256::digest(bytes);
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::{content_hash, row_key};
    use serde_json::json;

    #[test]
    fn hashes_equal_json_payloads_deterministically() {
        let left = content_hash(&json!({"process": "P-1"})).expect("hash should succeed");
        let right = content_hash(&json!({"process": "P-1"})).expect("hash should succeed");
        assert_eq!(left, right);
        assert_eq!(left.len(), 64);
    }

    #[test]
    fn uses_stable_fallback_keys_for_missing_identifiers() {
        assert_eq!(row_key(Some(" P-1 "), 3), "P-1");
        assert_eq!(row_key(None, 3), "row-3");
    }
}

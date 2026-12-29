use domain::OcdsRelease;
use indicators::{
    EvaluationInput, IndicatorEngine, IndicatorEngineError, IndicatorRun, IndicatorStatus,
    native_indicator_definitions,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use thiserror::Error;

use crate::{AnalysisDataSource, AnalysisRepository, StorageError};

#[derive(Debug, Clone)]
pub struct AnalysisContext {
    pub ocid: Option<String>,
    pub release_id: Option<String>,
    pub parameters: Value,
    pub import_run_id: Option<i64>,
    pub import_batch_id: Option<i64>,
    pub population_id: Option<i64>,
    pub code_version: Option<String>,
    pub configuration_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AnalysisScope {
    Package,
    Process {
        process_id: String,
        import_run_id: i64,
    },
    Population {
        population_id: i64,
        import_batch_id: i64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalysisRequest {
    pub scope: AnalysisScope,
    pub engine_id: String,
    #[serde(default)]
    pub indicators: Option<Vec<String>>,
    #[serde(default)]
    pub parameters: Value,
    #[serde(default)]
    pub code_version: Option<String>,
    #[serde(default)]
    pub configuration_hash: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct AnalysisDataset {
    pub releases: Vec<OcdsRelease>,
    pub population_id: Option<i64>,
    pub import_run_id: Option<i64>,
    pub import_batch_id: Option<i64>,
    pub data_snapshot_hash: Option<String>,
}

#[derive(Debug, Clone)]
pub struct StaticAnalysisDataSource {
    dataset: AnalysisDataset,
}

impl StaticAnalysisDataSource {
    pub fn new(dataset: AnalysisDataset) -> Self {
        Self { dataset }
    }
}

#[async_trait::async_trait]
impl AnalysisDataSource for StaticAnalysisDataSource {
    async fn load_analysis_dataset(
        &self,
        _scope: &AnalysisScope,
    ) -> Result<AnalysisDataset, StorageError> {
        Ok(self.dataset.clone())
    }
}

#[derive(Debug, Error)]
pub enum AnalysisError {
    #[error("indicator evaluation failed: {0}")]
    Evaluation(#[source] IndicatorEngineError),
    #[error("analysis data source failed: {0}")]
    DataSource(#[source] StorageError),
    #[error("analysis persistence failed: {0}")]
    Persistence(#[source] StorageError),
    #[error("indicator engine mismatch: requested {requested}, got {actual}")]
    EngineMismatch { requested: String, actual: String },
    #[error("indicator result serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PersistedAnalysis {
    pub analysis_run_id: i64,
    pub result_ids: Vec<i64>,
    pub evaluated_results: usize,
}

pub async fn register_native_indicator_definitions<R>(repository: &R) -> Result<(), AnalysisError>
where
    R: AnalysisRepository + ?Sized,
{
    for definition in native_indicator_definitions() {
        repository
            .upsert_indicator_definition(
                &definition.indicator_id,
                &definition.version,
                &definition.name,
                &definition.origin,
                definition.ocp_reference.as_deref(),
                definition.priority.as_deref(),
                &definition.scope,
                &definition.unit,
                &definition.stage,
                definition.formula.as_deref(),
                definition.data_requirements,
                definition.dependencies,
                &definition.status,
            )
            .await
            .map_err(AnalysisError::Persistence)?;
    }
    Ok(())
}

pub async fn execute_indicator_analysis<E, D, R>(
    engine: &E,
    data_source: &D,
    request: &AnalysisRequest,
    repository: &R,
) -> Result<PersistedAnalysis, AnalysisError>
where
    E: IndicatorEngine + ?Sized,
    D: AnalysisDataSource + ?Sized,
    R: AnalysisRepository + ?Sized,
{
    let dataset = data_source
        .load_analysis_dataset(&request.scope)
        .await
        .map_err(AnalysisError::DataSource)?;
    let metadata = engine.metadata();
    if metadata.id != request.engine_id {
        return Err(AnalysisError::EngineMismatch {
            requested: request.engine_id.clone(),
            actual: metadata.id,
        });
    }
    if metadata.id == indicators::VIGIA_ENGINE_ID {
        register_native_indicator_definitions(repository).await?;
    }

    let population_key = dataset.population_id.map(|id| id.to_string());
    let input = EvaluationInput {
        releases: &dataset.releases,
        population_id: population_key.as_deref(),
        data_snapshot_hash: dataset.data_snapshot_hash.as_deref(),
    };
    let context = AnalysisContext {
        ocid: (dataset.releases.len() == 1).then(|| dataset.releases[0].ocid.clone()),
        release_id: (dataset.releases.len() == 1).then(|| dataset.releases[0].id.clone()),
        parameters: request.parameters.clone(),
        import_run_id: dataset.import_run_id,
        import_batch_id: dataset.import_batch_id,
        population_id: dataset.population_id,
        code_version: request.code_version.clone(),
        configuration_hash: request.configuration_hash.clone(),
    };
    let mut run = engine.evaluate(&input).map_err(AnalysisError::Evaluation)?;
    if let Some(indicators) = &request.indicators {
        run.results
            .retain(|result| indicators.iter().any(|id| id == &result.indicator_id));
        run.metadata = json!({
            "requested_indicators": indicators,
            "filtered_results": true,
            "engine_metadata": run.metadata,
        });
    }
    persist_indicator_run(repository, &run, &context).await
}

pub async fn evaluate_and_persist_indicators<E, R>(
    engine: &E,
    input: &EvaluationInput<'_>,
    context: &AnalysisContext,
    repository: &R,
) -> Result<PersistedAnalysis, AnalysisError>
where
    E: IndicatorEngine + ?Sized,
    R: AnalysisRepository + ?Sized,
{
    let run = engine.evaluate(input).map_err(AnalysisError::Evaluation)?;
    persist_indicator_run(repository, &run, context).await
}

pub async fn persist_indicator_run<R>(
    repository: &R,
    run: &IndicatorRun,
    context: &AnalysisContext,
) -> Result<PersistedAnalysis, AnalysisError>
where
    R: AnalysisRepository + ?Sized,
{
    let analysis_run_id = repository
        .create_analysis_run(
            context.ocid.as_deref(),
            context.release_id.as_deref(),
            &run.engine.id,
            Some(&run.engine.version),
            "completed",
            context.parameters.clone(),
            context.import_run_id,
            context.import_batch_id,
            context.population_id,
            run.data_snapshot_hash.as_deref(),
            context.code_version.as_deref(),
            context.configuration_hash.as_deref(),
        )
        .await
        .map_err(AnalysisError::Persistence)?;

    let mut result_ids = Vec::with_capacity(run.results.len());
    for result in &run.results {
        let result_id = repository
            .persist_indicator_result(
                analysis_run_id,
                &result.indicator_id,
                Some(&run.engine.version),
                indicator_status(&result.status),
                Some(&result.unit_id),
                Some(&result.formula_version),
                None,
                None,
                None,
                result.comparison_group.clone().unwrap_or_else(|| json!({})),
                result.input_fields.clone(),
                result.threshold.clone().unwrap_or_else(|| json!({})),
                serde_json::to_value(result)?,
                json!(result.limitations),
                context.population_id,
            )
            .await
            .map_err(AnalysisError::Persistence)?;
        for evidence in &result.evidence {
            repository
                .persist_evidence_citation(
                    result_id,
                    None,
                    evidence.document_id.as_deref(),
                    evidence
                        .page_start
                        .as_deref()
                        .and_then(|page| page.parse::<i32>().ok()),
                    evidence
                        .page_end
                        .as_deref()
                        .and_then(|page| page.parse::<i32>().ok()),
                    evidence.quote.as_deref(),
                    serde_json::to_value(evidence)?,
                )
                .await
                .map_err(AnalysisError::Persistence)?;
        }
        result_ids.push(result_id);
    }

    Ok(PersistedAnalysis {
        analysis_run_id,
        result_ids,
        evaluated_results: run.results.len(),
    })
}

fn indicator_status(status: &IndicatorStatus) -> &'static str {
    match status {
        IndicatorStatus::Flagged => "flagged",
        IndicatorStatus::NotFlagged => "not_flagged",
        IndicatorStatus::NotEvaluable => "not_evaluable",
    }
}

use async_trait::async_trait;

use crate::StorageError;

use super::models::{
    AnalysisRunView, ImportBatchView, ImportRunView, IndicatorDefinitionView, IndicatorResultView,
    PopulationMemberView, PopulationView, ProcessReleaseView, QueryPage,
};

#[async_trait]
pub trait QueryRepository: Send + Sync {
    async fn list_populations(
        &self,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<PopulationView>, StorageError>;

    async fn get_population(
        &self,
        population_id: i64,
    ) -> Result<Option<PopulationView>, StorageError>;

    async fn list_population_members(
        &self,
        population_id: i64,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<PopulationMemberView>, StorageError>;

    async fn list_import_batches(
        &self,
        population_id: Option<i64>,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<ImportBatchView>, StorageError>;

    async fn list_indicator_definitions(
        &self,
    ) -> Result<Vec<IndicatorDefinitionView>, StorageError>;

    async fn get_import_batch(
        &self,
        import_batch_id: i64,
    ) -> Result<Option<ImportBatchView>, StorageError>;

    async fn list_import_runs(
        &self,
        import_batch_id: i64,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<ImportRunView>, StorageError>;

    async fn get_import_run(
        &self,
        import_run_id: i64,
    ) -> Result<Option<ImportRunView>, StorageError>;

    async fn list_analysis_runs(
        &self,
        population_id: Option<i64>,
        import_batch_id: Option<i64>,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<AnalysisRunView>, StorageError>;

    async fn get_analysis_run(
        &self,
        analysis_run_id: i64,
    ) -> Result<Option<AnalysisRunView>, StorageError>;

    async fn list_analysis_results(
        &self,
        analysis_run_id: i64,
        offset: i64,
        limit: i64,
    ) -> Result<QueryPage<IndicatorResultView>, StorageError>;

    async fn get_process_release(
        &self,
        process_id: &str,
        import_run_id: i64,
    ) -> Result<Option<ProcessReleaseView>, StorageError>;
}

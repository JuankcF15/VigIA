use std::sync::Arc;

use application::{AnalysisDataSource, AnalysisRepository, ImportRepository, QueryRepository};
use infrastructure::{postgres::PostgresRepository, secop_client::SocrataClient};
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct AppState {
    pub client: Arc<SocrataClient>,
    pub repository: Option<Arc<dyn ImportRepository>>,
    pub analysis_repository: Option<Arc<dyn AnalysisRepository>>,
    pub analysis_data_source: Option<Arc<dyn AnalysisDataSource>>,
    pub query_repository: Option<Arc<dyn QueryRepository>>,
    pub(crate) import_limit: Arc<Semaphore>,
}

impl AppState {
    pub fn new(client: SocrataClient) -> Self {
        Self {
            client: Arc::new(client),
            repository: None,
            analysis_repository: None,
            analysis_data_source: None,
            query_repository: None,
            import_limit: Arc::new(Semaphore::new(4)),
        }
    }

    pub fn with_repository(client: SocrataClient, repository: Arc<PostgresRepository>) -> Self {
        Self {
            client: Arc::new(client),
            repository: Some(repository.clone()),
            analysis_repository: Some(repository.clone()),
            analysis_data_source: Some(repository.clone()),
            query_repository: Some(repository),
            import_limit: Arc::new(Semaphore::new(4)),
        }
    }
}

mod analysis_data_source;
mod analysis_repository;
mod connection;
mod helpers;
mod import_repository;
mod population_repository;
mod process_query_repository;

use sqlx::PgPool;

const SOURCE: &str = "datos.gov.co";

#[derive(Clone)]
pub struct PostgresRepository {
    pub(crate) pool: PgPool,
}

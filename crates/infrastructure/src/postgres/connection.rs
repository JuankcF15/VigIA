use sqlx::{PgPool, postgres::PgPoolOptions};

use application::StorageError;

use super::PostgresRepository;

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
}

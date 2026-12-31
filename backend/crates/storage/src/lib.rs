mod codec;
pub mod repo;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use thiserror::Error;

pub use repo::{
    JobFeedFilter, SourceUpsert, list_job_cards, list_updated_channels, mark_source_result,
    save_evaluated_job, set_user_action, upsert_source,
};

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Db(#[from] sqlx::Error),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

pub async fn connect_pool(database_url: &str) -> Result<PgPool, StorageError> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;
    run_migrations(&pool).await?;
    Ok(pool)
}

/// Applies embedded forward-only SQL migrations idempotently on startup so upgrades never break.
pub async fn run_migrations(pool: &PgPool) -> Result<(), StorageError> {
    sqlx::migrate!("../../../migrations")
        .run(pool)
        .await
        .map_err(|e| StorageError::Db(sqlx::Error::Migrate(Box::new(e))))?;
    Ok(())
}

pub async fn health_check(pool: &PgPool) -> Result<(), StorageError> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(pool)
        .await?;
    Ok(())
}

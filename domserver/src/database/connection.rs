use std::sync::OnceLock;
use std::time::Duration;

use sqlx::{PgPool, postgres::PgPoolOptions};

static POSTGRES_POOL: OnceLock<PgPool> = OnceLock::new();

pub async fn connect() -> Result<&'static PgPool, sqlx::Error> {
    let database_url = std::env::var("DATABASE_URL")
        .map_err(|e| sqlx::Error::Configuration(e.to_string().into()))?;

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(10))
        .min_connections(3)
        .connect(&database_url)
        .await?;

    Ok(POSTGRES_POOL.get_or_init(|| pool))
}

pub fn pool() -> &'static PgPool {
    POSTGRES_POOL
        .get()
        .expect("database pool not initialized; call connect() first")
}

use sqlx::MySqlPool;

/// Application state shared across all request handlers
#[derive(Clone)]
pub struct AppState {
    /// Database connection pool
    pub db: MySqlPool,

    /// Service version (from Cargo.toml)
    pub version: String,
}

impl AppState {
    /// Create a new application state
    pub fn new(db: MySqlPool, version: String) -> Self {
        Self { db, version }
    }

    /// Create application state from environment
    pub async fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let db = crate::db::Database::from_env().await?;
        let pool = db.pool().clone();
        let version = env!("CARGO_PKG_VERSION").to_string();
        Ok(Self::new(pool, version))
    }

    /// Check database connectivity
    pub async fn health_check(&self) -> bool {
        sqlx::query("SELECT 1")
            .fetch_one(&self.db)
            .await
            .is_ok()
    }
}

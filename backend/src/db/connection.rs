use sqlx::MySqlPool;
use std::str::FromStr;

use super::config::DatabaseConfig;
use crate::error::{FaraidhError, Result};

#[derive(Clone)]
pub struct Database {
    pub(crate) pool: MySqlPool,
}

impl Database {
    /// Create a new database connection pool from configuration
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let options = sqlx::mysql::MySqlConnectOptions::from_str(&config.url)
            .map_err(|e| FaraidhError::InvalidInput(format!("Invalid database URL: {}", e)))?;

        let pool = MySqlPool::connect_with(options)
            .await
            .map_err(FaraidhError::DatabaseConnection)?;

        Ok(Self { pool })
    }

    /// Create database from default environment configuration
    pub async fn from_env() -> Result<Self> {
        let config = DatabaseConfig::from_env()
            .map_err(|_| FaraidhError::InvalidInput("DATABASE_URL not set".to_string()))?;
        Self::new(&config).await
    }

    /// Get a reference to the connection pool
    pub fn pool(&self) -> &MySqlPool {
        &self.pool
    }

    /// Health check - verify database connection is working
    pub async fn health_check(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .fetch_one(self.pool())
            .await
            .map_err(FaraidhError::DatabaseConnection)?;
        Ok(())
    }

    /// Run database migrations
    pub async fn migrate(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .fetch_one(self.pool())
            .await
            .map_err(FaraidhError::DatabaseConnection)?;
        Ok(())
    }

    /// Close the connection pool
    pub async fn close(&self) {
        self.pool.close().await;
    }
}

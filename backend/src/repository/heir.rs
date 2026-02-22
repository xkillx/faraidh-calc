use uuid::Uuid;
use sqlx::MySqlPool;

use crate::models::{Heir, HeirType};
use crate::error::{FaraidhError, Result};

pub struct HeirRepository {
    pool: MySqlPool,
}

impl HeirRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    /// Create a new heir from model
    pub async fn create(&self, heir: Heir) -> Result<Heir> {
        let id = heir.id.clone();

        sqlx::query(
            r#"
            INSERT INTO heirs (id, calculation_id, heir_type, count, is_alive, metadata)
            VALUES (?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&heir.calculation_id)
        .bind(&heir.heir_type)
        .bind(heir.count)
        .bind(heir.is_alive)
        .bind(&heir.metadata)
        .execute(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(heir)
    }

    /// Create a new heir with individual parameters
    pub async fn create_with_params(
        &self,
        calculation_id: String,
        heir_type: HeirType,
        count: i32,
        is_alive: bool,
    ) -> Result<Heir> {
        let id = Uuid::new_v4().to_string();
        let heir_type_str = heir_type.to_string();

        // Insert the heir
        sqlx::query(
            r#"
            INSERT INTO heirs (id, calculation_id, heir_type, count, is_alive)
            VALUES (?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&calculation_id)
        .bind(&heir_type_str)
        .bind(count)
        .bind(is_alive)
        .execute(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        // Fetch the inserted heir
        let heir = sqlx::query_as::<_, Heir>(
            "SELECT * FROM heirs WHERE id = ?"
        )
        .bind(&id)
        .fetch_one(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(heir)
    }

    /// Get heir by ID
    pub async fn find_by_id(&self, id: String) -> Result<Heir> {
        let heir = sqlx::query_as::<_, Heir>(
            "SELECT * FROM heirs WHERE id = ?"
        )
        .bind(&id)
        .fetch_optional(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?
        .ok_or_else(|| FaraidhError::not_found("Heir", &id))?;

        Ok(heir)
    }

    /// Get all heirs for a calculation
    pub async fn find_by_calculation(&self, calculation_id: String) -> Result<Vec<Heir>> {
        let heirs = sqlx::query_as::<_, Heir>(
            "SELECT * FROM heirs WHERE calculation_id = ?"
        )
        .bind(&calculation_id)
        .fetch_all(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(heirs)
    }

    /// Get all heirs for a calculation (alias for API)
    pub async fn find_by_calculation_id(&self, calculation_id: String) -> Result<Vec<Heir>> {
        self.find_by_calculation(calculation_id).await
    }

    /// Get heirs by type for a calculation
    pub async fn find_by_calculation_and_type(
        &self,
        calculation_id: String,
        heir_type: HeirType
    ) -> Result<Vec<Heir>> {
        let heir_type_str = heir_type.to_string();
        let heirs = sqlx::query_as::<_, Heir>(
            "SELECT * FROM heirs WHERE calculation_id = ? AND heir_type = ?"
        )
        .bind(&calculation_id)
        .bind(&heir_type_str)
        .fetch_all(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(heirs)
    }

    /// Delete all heirs for a calculation
    pub async fn delete_by_calculation(&self, calculation_id: String) -> Result<u64> {
        let result = sqlx::query("DELETE FROM heirs WHERE calculation_id = ?")
            .bind(&calculation_id)
            .execute(&self.pool)
            .await
            .map_err(FaraidhError::DatabaseConnection)?;

        Ok(result.rows_affected())
    }
}

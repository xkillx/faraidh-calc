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

    /// Create multiple heirs in a batch
    pub async fn create_batch(&self, heirs: Vec<Heir>) -> Result<Vec<Heir>> {
        for heir in &heirs {
            sqlx::query(
                "INSERT INTO heirs (id, calculation_id, heir_type, heir_name, is_alive, birth_order, metadata)
                 VALUES (?, ?, ?, ?, ?, ?, ?)"
            )
            .bind(&heir.id)
            .bind(&heir.calculation_id)
            .bind(&heir.heir_type)
            .bind(&heir.heir_name)
            .bind(heir.is_alive)
            .bind(heir.birth_order)
            .bind(&heir.metadata)
            .execute(&self.pool)
            .await
            .map_err(FaraidhError::DatabaseConnection)?;
        }
        Ok(heirs)
    }

    /// Create a single heir from model
    pub async fn create(&self, heir: Heir) -> Result<Heir> {
        sqlx::query(
            "INSERT INTO heirs (id, calculation_id, heir_type, heir_name, is_alive, birth_order, metadata)
             VALUES (?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&heir.id)
        .bind(&heir.calculation_id)
        .bind(&heir.heir_type)
        .bind(&heir.heir_name)
        .bind(heir.is_alive)
        .bind(heir.birth_order)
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
        heir_name: Option<String>,
        is_alive: bool,
        birth_order: Option<i32>,
    ) -> Result<Heir> {
        let id = Uuid::new_v4().to_string();
        let heir_type_str = heir_type.to_string();

        // Insert the heir
        sqlx::query(
            r#"
            INSERT INTO heirs (id, calculation_id, heir_type, heir_name, is_alive, birth_order)
            VALUES (?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&id)
        .bind(&calculation_id)
        .bind(&heir_type_str)
        .bind(&heir_name)
        .bind(is_alive)
        .bind(birth_order)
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

    /// Count heirs for a calculation
    pub async fn count_by_calculation_id(&self, calculation_id: String) -> Result<usize> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM heirs WHERE calculation_id = ?")
            .bind(&calculation_id)
            .fetch_one(&self.pool)
            .await
            .map_err(FaraidhError::DatabaseConnection)?;

        Ok(count.0 as usize)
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

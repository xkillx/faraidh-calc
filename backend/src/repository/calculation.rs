use uuid::Uuid;
use sqlx::MySqlPool;

use crate::models::{Calculation, CreateCalculation, UpdateCalculation, CalculationStatus};
use crate::error::{FaraidhError, Result};

pub struct CalculationRepository {
    pool: MySqlPool,
}

impl CalculationRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    /// Create a new calculation
    pub async fn create(&self, data: CreateCalculation) -> Result<Calculation> {
        let id = Uuid::new_v4();

        let calculation = sqlx::query_as::<_, Calculation>(
            r#"
            INSERT INTO calculations (id, estate_amount, debt, will_amount, net_estate, status, user_id)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(id)
        .bind(&data.estate_amount)
        .bind(&data.debt)
        .bind(&data.will_amount)
        .bind(crate::models::Calculation::calculate_net(&data.estate_amount, &data.debt, &data.will_amount))
        .bind(CalculationStatus::Pending)
        .bind(data.user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(calculation)
    }

    /// Get calculation by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Calculation> {
        let calculation = sqlx::query_as::<_, Calculation>(
            "SELECT * FROM calculations WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?
        .ok_or_else(|| FaraidhError::not_found("Calculation", &id.to_string()))?;

        Ok(calculation)
    }

    /// Get all calculations with optional pagination
    pub async fn find_all(&self, limit: Option<u32>, offset: Option<u32>) -> Result<Vec<Calculation>> {
        let limit = limit.unwrap_or(100);
        let offset = offset.unwrap_or(0);

        let calculations = sqlx::query_as::<_, Calculation>(
            "SELECT * FROM calculations ORDER BY created_at DESC LIMIT ? OFFSET ?"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(calculations)
    }

    /// Update calculation
    pub async fn update(&self, id: Uuid, data: UpdateCalculation) -> Result<Calculation> {
        let calculation = sqlx::query_as::<_, Calculation>(
            r#"
            UPDATE calculations
            SET status = ?, net_estate = COALESCE(?, net_estate), updated_at = NOW()
            WHERE id = ?
            "#
        )
        .bind(data.status)
        .bind(data.net_estate)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("not found") {
                FaraidhError::not_found("Calculation", &id.to_string())
            } else {
                FaraidhError::DatabaseConnection(e)
            }
        })?;

        Ok(calculation)
    }

    /// Delete calculation
    pub async fn delete(&self, id: Uuid) -> Result<()> {
        let result = sqlx::query("DELETE FROM calculations WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(FaraidhError::DatabaseConnection)?;

        if result.rows_affected() == 0 {
            return Err(FaraidhError::not_found("Calculation", &id.to_string()));
        }

        Ok(())
    }

    /// Get calculations by user ID
    pub async fn find_by_user(&self, user_id: Uuid, limit: Option<u32>) -> Result<Vec<Calculation>> {
        let limit = limit.unwrap_or(100);

        let calculations = sqlx::query_as::<_, Calculation>(
            "SELECT * FROM calculations WHERE user_id = ? ORDER BY created_at DESC LIMIT ?"
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(calculations)
    }

    /// Get total count of calculations
    pub async fn count(&self) -> Result<u32> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM calculations")
            .fetch_one(&self.pool)
            .await
            .map_err(FaraidhError::DatabaseConnection)?;

        Ok(count.0 as u32)
    }
}

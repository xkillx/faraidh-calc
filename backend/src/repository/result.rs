use uuid::Uuid;
use sqlx::MySqlPool;

use crate::models::{DistributionResult, CreateResult, Share};
use crate::error::{FaraidhError, Result};

pub struct ResultRepository {
    pool: MySqlPool,
}

impl ResultRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    /// Create a new distribution result
    pub async fn create(&self, data: CreateResult) -> Result<DistributionResult> {
        let id = Uuid::new_v4();
        let share_fraction = Share::as_fraction(&data.share);

        let result = sqlx::query_as::<_, DistributionResult>(
            r#"
            INSERT INTO results (id, calculation_id, heir_type, count, share_numerator, share_denominator, share_fraction, amount, quranic_verse, fiqh_rule, explanation)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(id)
        .bind(data.calculation_id)
        .bind(&data.heir_type)
        .bind(data.count)
        .bind(data.share.numerator)
        .bind(data.share.denominator)
        .bind(share_fraction)
        .bind(data.amount)
        .bind(&data.quranic_verse)
        .bind(&data.fiqh_rule)
        .bind(&data.explanation)
        .fetch_one(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(result)
    }

    /// Get result by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<DistributionResult> {
        let result = sqlx::query_as::<_, DistributionResult>(
            "SELECT * FROM results WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?
        .ok_or_else(|| FaraidhError::not_found("Result", &id.to_string()))?;

        Ok(result)
    }

    /// Get all results for a calculation
    pub async fn find_by_calculation(&self, calculation_id: Uuid) -> Result<Vec<DistributionResult>> {
        let results = sqlx::query_as::<_, DistributionResult>(
            "SELECT * FROM results WHERE calculation_id = ?"
        )
        .bind(calculation_id)
        .fetch_all(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(results)
    }

    /// Delete all results for a calculation
    pub async fn delete_by_calculation(&self, calculation_id: Uuid) -> Result<u64> {
        let result = sqlx::query("DELETE FROM results WHERE calculation_id = ?")
            .bind(calculation_id)
            .execute(&self.pool)
            .await
            .map_err(FaraidhError::DatabaseConnection)?;

        Ok(result.rows_affected())
    }

    /// Batch create results for a calculation
    pub async fn create_batch(&self, results: Vec<CreateResult>) -> Result<Vec<DistributionResult>> {
        let mut created = Vec::new();

        for result in results {
            created.push(self.create(result).await?);
        }

        Ok(created)
    }
}

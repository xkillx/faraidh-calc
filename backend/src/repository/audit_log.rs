use uuid::Uuid;
use sqlx::MySqlPool;

use crate::models::{AuditLog, CreateAuditLog, AuditAction};
use crate::error::{FaraidhError, Result};

pub struct AuditLogRepository {
    pool: MySqlPool,
}

impl AuditLogRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    /// Create a new audit log entry
    pub async fn create(&self, data: CreateAuditLog) -> Result<AuditLog> {
        let id = Uuid::new_v4();

        let audit = sqlx::query_as::<_, AuditLog>(
            r#"
            INSERT INTO audit_logs (id, calculation_id, action, previous_state, new_state, performed_by)
            VALUES (?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(id)
        .bind(data.calculation_id)
        .bind(data.action)
        .bind(data.previous_state)
        .bind(data.new_state)
        .bind(data.performed_by)
        .fetch_one(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(audit)
    }

    /// Get audit log by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<AuditLog> {
        let audit = sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?
        .ok_or_else(|| FaraidhError::not_found("AuditLog", &id.to_string()))?;

        Ok(audit)
    }

    /// Get all audit logs for a calculation
    pub async fn find_by_calculation(&self, calculation_id: Uuid) -> Result<Vec<AuditLog>> {
        let audits = sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs WHERE calculation_id = ? ORDER BY performed_at DESC"
        )
        .bind(calculation_id)
        .fetch_all(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(audits)
    }

    /// Get audit logs with pagination
    pub async fn find_all(&self, limit: Option<u32>, offset: Option<u32>) -> Result<Vec<AuditLog>> {
        let limit = limit.unwrap_or(100);
        let offset = offset.unwrap_or(0);

        let audits = sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs ORDER BY performed_at DESC LIMIT ? OFFSET ?"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(audits)
    }

    /// Get audit logs by action type
    pub async fn find_by_action(&self, action: AuditAction, limit: Option<u32>) -> Result<Vec<AuditLog>> {
        let limit = limit.unwrap_or(100);

        let audits = sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs WHERE action = ? ORDER BY performed_at DESC LIMIT ?"
        )
        .bind(action)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(FaraidhError::DatabaseConnection)?;

        Ok(audits)
    }
}

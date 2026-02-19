use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub calculation_id: Option<Uuid>,
    pub action: AuditAction,
    pub previous_state: Option<serde_json::Value>,
    pub new_state: Option<serde_json::Value>,
    pub performed_by: Option<String>,
    pub performed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "lowercase")]
pub enum AuditAction {
    Create,
    Update,
    Delete,
    Calculate,
    Export,
    View,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateAuditLog {
    pub calculation_id: Option<Uuid>,
    pub action: AuditAction,
    pub previous_state: Option<serde_json::Value>,
    pub new_state: Option<serde_json::Value>,
    pub performed_by: Option<String>,
}

impl AuditLog {
    pub fn new(data: CreateAuditLog) -> Self {
        Self {
            id: Uuid::new_v4(),
            calculation_id: data.calculation_id,
            action: data.action,
            previous_state: data.previous_state,
            new_state: data.new_state,
            performed_by: data.performed_by,
            performed_at: Utc::now(),
        }
    }
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Heir {
    pub id: Uuid,
    pub calculation_id: Uuid,
    pub heir_type: HeirType,
    pub count: i32,
    pub is_alive: bool,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "snake_case")]
pub enum HeirType {
    Husband,
    Wife,
    Father,
    Mother,
    Grandfather,
    Grandmother,
    Son,
    Daughter,
    Grandson,
    Granddaughter,
    FullBrother,
    FullSister,
    PaternalBrother,
    PaternalSister,
    MaternalBrother,
    MaternalSister,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateHeir {
    pub calculation_id: Uuid,
    pub heir_type: HeirType,
    pub count: i32,
    pub is_alive: bool,
    pub metadata: Option<serde_json::Value>,
}

impl Heir {
    pub fn new(calculation_id: Uuid, heir_type: HeirType, count: i32) -> Self {
        Self {
            id: Uuid::new_v4(),
            calculation_id,
            heir_type,
            count,
            is_alive: true,
            metadata: None,
            created_at: Utc::now(),
        }
    }
}

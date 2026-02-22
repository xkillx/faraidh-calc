use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Heir {
    pub id: String,
    pub calculation_id: String,
    pub heir_type: String,  // Stored as VARCHAR in database
    pub count: i32,
    pub is_alive: bool,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

// Implement FromStr for converting from database VARCHAR
impl std::str::FromStr for HeirType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Husband" => Ok(HeirType::Husband),
            "Wife" => Ok(HeirType::Wife),
            "Father" => Ok(HeirType::Father),
            "Mother" => Ok(HeirType::Mother),
            "Grandfather" => Ok(HeirType::Grandfather),
            "Grandmother" => Ok(HeirType::Grandmother),
            "Son" => Ok(HeirType::Son),
            "Daughter" => Ok(HeirType::Daughter),
            "Grandson" => Ok(HeirType::Grandson),
            "Granddaughter" => Ok(HeirType::Granddaughter),
            "FullBrother" => Ok(HeirType::FullBrother),
            "FullSister" => Ok(HeirType::FullSister),
            "PaternalBrother" => Ok(HeirType::PaternalBrother),
            "PaternalSister" => Ok(HeirType::PaternalSister),
            "MaternalBrother" => Ok(HeirType::MaternalBrother),
            "MaternalSister" => Ok(HeirType::MaternalSister),
            _ => Err(format!("Unknown heir type: {}", s)),
        }
    }
}

impl std::fmt::Display for HeirType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HeirType::Husband => write!(f, "Husband"),
            HeirType::Wife => write!(f, "Wife"),
            HeirType::Father => write!(f, "Father"),
            HeirType::Mother => write!(f, "Mother"),
            HeirType::Grandfather => write!(f, "Grandfather"),
            HeirType::Grandmother => write!(f, "Grandmother"),
            HeirType::Son => write!(f, "Son"),
            HeirType::Daughter => write!(f, "Daughter"),
            HeirType::Grandson => write!(f, "Grandson"),
            HeirType::Granddaughter => write!(f, "Granddaughter"),
            HeirType::FullBrother => write!(f, "FullBrother"),
            HeirType::FullSister => write!(f, "FullSister"),
            HeirType::PaternalBrother => write!(f, "PaternalBrother"),
            HeirType::PaternalSister => write!(f, "PaternalSister"),
            HeirType::MaternalBrother => write!(f, "MaternalBrother"),
            HeirType::MaternalSister => write!(f, "MaternalSister"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateHeir {
    pub calculation_id: String,
    pub heir_type: HeirType,
    pub count: i32,
    pub is_alive: bool,
    pub metadata: Option<serde_json::Value>,
}

impl Heir {
    pub fn new(calculation_id: String, heir_type: HeirType, count: i32) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            calculation_id,
            heir_type: heir_type.to_string(),
            count,
            is_alive: true,
            metadata: None,
            created_at: Utc::now(),
        }
    }
}

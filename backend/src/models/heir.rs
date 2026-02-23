use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Heir {
    pub id: String,
    pub calculation_id: String,
    pub heir_type: String,  // Stored as VARCHAR in database
    pub heir_name: Option<String>,  // NEW: Individual name
    pub is_alive: bool,
    pub birth_order: Option<i32>,   // NEW: Birth order among siblings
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
            "husband" => Ok(HeirType::Husband),
            "wife" => Ok(HeirType::Wife),
            "father" => Ok(HeirType::Father),
            "mother" => Ok(HeirType::Mother),
            "grandfather" => Ok(HeirType::Grandfather),
            "grandmother" => Ok(HeirType::Grandmother),
            "son" => Ok(HeirType::Son),
            "daughter" => Ok(HeirType::Daughter),
            "grandson" => Ok(HeirType::Grandson),
            "granddaughter" => Ok(HeirType::Granddaughter),
            "full_brother" => Ok(HeirType::FullBrother),
            "full_sister" => Ok(HeirType::FullSister),
            "paternal_brother" => Ok(HeirType::PaternalBrother),
            "paternal_sister" => Ok(HeirType::PaternalSister),
            "maternal_brother" => Ok(HeirType::MaternalBrother),
            "maternal_sister" => Ok(HeirType::MaternalSister),
            _ => Err(format!("Unknown heir type: {}", s)),
        }
    }
}

impl std::fmt::Display for HeirType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HeirType::Husband => write!(f, "husband"),
            HeirType::Wife => write!(f, "wife"),
            HeirType::Father => write!(f, "father"),
            HeirType::Mother => write!(f, "mother"),
            HeirType::Grandfather => write!(f, "grandfather"),
            HeirType::Grandmother => write!(f, "grandmother"),
            HeirType::Son => write!(f, "son"),
            HeirType::Daughter => write!(f, "daughter"),
            HeirType::Grandson => write!(f, "grandson"),
            HeirType::Granddaughter => write!(f, "granddaughter"),
            HeirType::FullBrother => write!(f, "full_brother"),
            HeirType::FullSister => write!(f, "full_sister"),
            HeirType::PaternalBrother => write!(f, "paternal_brother"),
            HeirType::PaternalSister => write!(f, "paternal_sister"),
            HeirType::MaternalBrother => write!(f, "maternal_brother"),
            HeirType::MaternalSister => write!(f, "maternal_sister"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateHeir {
    pub calculation_id: String,
    pub heir_type: HeirType,
    pub heir_name: Option<String>,  // NEW
    pub is_alive: bool,
    pub birth_order: Option<i32>,   // NEW
    pub metadata: Option<serde_json::Value>,
}

impl Heir {
    pub fn new(calculation_id: String, heir_type: HeirType, heir_name: Option<String>, birth_order: Option<i32>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            calculation_id,
            heir_type: heir_type.to_string(),
            heir_name,
            is_alive: true,
            birth_order,
            metadata: None,
            created_at: Utc::now(),
        }
    }
}

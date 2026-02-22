use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Monetary amount stored as string for exact precision
pub type Amount = String;

/// UUID stored as string for MySQL CHAR(36) compatibility
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct UuidAsString(pub String);

impl From<Uuid> for UuidAsString {
    fn from(uuid: Uuid) -> Self {
        Self(uuid.to_string())
    }
}

impl From<UuidAsString> for Uuid {
    fn from(val: UuidAsString) -> Self {
        Uuid::parse_str(&val.0).expect("Invalid UUID string")
    }
}

impl Default for UuidAsString {
    fn default() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Calculation {
    pub id: String,
    pub estate_amount: Amount,
    pub debt: Amount,
    pub will_amount: Amount,
    pub net_estate: Amount,
    pub status: String,
    pub user_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CalculationStatus {
    Pending,
    Completed,
    Failed,
}

impl AsRef<str> for CalculationStatus {
    fn as_ref(&self) -> &str {
        match self {
            Self::Pending => "pending",
            Self::Completed => "completed",
            Self::Failed => "failed",
        }
    }
}

impl std::fmt::Display for CalculationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}

impl std::str::FromStr for CalculationStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(Self::Pending),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            _ => Err(format!("Unknown status: {}", s)),
        }
    }
}

impl Calculation {
    pub fn new(
        estate_amount: Amount,
        debt: Amount,
        will_amount: Amount,
    ) -> Self {
        let id = Uuid::new_v4().to_string();
        let net_estate = Self::calculate_net(&estate_amount, &debt, &will_amount);

        Self {
            id,
            estate_amount,
            debt,
            will_amount,
            net_estate,
            status: "pending".to_string(),
            user_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    pub fn calculate_net(estate: &str, debt: &str, will: &str) -> String {
        // Simple string parsing for now - will be improved in Day 3 with proper decimal math
        let e: f64 = estate.parse().unwrap_or(0.0);
        let d: f64 = debt.parse().unwrap_or(0.0);
        let w: f64 = will.parse().unwrap_or(0.0);
        format!("{:.2}", e - d - w)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateCalculation {
    pub estate_amount: Amount,
    pub debt: Amount,
    pub will_amount: Amount,
    pub user_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateCalculation {
    pub status: String,
    pub net_estate: Option<Amount>,
}

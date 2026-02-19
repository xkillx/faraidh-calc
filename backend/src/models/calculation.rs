use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Monetary amount stored as string for exact precision
pub type Amount = String;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Calculation {
    pub id: Uuid,
    pub estate_amount: Amount,
    pub debt: Amount,
    pub will_amount: Amount,
    pub net_estate: Amount,
    pub status: CalculationStatus,
    pub user_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "lowercase")]
pub enum CalculationStatus {
    Pending,
    Completed,
    Failed,
}

impl Calculation {
    pub fn new(
        estate_amount: Amount,
        debt: Amount,
        will_amount: Amount,
    ) -> Self {
        let id = Uuid::new_v4();
        let net_estate = Self::calculate_net(&estate_amount, &debt, &will_amount);

        Self {
            id,
            estate_amount,
            debt,
            will_amount,
            net_estate,
            status: CalculationStatus::Pending,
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
    pub user_id: Option<Uuid>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateCalculation {
    pub status: CalculationStatus,
    pub net_estate: Option<Amount>,
}

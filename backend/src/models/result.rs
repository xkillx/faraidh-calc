use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::FromRow;

/// Monetary amount stored as string for exact precision
pub type Amount = String;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DistributionResult {
    pub id: Uuid,
    pub calculation_id: Uuid,
    pub heir_type: String,
    pub count: i32,
    pub share_numerator: i32,
    pub share_denominator: i32,
    pub share_fraction: String,
    pub amount: Amount,
    pub quranic_verse: Option<String>,
    pub fiqh_rule: Option<String>,
    pub explanation: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Share {
    pub numerator: i32,
    pub denominator: i32,
}

impl Share {
    pub fn new(numerator: i32, denominator: i32) -> Self {
        Self { numerator, denominator }
    }

    pub fn as_fraction(&self) -> String {
        format!("{:.6}", self.numerator as f64 / self.denominator as f64)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateResult {
    pub calculation_id: Uuid,
    pub heir_type: String,
    pub count: i32,
    pub share: Share,
    pub amount: Amount,
    pub quranic_verse: Option<String>,
    pub fiqh_rule: Option<String>,
    pub explanation: Option<String>,
}

impl DistributionResult {
    pub fn new(calc_id: Uuid, data: CreateResult) -> Self {
        let share_fraction = data.share.as_fraction();

        Self {
            id: Uuid::new_v4(),
            calculation_id: calc_id,
            heir_type: data.heir_type,
            count: data.count,
            share_numerator: data.share.numerator,
            share_denominator: data.share.denominator,
            share_fraction,
            amount: data.amount,
            quranic_verse: data.quranic_verse,
            fiqh_rule: data.fiqh_rule,
            explanation: data.explanation,
            created_at: Utc::now(),
        }
    }
}

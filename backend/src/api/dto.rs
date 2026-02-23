use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::HeirType;
use crate::models::HeirType as ModelHeirType;

// Custom validation functions
fn validate_positive_amount(amount: &str) -> Result<(), validator::ValidationError> {
    match amount.parse::<f64>() {
        Ok(value) if value > 0.0 => Ok(()),
        Ok(_) => Err(validator::ValidationError::new("must be positive")),
        Err(_) => Err(validator::ValidationError::new("must be a valid number")),
    }
}

fn validate_non_negative_amount(amount: &str) -> Result<(), validator::ValidationError> {
    match amount.parse::<f64>() {
        Ok(value) if value >= 0.0 => Ok(()),
        Ok(_) => Err(validator::ValidationError::new("must be non-negative")),
        Err(_) => Err(validator::ValidationError::new("must be a valid number")),
    }
}

/// Custom deserializer for heir type
fn deserialize_heir_type<'de, D>(deserializer: D) -> Result<HeirType, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    s.parse().map_err(serde::de::Error::custom)
}

/// Request body for calculation endpoint
#[derive(Debug, Deserialize)]
pub struct CalculateRequest {
    /// Total estate amount (gross value before deductions)
    pub estate_amount: String,

    /// Debt amount to deduct from estate
    #[serde(default = "default_zero")]
    pub debt: String,

    /// Will/bequest amount (max 1/3 of net estate)
    #[serde(default = "default_zero")]
    pub will_amount: String,

    /// List of heirs with their types and counts (legacy format)
    #[serde(default)]
    pub heirs: Vec<HeirInput>,

    /// List of individual heirs with names (new format)
    #[serde(default)]
    pub individual_heirs: Vec<IndividualHeirInput>,
}

// Manual validation implementation for CalculateRequest
impl Validate for CalculateRequest {
    fn validate(&self) -> Result<(), validator::ValidationErrors> {
        let mut errors = validator::ValidationErrors::new();

        // Validate estate_amount
        if let Err(_) = validate_positive_amount(&self.estate_amount) {
            errors.add(
                "estate_amount",
                validator::ValidationError::new("must be positive"),
            );
        }

        // Validate debt
        if let Err(_) = validate_non_negative_amount(&self.debt) {
            errors.add(
                "debt",
                validator::ValidationError::new("must be non-negative"),
            );
        }

        // Validate will_amount
        if let Err(_) = validate_non_negative_amount(&self.will_amount) {
            errors.add(
                "will_amount",
                validator::ValidationError::new("must be non-negative"),
            );
        }

        // Validate that at least one heir format is provided
        if self.heirs.is_empty() && self.individual_heirs.is_empty() {
            errors.add(
                "_heirs",
                validator::ValidationError::new("At least one heir must be specified"),
            );
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

fn default_zero() -> String { "0".to_string() }

/// Input for a single heir type (legacy format)
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct HeirInput {
    /// Type of heir
    #[serde(deserialize_with = "deserialize_heir_type")]
    pub heir_type: HeirType,

    /// Number of heirs of this type
    #[validate(range(min = 1, max = 100, message = "Heir count must be between 1 and 100"))]
    pub count: u32,
}

/// Input for an individual heir with name
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct IndividualHeirInput {
    /// Type of heir
    #[serde(deserialize_with = "deserialize_heir_type")]
    pub heir_type: HeirType,

    /// Optional name for this individual heir
    #[validate(length(max = 255))]
    pub name: Option<String>,

    /// Birth order among siblings of same type (optional)
    pub birth_order: Option<u32>,
}

/// Response for successful calculation
#[derive(Debug, Serialize)]
pub struct CalculateResponse {
    /// Unique calculation identifier
    pub id: String,

    /// Estate breakdown
    pub estate: EstateBreakdown,

    /// Distribution results for each heir
    pub heirs: Vec<HeirDistribution>,

    /// Calculation status
    pub status: String,

    /// Whether aul (proportional reduction) was applied
    pub has_aul: bool,

    /// Warnings or special case information
    pub warnings: Vec<String>,

    /// Calculation timestamp
    pub created_at: DateTime<Utc>,
}

/// Estate breakdown in response
#[derive(Debug, Serialize)]
pub struct EstateBreakdown {
    /// Gross estate value
    pub gross: String,

    /// Debt amount deducted
    pub debt: String,

    /// Will/bequest amount deducted
    pub will: String,

    /// Net estate available for distribution
    pub net: String,
}

/// Distribution result for a single heir
#[derive(Debug, Serialize)]
pub struct HeirDistribution {
    /// Unique identifier for this individual heir
    pub id: String,

    /// Name of this individual heir (if provided)
    pub name: Option<String>,

    /// Type of heir
    pub heir_type: HeirType,

    /// Number of heirs of this type
    pub count: u32,

    /// Share fraction representation
    pub fraction: FractionDto,

    /// Share as percentage (for display only)
    pub percentage: String,

    /// Actual monetary amount received
    pub amount: String,

    /// Type of share (fixed, residual, or adjusted)
    pub share_type: String,

    /// Fiqh explanation for this share
    pub explanation: String,

    /// Quranic verse reference (if applicable)
    pub verse_reference: Option<String>,
}

/// Fraction representation
#[derive(Debug, Clone, Serialize)]
pub struct FractionDto {
    /// Numerator
    pub numerator: String,

    /// Denominator
    pub denominator: String,

    /// Fraction as string (e.g., "1/8")
    pub display: String,
}

/// Response for calculation list
#[derive(Debug, Serialize)]
pub struct CalculationsListResponse {
    /// List of calculations
    pub calculations: Vec<CalculationSummary>,

    /// Pagination metadata
    pub pagination: PaginationMeta,
}

/// Summary of a calculation for list view
#[derive(Debug, Serialize)]
pub struct CalculationSummary {
    /// Calculation ID
    pub id: String,

    /// Net estate amount
    pub net_estate: String,

    /// Number of heirs
    pub heir_count: usize,

    /// Calculation status
    pub status: String,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,
}

/// Pagination metadata
#[derive(Debug, Serialize)]
pub struct PaginationMeta {
    /// Current page number
    pub page: u32,

    /// Number of items per page
    pub limit: u32,

    /// Total number of items
    pub total: u32,

    /// Total number of pages
    pub total_pages: u32,
}

/// Response for single calculation retrieval
#[derive(Debug, Serialize)]
pub struct CalculationDetailResponse {
    /// Calculation ID
    pub id: String,

    /// Estate breakdown
    pub estate: EstateBreakdown,

    /// Distribution results
    pub heirs: Vec<HeirDistribution>,

    /// Calculation status
    pub status: String,

    /// Warnings
    pub warnings: Vec<String>,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

/// Error response format
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    /// Error code/identifier
    pub code: String,

    /// Human-readable error message
    pub message: String,

    /// Detailed validation errors (if applicable)
    pub errors: Option<Vec<ValidationError>>,

    /// Request tracing identifier
    pub request_id: String,

    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Single validation error
#[derive(Debug, Serialize)]
pub struct ValidationError {
    /// Field name that failed validation
    pub field: String,

    /// Error message
    pub message: String,
}

/// Health check response
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    /// Service status
    pub status: String,

    /// Service version
    pub version: String,

    /// Database connectivity status
    pub database: String,

    /// Timestamp
    pub timestamp: DateTime<Utc>,
}

/// Query parameters for calculations list
#[derive(Debug, Deserialize)]
pub struct ListQueryParams {
    /// Page number (default: 1)
    #[serde(default = "default_page")]
    pub page: u32,

    /// Items per page (default: 20, max: 100)
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn default_page() -> u32 { 1 }

fn default_limit() -> u32 { 20 }

impl From<ModelHeirType> for HeirType {
    fn from(value: ModelHeirType) -> Self {
        match value {
            ModelHeirType::Husband => HeirType::Husband,
            ModelHeirType::Wife => HeirType::Wife,
            ModelHeirType::Father => HeirType::Father,
            ModelHeirType::Mother => HeirType::Mother,
            ModelHeirType::Grandfather => HeirType::PaternalGrandfather,
            ModelHeirType::Grandmother => HeirType::PaternalGrandmother,
            ModelHeirType::Son => HeirType::Son,
            ModelHeirType::Daughter => HeirType::Daughter,
            ModelHeirType::Grandson => HeirType::Grandson,
            ModelHeirType::Granddaughter => HeirType::Granddaughter,
            ModelHeirType::FullBrother => HeirType::FullBrother,
            ModelHeirType::FullSister => HeirType::FullSister,
            ModelHeirType::PaternalBrother => HeirType::PaternalHalfBrother,
            ModelHeirType::PaternalSister => HeirType::PaternalHalfSister,
            ModelHeirType::MaternalBrother => HeirType::MaternalBrother,
            ModelHeirType::MaternalSister => HeirType::MaternalSister,
        }
    }
}

impl From<HeirType> for ModelHeirType {
    fn from(value: HeirType) -> Self {
        match value {
            HeirType::Husband => ModelHeirType::Husband,
            HeirType::Wife => ModelHeirType::Wife,
            HeirType::Father => ModelHeirType::Father,
            HeirType::Mother => ModelHeirType::Mother,
            HeirType::PaternalGrandfather => ModelHeirType::Grandfather,
            HeirType::PaternalGrandmother => ModelHeirType::Grandmother,
            HeirType::MaternalGrandmother => ModelHeirType::Grandmother, // Map to grandmother
            HeirType::Son => ModelHeirType::Son,
            HeirType::Daughter => ModelHeirType::Daughter,
            HeirType::Grandson => ModelHeirType::Grandson,
            HeirType::Granddaughter => ModelHeirType::Granddaughter,
            HeirType::FullBrother => ModelHeirType::FullBrother,
            HeirType::FullSister => ModelHeirType::FullSister,
            HeirType::PaternalHalfBrother => ModelHeirType::PaternalBrother,
            HeirType::PaternalHalfSister => ModelHeirType::PaternalSister,
            HeirType::MaternalBrother => ModelHeirType::MaternalBrother,
            HeirType::MaternalSister => ModelHeirType::MaternalSister,
            HeirType::Unknown => ModelHeirType::Father, // Fallback mapping
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_request_validation() {
        let valid_request = CalculateRequest {
            estate_amount: "100000000".to_string(),
            debt: "0".to_string(),
            will_amount: "0".to_string(),
            heirs: vec![HeirInput {
                heir_type: HeirType::Wife,
                count: 1,
            }],
            individual_heirs: vec![],
        };

        assert!(valid_request.validate().is_ok());
    }

    #[test]
    fn test_negative_estate_fails_validation() {
        let invalid_request = CalculateRequest {
            estate_amount: "-100000".to_string(),
            debt: "0".to_string(),
            will_amount: "0".to_string(),
            heirs: vec![HeirInput {
                heir_type: HeirType::Wife,
                count: 1,
            }],
            individual_heirs: vec![],
        };

        assert!(invalid_request.validate().is_err());
    }

    #[test]
    fn test_empty_heirs_fails_validation() {
        let invalid_request = CalculateRequest {
            estate_amount: "100000000".to_string(),
            debt: "0".to_string(),
            will_amount: "0".to_string(),
            heirs: vec![],
            individual_heirs: vec![],
        };

        assert!(invalid_request.validate().is_err());
    }
}

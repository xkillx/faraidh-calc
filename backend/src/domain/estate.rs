use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents the estate to be distributed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Estate {
    /// Total gross estate value
    pub gross_amount: String,
    /// Outstanding debts
    pub debt: String,
    /// Funeral expenses
    pub funeral_expenses: String,
    /// Bequest/will amount (max 1/3 of net estate after debts)
    pub bequest: String,
    /// Calculated net estate available for distribution
    pub net_amount: String,
}

impl Estate {
    /// Create a new estate with the given values
    pub fn new(gross_amount: String, debt: String, bequest: String) -> Result<Self, String> {
        // Parse amounts as decimals
        let gross: i64 = gross_amount.parse().map_err(|_| "Invalid gross amount".to_string())?;
        let debt_amount: i64 = debt.parse().map_err(|_| "Invalid debt amount".to_string())?;
        let bequest_amount: i64 = bequest.parse().map_err(|_| "Invalid bequest amount".to_string())?;

        // Validate non-negative values
        if gross < 0 {
            return Err("Gross amount cannot be negative".to_string());
        }
        if debt_amount < 0 {
            return Err("Debt cannot be negative".to_string());
        }
        if bequest_amount < 0 {
            return Err("Bequest cannot be negative".to_string());
        }

        // Check if debt exceeds gross (before calculating bequest limit)
        if debt_amount > gross {
            return Err("Debt exceeds gross estate amount".to_string());
        }

        // Calculate net amount
        let net_amount = gross - debt_amount - bequest_amount;

        // Check if bequest exceeds 1/3 of (gross - debt)
        let after_debt = gross - debt_amount;
        let max_bequest = after_debt / 3;
        if bequest_amount > max_bequest {
            return Err(format!(
                "Bequest exceeds 1/3 of net estate after debts. Max allowed: {}, Got: {}",
                max_bequest, bequest_amount
            ));
        }

        Ok(Self {
            gross_amount,
            debt,
            funeral_expenses: "0".to_string(),
            bequest,
            net_amount: net_amount.to_string(),
        })
    }

    /// Create estate with funeral expenses included
    pub fn with_funeral_expenses(
        gross_amount: String,
        debt: String,
        funeral_expenses: String,
        bequest: String,
    ) -> Result<Self, String> {
        // Parse amounts
        let gross: i64 = gross_amount.parse().map_err(|_| "Invalid gross amount".to_string())?;
        let debt_amount: i64 = debt.parse().map_err(|_| "Invalid debt amount".to_string())?;
        let funeral: i64 = funeral_expenses.parse().map_err(|_| "Invalid funeral expenses".to_string())?;
        let bequest_amount: i64 = bequest.parse().map_err(|_| "Invalid bequest amount".to_string())?;

        // Validate non-negative values
        if gross < 0 {
            return Err("Gross amount cannot be negative".to_string());
        }
        if debt_amount < 0 {
            return Err("Debt cannot be negative".to_string());
        }
        if funeral < 0 {
            return Err("Funeral expenses cannot be negative".to_string());
        }
        if bequest_amount < 0 {
            return Err("Bequest cannot be negative".to_string());
        }

        // Calculate net amount
        let net_amount = gross - debt_amount - funeral - bequest_amount;

        // Check bequest limit
        let after_debt_and_funeral = gross - debt_amount - funeral;
        let max_bequest = after_debt_and_funeral / 3;
        if bequest_amount > max_bequest {
            return Err(format!(
                "Bequest exceeds 1/3 of net estate after debts and funeral expenses"
            ));
        }

        // Check if deductions exceed gross
        let total_deductions = debt_amount + funeral + bequest_amount;
        if total_deductions > gross {
            return Err("Total deductions exceed gross estate amount".to_string());
        }

        Ok(Self {
            gross_amount,
            debt,
            funeral_expenses,
            bequest,
            net_amount: net_amount.to_string(),
        })
    }

    /// Get net amount as i64
    pub fn net_amount_i64(&self) -> i64 {
        self.net_amount.parse().unwrap_or(0)
    }

    /// Check if net estate is zero or negative
    pub fn is_insufficient(&self) -> bool {
        self.net_amount_i64() <= 0
    }
}

impl fmt::Display for Estate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Estate: {} - Debt: {} - Funeral: {} - Bequest: {} = Net: {}",
            self.gross_amount, self.debt, self.funeral_expenses, self.bequest, self.net_amount
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ==================== TC-ESTATE-001: Gross Estate Validation ====================
    #[test]
    fn test_estate_creation_positive_value() {
        // TC-ESTATE-001: Verify gross estate accepts valid positive values
        let estate = Estate::new("100000000".to_string(), "10000000".to_string(), "5000000".to_string()).unwrap();
        assert_eq!(estate.net_amount, "85000000");
        assert!(!estate.is_insufficient());
    }

    // ==================== TC-ESTATE-002: Negative Gross Estate Rejection ====================
    #[test]
    fn test_negative_gross_estate_rejected() {
        // TC-ESTATE-002: Verify negative gross estate is rejected
        let result = Estate::new("-1000".to_string(), "0".to_string(), "0".to_string());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Gross amount cannot be negative"));
    }

    #[test]
    fn test_negative_debt_rejected() {
        let result = Estate::new("100000".to_string(), "-5000".to_string(), "0".to_string());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Debt cannot be negative"));
    }

    #[test]
    fn test_negative_bequest_rejected() {
        let result = Estate::new("100000".to_string(), "0".to_string(), "-10000".to_string());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Bequest cannot be negative"));
    }

    // ==================== TC-ESTATE-003: Debt Cannot Exceed Gross Estate ====================
    #[test]
    fn test_debt_exceeds_gross() {
        // TC-ESTATE-003: Verify debt validation
        let result = Estate::new("100000".to_string(), "150000".to_string(), "0".to_string());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Debt exceeds gross estate amount"));
    }

    #[test]
    fn test_debt_equals_gross() {
        // Edge case: debt equals gross estate
        let estate = Estate::new("100000".to_string(), "100000".to_string(), "0".to_string()).unwrap();
        assert_eq!(estate.net_amount, "0");
        assert!(estate.is_insufficient());
    }

    // ==================== TC-ESTATE-004: Bequest Maximum 1/3 Validation ====================
    #[test]
    fn test_bequest_exceeds_one_third() {
        // TC-ESTATE-004: Bequest exceeds 1/3 of net estate after debts
        let result = Estate::new("100000".to_string(), "0".to_string(), "40000".to_string());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Bequest exceeds 1/3"));
    }

    #[test]
    fn test_bequest_exceeds_one_third_with_debt() {
        // Estate 100000, debt 10000, max bequest = (100000 - 10000) / 3 = 30000
        let result = Estate::new("100000".to_string(), "10000".to_string(), "35000".to_string());
        assert!(result.is_err());
    }

    // ==================== TC-ESTATE-005: Bequest Exactly 1/3 Accepted ====================
    #[test]
    fn test_bequest_exactly_one_third() {
        // TC-ESTATE-005: Bequest at exactly 1/3 boundary
        // Estate 99000, max bequest = 33000
        let estate = Estate::new("99000".to_string(), "0".to_string(), "33000".to_string()).unwrap();
        assert_eq!(estate.net_amount, "66000");
        assert!(!estate.is_insufficient());
    }

    #[test]
    fn test_bequest_one_third_with_debt() {
        // Estate 100000, debt 10000, max bequest = 30000
        let estate = Estate::new("100000".to_string(), "10000".to_string(), "30000".to_string()).unwrap();
        assert_eq!(estate.net_amount, "60000");
    }

    // ==================== TC-ESTATE-006: Net Estate Calculation Order ====================
    #[test]
    fn test_deduction_order() {
        // TC-ESTATE-006: Verify proper deduction order
        // Gross: 100000
        // Step 1: After debt (10000) = 90000
        // Step 2: After funeral (5000) = 85000
        // Step 3: After bequest (15000, which is 1/3 of 45000) = 70000
        let estate = Estate::with_funeral_expenses(
            "100000".to_string(),
            "10000".to_string(),
            "5000".to_string(),
            "15000".to_string(),
        )
        .unwrap();
        assert_eq!(estate.gross_amount, "100000");
        assert_eq!(estate.debt, "10000");
        assert_eq!(estate.funeral_expenses, "5000");
        assert_eq!(estate.bequest, "15000");
        assert_eq!(estate.net_amount, "70000");
    }

    #[test]
    fn test_net_amount_i64() {
        let estate = Estate::new("100000".to_string(), "20000".to_string(), "10000".to_string()).unwrap();
        assert_eq!(estate.net_amount_i64(), 70000);
    }

    #[test]
    fn test_with_funeral_expenses() {
        let estate = Estate::with_funeral_expenses(
            "100000000".to_string(),
            "10000000".to_string(),
            "5000000".to_string(),
            "5000000".to_string(),
        )
        .unwrap();
        assert_eq!(estate.net_amount, "80000000");
    }

    #[test]
    fn test_negative_funeral_expenses_rejected() {
        let result = Estate::with_funeral_expenses(
            "100000".to_string(),
            "0".to_string(),
            "-5000".to_string(),
            "0".to_string(),
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Funeral expenses cannot be negative"));
    }

    #[test]
    fn test_total_deductions_exceed_gross() {
        let result = Estate::with_funeral_expenses(
            "100000".to_string(),
            "40000".to_string(),
            "30000".to_string(),
            "40000".to_string(), // Total deductions = 110000 > 100000
        );
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Total deductions exceed gross estate amount"));
    }

    #[test]
    fn test_zero_gross_estate() {
        // TC-EDGE-001: Handle estate = 0
        let estate = Estate::new("0".to_string(), "0".to_string(), "0".to_string()).unwrap();
        assert_eq!(estate.net_amount, "0");
        assert!(estate.is_insufficient());
    }

    #[test]
    fn test_zero_net_after_deductions() {
        // Estate exactly equals all deductions
        let estate = Estate::new("100000".to_string(), "50000".to_string(), "16666".to_string()).unwrap();
        // 100000 - 50000 - 16666 = 33334
        assert_eq!(estate.net_amount, "33334");
    }

    #[test]
    fn test_invalid_parse() {
        // TC-EDGE-002: Handle invalid input
        let result = Estate::new("invalid".to_string(), "0".to_string(), "0".to_string());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid gross amount"));
    }

    #[test]
    fn test_estate_display() {
        let estate = Estate::new("100000".to_string(), "10000".to_string(), "5000".to_string()).unwrap();
        let display = format!("{}", estate);
        assert!(display.contains("100000"));
        assert!(display.contains("10000"));
        assert!(display.contains("5000"));
        assert!(display.contains("85000"));
    }
}

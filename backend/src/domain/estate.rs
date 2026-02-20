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

    #[test]
    fn test_estate_creation() {
        let estate = Estate::new("100000000".to_string(), "10000000".to_string(), "5000000".to_string()).unwrap();
        assert_eq!(estate.net_amount, "85000000");
    }

    #[test]
    fn test_bequest_exceeds_limit() {
        let result = Estate::new("100000000".to_string(), "0".to_string(), "40000000".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_debt_exceeds_gross() {
        let result = Estate::new("100000000".to_string(), "150000000".to_string(), "0".to_string());
        assert!(result.is_err());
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
}

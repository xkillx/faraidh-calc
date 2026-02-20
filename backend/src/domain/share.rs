use crate::math::Fraction;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Type of share an heir receives
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShareType {
    /// Fixed share from Quran (Ashabul Furudh)
    #[serde(rename = "fixed")]
    Fixed,
    /// Residual share after fixed shares (Asabah)
    #[serde(rename = "residual")]
    Residual,
    /// Adjusted share due to aul (overflow reduction)
    #[serde(rename = "aul_adjusted")]
    AulAdjusted,
    /// Returned share due to radd (when no asabah exists)
    #[serde(rename = "radd")]
    Radd,
}

/// Represents a portion of estate given to an heir
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Share {
    /// Fraction representation (exact)
    pub fraction: Fraction,
    /// Decimal approximation for display
    pub decimal: String,
    /// Percentage for display (e.g., "12.50%")
    pub percentage: String,
    /// Actual monetary amount
    pub amount: String,
    /// Type of share
    pub share_type: ShareType,
    /// Quranic verse reference for fixed shares
    pub verse_reference: Option<String>,
    /// Explanation of why this share was given
    pub explanation: String,
}

impl Share {
    /// Create a new share
    pub fn new(
        fraction: Fraction,
        net_estate: i64,
        share_type: ShareType,
        explanation: &str,
    ) -> Self {
        let decimal = fraction.to_decimal_string(6);
        let percentage = Self::calculate_percentage(&fraction);
        let amount = Self::calculate_amount(&fraction, net_estate);

        Self {
            fraction,
            decimal,
            percentage,
            amount,
            share_type,
            verse_reference: None,
            explanation: explanation.to_string(),
        }
    }

    /// Create a fixed share with verse reference
    pub fn fixed_share(fraction: Fraction, net_estate: i64, explanation: &str, verse: &str) -> Self {
        let decimal = fraction.to_decimal_string(6);
        let percentage = Self::calculate_percentage(&fraction);
        let amount = Self::calculate_amount(&fraction, net_estate);

        Self {
            fraction,
            decimal,
            percentage,
            amount,
            share_type: ShareType::Fixed,
            verse_reference: Some(verse.to_string()),
            explanation: explanation.to_string(),
        }
    }

    /// Create a residual share
    pub fn residual_share(fraction: Fraction, net_estate: i64, explanation: &str) -> Self {
        Self::new(fraction, net_estate, ShareType::Residual, explanation)
    }

    /// Calculate monetary amount from fraction
    fn calculate_amount(fraction: &Fraction, net_estate: i64) -> String {
        if net_estate == 0 {
            return "0".to_string();
        }

        // amount = fraction * net_estate
        let estate_fraction = Fraction::new(net_estate, 1);
        let amount_fraction = fraction.mul(&estate_fraction);

        // Round to nearest integer (using proper rounding)
        let decimal = amount_fraction.to_f64();
        format!("{:.0}", decimal)
    }

    /// Calculate percentage from fraction
    fn calculate_percentage(fraction: &Fraction) -> String {
        let decimal = fraction.to_f64();
        format!("{:.2}%", decimal * 100.0)
    }

    /// Apply aul (proportional reduction) to this share
    pub fn apply_aul(&mut self, total_shares: &Fraction) {
        // New share = (original_share / total_shares) * 1
        let reduction_factor = self.fraction.div(total_shares);
        self.fraction = reduction_factor;
        self.share_type = ShareType::AulAdjusted;
        self.explanation = format!(
            "{} (Dikurangi karena aul/pembagian melebihi 1)",
            self.explanation
        );
        self.decimal = self.fraction.to_decimal_string(6);
        self.percentage = Self::calculate_percentage(&self.fraction);
    }
}

impl fmt::Display for Share {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} = {} ({})",
            self.fraction.to_fraction_string(),
            self.amount,
            self.explanation
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_share_creation() {
        let fraction = Fraction::new(1, 8);
        let share = Share::new(fraction, 100000000, ShareType::Fixed, "Istri mendapat 1/8");

        assert_eq!(share.fraction.to_fraction_string(), "1/8");
        assert_eq!(share.amount, "12500000");
    }

    #[test]
    fn test_fixed_share_with_verse() {
        let share = Share::fixed_share(
            Fraction::new(1, 2),
            100000000,
            "Suami mendapat 1/2 jika tidak ada anak",
            "QS. An-Nisa: 12",
        );

        assert_eq!(share.amount, "50000000");
        assert_eq!(share.verse_reference, Some("QS. An-Nisa: 12".to_string()));
    }

    #[test]
    fn test_apply_aul() {
        let mut share = Share::new(Fraction::new(1, 8), 100000000, ShareType::Fixed, "Istri");
        let total_shares = Fraction::new(9, 8); // aul scenario

        share.apply_aul(&total_shares);

        // After aul: (1/8) / (9/8) = 1/9
        assert_eq!(share.fraction.to_fraction_string(), "1/9");
        assert_eq!(share.share_type, ShareType::AulAdjusted);
    }
}

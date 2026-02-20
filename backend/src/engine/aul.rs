use crate::engine::rule::{FixedShareResult, get_total_fixed_shares};
use crate::math::Fraction;

/// Aul (overflow) - when fixed shares exceed 1
pub struct AulCalculator;

impl AulCalculator {
    /// Check if aul scenario exists (fixed shares > 1)
    pub fn has_aul(fixed_shares: &[FixedShareResult]) -> bool {
        let total = get_total_fixed_shares(fixed_shares);
        total > Fraction::one()
    }

    /// Calculate the total fixed shares
    pub fn calculate_total(fixed_shares: &[FixedShareResult]) -> Fraction {
        get_total_fixed_shares(fixed_shares)
    }

    /// Apply aul adjustment to all fixed shares
    /// Each share is proportionally reduced so total equals exactly 1
    pub fn apply_aul(fixed_shares: &[FixedShareResult]) -> Vec<AulAdjustedShare> {
        let total = get_total_fixed_shares(fixed_shares);

        if !Self::has_aul(fixed_shares) {
            // No aul, return original shares
            return fixed_shares
                .iter()
                .map(|share| AulAdjustedShare {
                    heir_type: share.heir_type,
                    original_share: share.share.clone(),
                    adjusted_share: share.share.clone(),
                    reduction_factor: Fraction::one(),
                })
                .collect();
        }

        // Apply proportional reduction
        fixed_shares
            .iter()
            .map(|share| {
                let reduction_factor = share.share.div(&total);
                AulAdjustedShare {
                    heir_type: share.heir_type,
                    original_share: share.share.clone(),
                    adjusted_share: reduction_factor.clone(),
                    reduction_factor: total.clone(),
                }
            })
            .collect()
    }

    /// Get explanation of aul scenario
    pub fn get_explanation(fixed_shares: &[FixedShareResult]) -> String {
        let total = get_total_fixed_shares(fixed_shares);
        format!(
            "Terjadi aul (pembagian melebihi 1). Total bagian tetap: {}. \
             Semua bagian dikurangi secara proporsional agar total = 1.",
            total.to_fraction_string()
        )
    }

    /// Verify that adjusted shares sum to exactly 1
    pub fn verify_adjustment(adjusted: &[AulAdjustedShare]) -> bool {
        let total = adjusted
            .iter()
            .fold(Fraction::zero(), |acc, share| acc.add(&share.adjusted_share));
        total == Fraction::one()
    }
}

/// Result of aul adjustment for a single heir
#[derive(Debug, Clone)]
pub struct AulAdjustedShare {
    pub heir_type: crate::domain::HeirType,
    pub original_share: Fraction,
    pub adjusted_share: Fraction,
    pub reduction_factor: Fraction,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Heir, HeirSet, HeirType};

    #[test]
    fn test_has_aul() {
        // Common aul scenario: husband + father + mother + 2 daughters
        // Husband: 1/4, Father: 1/6, Mother: 1/6, 2 Daughters: 2/3
        // Total: 1/4 + 1/6 + 1/6 + 2/3 = 3/12 + 2/12 + 2/12 + 8/12 = 15/12 = 5/4 > 1

        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));

        let fixed_shares = crate::engine::rule::FixedShareRules::calculate_fixed_shares(&heirs);

        assert!(AulCalculator::has_aul(&fixed_shares));
    }

    #[test]
    fn test_apply_aul() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));

        let fixed_shares = crate::engine::rule::FixedShareRules::calculate_fixed_shares(&heirs);
        let adjusted = AulCalculator::apply_aul(&fixed_shares);

        // Verify total is exactly 1
        assert!(AulCalculator::verify_adjustment(&adjusted));
    }

    #[test]
    fn test_no_aul_simple() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));

        let fixed_shares = crate::engine::rule::FixedShareRules::calculate_fixed_shares(&heirs);
        // Husband: 1/2, Mother: 1/3, Total: 5/6 < 1

        assert!(!AulCalculator::has_aul(&fixed_shares));
    }

    #[test]
    fn test_verify_adjustment() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));

        let fixed_shares = crate::engine::rule::FixedShareRules::calculate_fixed_shares(&heirs);
        let adjusted = AulCalculator::apply_aul(&fixed_shares);

        // Sum all adjusted shares
        let total = adjusted
            .iter()
            .fold(Fraction::zero(), |acc, share| acc.add(&share.adjusted_share));

        assert_eq!(total.to_fraction_string(), "1/1");
    }
}

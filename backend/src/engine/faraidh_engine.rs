use crate::domain::{Estate, HeirSet, Share, ShareType};
use crate::engine::asabah::AsabahRules;
use crate::engine::aul::AulCalculator;
use crate::engine::hijab::HijabRules;
use crate::engine::rule::{FixedShareResult, FixedShareRules};
use crate::math::Fraction;

/// Result of a faraidh calculation for a single heir
#[derive(Debug, Clone)]
pub struct HeirResult {
    pub heir_type: crate::domain::HeirType,
    pub count: u32,
    pub share: Share,
}

/// Complete result of faraidh calculation
#[derive(Debug, Clone)]
pub struct CalculationResult {
    pub estate: Estate,
    pub heirs: Vec<HeirResult>,
    pub total_shares: Fraction,
    pub has_aul: bool,
    pub warnings: Vec<String>,
}

impl CalculationResult {
    /// Get total amount distributed
    pub fn total_distributed(&self) -> i64 {
        self.heirs
            .iter()
            .map(|h| {
                let amount = h.share.amount.parse::<i64>().unwrap_or(0);
                amount * h.count as i64
            })
            .sum()
    }

    /// Check if all estate is distributed
    pub fn is_fully_distributed(&self) -> bool {
        let net = self.estate.net_amount.parse::<i64>().unwrap_or(0);
        self.total_distributed() == net
    }
}

/// Main faraidh calculation engine
pub struct FaraidhEngine;

impl FaraidhEngine {
    /// Calculate inheritance distribution
    ///
    /// # Arguments
    /// * `estate` - The estate to distribute
    /// * `heirs` - Collection of heirs
    ///
    /// # Returns
    /// Calculation result with shares for each heir
    pub fn calculate_inheritance(estate: Estate, heirs: HeirSet) -> Result<CalculationResult, String> {
        let mut warnings = Vec::new();

        // Validate estate
        if estate.is_insufficient() {
            return Err("Estate tidak mencukupi untuk dibagikan (nilai <= 0)".to_string());
        }

        // Check if any heirs exist
        if heirs.heirs.is_empty() {
            return Err("Tidak ada ahli waris yang diberikan".to_string());
        }

        // Apply hijab rules
        let eligible_heirs = HijabRules::apply_hijab(&heirs);

        if eligible_heirs.heirs.is_empty() {
            return Err("Semua ahli waris terhalang (hijab)".to_string());
        }

        // Calculate fixed shares
        let fixed_shares = FixedShareRules::calculate_fixed_shares(&eligible_heirs);
        let total_fixed = Self::sum_fixed_shares(&fixed_shares);

        // Check for aul
        let has_aul = AulCalculator::has_aul(&fixed_shares);

        let mut heir_results = Vec::new();

        if has_aul {
            // Apply aul adjustment
            let adjusted_shares = AulCalculator::apply_aul(&fixed_shares);

            for adjusted in adjusted_shares {
                if let Some(heir_info) = eligible_heirs
                    .heirs
                    .iter()
                    .find(|h| h.heir_type == adjusted.heir_type)
                {
                    let net_estate = estate.net_amount.parse::<i64>().unwrap_or(0);

                    // Find original explanation
                    let original = fixed_shares
                        .iter()
                        .find(|f| f.heir_type == adjusted.heir_type);

                    if let Some(orig) = original {
                        let mut share = Share::new(
                            adjusted.adjusted_share.clone(),
                            net_estate,
                            ShareType::AulAdjusted,
                            &format!("{} (Disesuaikan karena aul)", orig.explanation),
                        );
                        share.verse_reference = Some(orig.verse.clone());

                        heir_results.push(HeirResult {
                            heir_type: adjusted.heir_type,
                            count: heir_info.count,
                            share,
                        });
                    }
                }
            }

            warnings.push(AulCalculator::get_explanation(&fixed_shares));
        } else {
            // No aul - process fixed shares normally
            for fixed in fixed_shares {
                if let Some(heir_info) = eligible_heirs
                    .heirs
                    .iter()
                    .find(|h| h.heir_type == fixed.heir_type)
                {
                    let net_estate = estate.net_amount.parse::<i64>().unwrap_or(0);
                    let share = if fixed.share.is_zero() {
                        // Heir is asabah, will be handled later
                        continue;
                    } else {
                        Share::fixed_share(
                            fixed.share.clone(),
                            net_estate,
                            &fixed.explanation,
                            &fixed.verse,
                        )
                    };

                    heir_results.push(HeirResult {
                        heir_type: fixed.heir_type,
                        count: heir_info.count,
                        share,
                    });
                }
            }

            // Calculate residue
            let residue = Fraction::one().sub(&total_fixed);

            if residue.is_positive() {
                // Distribute to asabah
                if let Some(asabah_shares) = AsabahRules::calculate_asabah(&eligible_heirs, &residue) {
                    for asabah in asabah_shares {
                        if let Some(heir_info) = eligible_heirs
                            .heirs
                            .iter()
                            .find(|h| h.heir_type == asabah.heir_type)
                        {
                            let net_estate = estate.net_amount.parse::<i64>().unwrap_or(0);

                            // Special handling for sons with daughters
                            if asabah.heir_type == crate::domain::HeirType::Son
                                && eligible_heirs.has_heir_type(crate::domain::HeirType::Daughter)
                            {
                                if let Some(son_share) = AsabahRules::calculate_son_asabah(&eligible_heirs, &residue) {
                                    let share = Share::residual_share(
                                        son_share.fraction_per_heir,
                                        net_estate,
                                        &son_share.explanation,
                                    );

                                    heir_results.push(HeirResult {
                                        heir_type: asabah.heir_type,
                                        count: heir_info.count,
                                        share,
                                    });
                                }

                                if let Some(daughter_share) = AsabahRules::calculate_daughter_asabah(&eligible_heirs, &residue) {
                                    let share = Share::residual_share(
                                        daughter_share.fraction_per_heir,
                                        net_estate,
                                        &daughter_share.explanation,
                                    );

                                    heir_results.push(HeirResult {
                                        heir_type: crate::domain::HeirType::Daughter,
                                        count: eligible_heirs.get_count(crate::domain::HeirType::Daughter),
                                        share,
                                    });
                                }
                            } else {
                                let share = Share::residual_share(
                                    asabah.fraction_per_heir,
                                    net_estate,
                                    &asabah.explanation,
                                );

                                heir_results.push(HeirResult {
                                    heir_type: asabah.heir_type,
                                    count: heir_info.count,
                                    share,
                                });
                            }
                        }
                    }
                } else {
                    // No asabah - consider radd (return to fixed share heirs)
                    // For MVP, we'll leave the residue undistributed
                    warnings.push(format!(
                        "Sisa bagian ({}) tidak didistribusikan karena tidak ada ahli waris asabah",
                        residue.to_fraction_string()
                    ));
                }
            }
        }

        // Calculate total shares
        let total_shares = heir_results
            .iter()
            .fold(Fraction::zero(), |acc, heir| acc.add(&heir.share.fraction));

        Ok(CalculationResult {
            estate,
            heirs: heir_results,
            total_shares,
            has_aul,
            warnings,
        })
    }

    /// Sum all fixed shares
    fn sum_fixed_shares(fixed_shares: &[FixedShareResult]) -> Fraction {
        fixed_shares
            .iter()
            .fold(Fraction::zero(), |acc, share| acc.add(&share.share))
    }

    /// Get explanation of calculation process
    pub fn explain_calculation(result: &CalculationResult) -> String {
        let mut explanation = String::new();

        explanation.push_str("## Proses Perhitungan Faraidh\n\n");

        // Estate breakdown
        explanation.push_str(&format!(
            "### Harta\n\
             - Bruto: {}\n\
             - Hutang: {}\n\
             - Wasiat: {}\n\
             - Neto: {}\n\n",
            result.estate.gross_amount, result.estate.debt, result.estate.bequest, result.estate.net_amount
        ));

        // Fixed shares
        explanation.push_str("### Bagian Tetap (Ashabul Furudh)\n");
        for heir in &result.heirs {
            if matches!(heir.share.share_type, ShareType::Fixed | ShareType::AulAdjusted) {
                explanation.push_str(&format!(
                    "- {}: {} = {}\n",
                    heir.heir_type,
                    heir.share.fraction.to_fraction_string(),
                    heir.share.amount
                ));
            }
        }

        // Asabah
        let has_asabah = result.heirs.iter().any(|h| matches!(h.share.share_type, ShareType::Residual));
        if has_asabah {
            explanation.push_str("\n### Bagian Asabah\n");
            for heir in &result.heirs {
                if matches!(heir.share.share_type, ShareType::Residual) {
                    explanation.push_str(&format!(
                        "- {}: {} = {}\n",
                        heir.heir_type,
                        heir.share.fraction.to_fraction_string(),
                        heir.share.amount
                    ));
                }
            }
        }

        // Warnings
        if !result.warnings.is_empty() {
            explanation.push_str("\n### Peringatan\n");
            for warning in &result.warnings {
                explanation.push_str(&format!("- {}\n", warning));
            }
        }

        explanation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Heir;

    #[test]
    fn test_simple_calculation_husband_mother() {
        let estate = Estate::new("100000000".to_string(), "0".to_string(), "0".to_string()).unwrap();

        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(crate::domain::HeirType::Husband, 1));
        heirs.add_heir(Heir::new(crate::domain::HeirType::Mother, 1));

        let result = FaraidhEngine::calculate_inheritance(estate, heirs);

        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result.heirs.len(), 2);
        assert!(!result.has_aul);
    }

    #[test]
    fn test_calculation_with_sons() {
        let estate = Estate::new("100000000".to_string(), "0".to_string(), "0".to_string()).unwrap();

        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(crate::domain::HeirType::Wife, 1));
        heirs.add_heir(Heir::new(crate::domain::HeirType::Son, 2));

        let result = FaraidhEngine::calculate_inheritance(estate, heirs);

        assert!(result.is_ok());
        let result = result.unwrap();
        // Wife gets 1/8, sons split the rest
        assert_eq!(result.heirs.len(), 2);
    }

    #[test]
    fn test_aul_scenario() {
        let estate = Estate::new("100000000".to_string(), "0".to_string(), "0".to_string()).unwrap();

        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(crate::domain::HeirType::Husband, 1));
        heirs.add_heir(Heir::new(crate::domain::HeirType::Father, 1));
        heirs.add_heir(Heir::new(crate::domain::HeirType::Mother, 1));
        heirs.add_heir(Heir::new(crate::domain::HeirType::Daughter, 2));

        let result = FaraidhEngine::calculate_inheritance(estate, heirs);

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(result.has_aul);
    }

    #[test]
    fn test_no_heirs_error() {
        let estate = Estate::new("100000000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let heirs = HeirSet::new();

        let result = FaraidhEngine::calculate_inheritance(estate, heirs);

        assert!(result.is_err());
    }

    #[test]
    fn test_insufficient_estate() {
        // Estate creation should fail when debt exceeds gross
        let estate_result = Estate::new("100000".to_string(), "200000".to_string(), "0".to_string());
        assert!(estate_result.is_err());
    }

    #[test]
    fn test_father_blocks_grandfather() {
        let estate = Estate::new("100000000".to_string(), "0".to_string(), "0".to_string()).unwrap();

        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(crate::domain::HeirType::Father, 1));
        heirs.add_heir(Heir::new(crate::domain::HeirType::PaternalGrandfather, 1));
        heirs.add_heir(Heir::new(crate::domain::HeirType::Daughter, 1));

        let result = FaraidhEngine::calculate_inheritance(estate, heirs);

        assert!(result.is_ok());
        let result = result.unwrap();
        // Grandfather should be blocked
        assert!(!result.heirs.iter().any(|h| h.heir_type == crate::domain::HeirType::PaternalGrandfather));
    }
}

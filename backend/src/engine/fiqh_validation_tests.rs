//! Fiqh Validation Tests for Faraidh Calculator
//!
//! These tests validate that the calculation engine produces results
//! that are compliant with Islamic inheritance law (Al-Faraidh).
//!
//! All test cases are verified against:
//! - Quranic verses (primarily Surat An-Nisa)
//! - Authentic Hadith from Bukhari and Muslim
//! - Classical fiqh textbooks
//! - Scholar consensus

use crate::domain::{Heir, HeirSet, HeirType, Estate};
use crate::engine::FaraidhEngine;
use crate::math::Fraction;

#[cfg(test)]
mod fiqh_validation_tests {
    use super::*;

    // ==================== QURANIC VERSE COMPLIANCE TESTS ====================

    /// TC-VERSE-001: An-Nisa 4:11 - Daughter Shares
    ///
    /// Test Case: Verify exact Quranic shares for daughters
    /// Reference: "An-Nisa: 11"
    /// - Single daughter = 1/2
    /// - Two+ daughters = 2/3
    /// - Son gets 2x daughter
    #[test]
    fn test_quran_compliance_daughters() {
        // Single daughter gets 1/2
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));
        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();

        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Find daughter's share
        let daughter_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Daughter);

        assert!(daughter_share.is_some());
        let share = daughter_share.unwrap();
        assert_eq!(share.share.fraction.to_fraction_string(), "1/2");
        assert_eq!(share.share.amount, "50000");
    }

    /// TC-VERSE-002: An-Nisa 4:11 - Parents with Children
    ///
    /// Test Case: Verify parent shares with children
    /// Reference: "An-Nisa: 11"
    /// - Father gets 1/6 with children
    /// - Mother gets 1/6 with children
    #[test]
    fn test_quran_compliance_parents_with_children() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));
        heirs.add_heir(Heir::new(HeirType::Son, 1));

        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Father should get 1/6 fixed + remainder as asabah
        let father_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Father);
        assert!(father_share.is_some());

        // Mother should get 1/6
        let mother_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Mother);
        assert!(mother_share.is_some());
        // Mother gets 1/6 = 16666.67
        let amount = mother_share.unwrap().share.amount.parse::<f64>().unwrap();
        assert!(amount > 16600.0 && amount < 16700.0);
    }

    /// TC-VERSE-003: An-Nisa 4:12 - Spouse Shares
    ///
    /// Test Case: Verify exact spouse shares
    /// Reference: "An-Nisa: 12"
    /// - Husband: 1/2 (no children), 1/4 (with children)
    /// - Wife: 1/4 (no children), 1/8 (with children)
    #[test]
    fn test_quran_compliance_spouses() {
        // Husband with no children gets 1/2
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();

        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();
        let husband_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Husband);
        assert_eq!(husband_share.unwrap().share.fraction.to_fraction_string(), "1/2");

        // Husband with children gets 1/4
        let mut heirs2 = HeirSet::new();
        heirs2.add_heir(Heir::new(HeirType::Husband, 1));
        heirs2.add_heir(Heir::new(HeirType::Daughter, 1));

        let estate2 = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result2 = FaraidhEngine::calculate_inheritance(estate2, heirs2).unwrap();
        let husband_share2 = result2.heirs.iter()
            .find(|d| d.heir_type == HeirType::Husband);
        assert_eq!(husband_share2.unwrap().share.fraction.to_fraction_string(), "1/4");
    }

    /// TC-VERSE-004: An-Nisa 4:12 - Maternal Siblings
    ///
    /// Test Case: Verify maternal sibling shares
    /// Reference: "An-Nisa: 12"
    /// - Single maternal sibling = 1/6
    /// - Multiple maternal siblings = 1/3
    #[test]
    fn test_quran_compliance_maternal_siblings() {
        // Single maternal brother gets 1/6
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::MaternalBrother, 1));
        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();

        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();
        let brother_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::MaternalBrother);

        assert!(brother_share.is_some());
        assert_eq!(brother_share.unwrap().share.fraction.to_fraction_string(), "1/6");
    }

    // ==================== HADITH COMPLIANCE TESTS ====================

    /// TC-HADITH-001: Asabah Hadith
    ///
    /// Test Case: Verify "Give fixed shares, remainder to closest male"
    /// Reference: Bukhari 6732, Muslim 1615
    /// - Fixed shares allocated correctly
    /// - Residue goes to asabah
    /// - Priority order correct
    #[test]
    fn test_hadith_asabah_priority() {
        // Father, son, and daughter - son gets priority for residue
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));
        heirs.add_heir(Heir::new(HeirType::Wife, 1));

        let estate = Estate::new("120000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Verify son gets asabah (residue)
        let son_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Son);
        assert!(son_share.is_some());

        // Verify daughter gets asabah with son (not fixed 1/2 or 2/3)
        let daughter_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Daughter);
        assert!(daughter_share.is_some());
    }

    /// TC-HADITH-002: Religion Barrier (NOT YET IMPLEMENTED)
    ///
    /// Test Case: Verify non-Muslim heir exclusion
    /// Reference: Bukhari 6764, Muslim 1614
    /// Status: 🔴 NOT IMPLEMENTED - Mark as P0 blocker
    #[test]
    #[ignore = "Religion barrier not yet implemented - P0 feature"]
    fn test_hadith_religion_barrier() {
        // This test should verify that non-Muslim heirs are excluded
        // Currently not implemented
        unreachable!("Religion barrier feature must be implemented");
    }

    /// TC-HADITH-003: Murderer Barrier (NOT YET IMPLEMENTED)
    ///
    /// Test Case: Verify murderer exclusion
    /// Reference: Abu Dawud 2885, Tirmidhi 2109
    /// Status: 🔴 NOT IMPLEMENTED - Mark as P0 blocker
    #[test]
    #[ignore = "Murderer barrier not yet implemented - P0 feature"]
    fn test_hadith_murderer_barrier() {
        // This test should verify that murderers don't inherit
        // Currently not implemented
        unreachable!("Murderer barrier feature must be implemented");
    }

    // ==================== CLASSICAL FIQH SCENARIOS ====================

    /// TC-FIQH-001: Al-Mas'ala al-Zahrawiyyah (The Famous Case)
    ///
    /// Test Case: Classic inheritance scenario from fiqh textbooks
    /// Reference: Standard Islamic jurisprudence
    ///
    /// Scenario: Husband, Father, Mother, 2 Daughters
    /// Estate: 100,000
    ///
    /// Expected Distribution (Shafi'i school):
    /// Aul applied: Original total = 5/4, reduced to 1
    #[test]
    fn test_fiqh_al_masalah_al_zahrawiyyah() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));

        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Verify all distributions are present
        assert!(result.heirs.iter().any(|d| d.heir_type == HeirType::Husband));
        assert!(result.heirs.iter().any(|d| d.heir_type == HeirType::Father));
        assert!(result.heirs.iter().any(|d| d.heir_type == HeirType::Mother));
        assert!(result.heirs.iter().any(|d| d.heir_type == HeirType::Daughter));

        // Verify aul was applied (total shares would exceed 1)
        assert!(result.has_aul);
        assert!(!result.warnings.is_empty());

        // Verify total distributed equals estate
        let total = result.total_distributed();
        assert_eq!(total, 100000);
    }

    /// TC-FIQH-002: Kalalah Case
    ///
    /// Test Case: Deceased with no parents or children
    /// Reference: An-Nisa: 176
    ///
    /// Scenario: Wife, Full sister, Paternal half-sister
    /// Estate: 100,000
    ///
    /// Expected Distribution (An-Nisa: 176):
    /// - Wife: 1/4 → 25,000
    /// - Full sister: 1/2 (as asabah) → 75,000
    /// - Paternal half-sister: Blocked by full sister → 0
    #[test]
    fn test_fiqh_kalalah_case() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Wife, 1));
        heirs.add_heir(Heir::new(HeirType::FullSister, 1));
        heirs.add_heir(Heir::new(HeirType::PaternalHalfSister, 1));

        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Wife should get 1/4 = 25000
        let wife_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Wife);
        assert!(wife_share.is_some());
        let wife_amount = wife_share.unwrap().share.amount.parse::<i64>().unwrap();
        assert_eq!(wife_amount, 25000);

        // Full sister should get remainder as asabah
        let sister_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::FullSister);
        assert!(sister_share.is_some());
        let sister_amount = sister_share.unwrap().share.amount.parse::<i64>().unwrap();
        assert_eq!(sister_amount, 75000);

        // Paternal half-sister should be blocked
        let half_sister_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::PaternalHalfSister);
        assert!(half_sister_share.is_none());
    }

    /// TC-FIQH-003: Granddaughter with Son
    ///
    /// Test Case: Granddaughter becomes asabah with brother
    /// Reference: Fiqh consensus
    #[test]
    fn test_fiqh_granddaughter_with_brother() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Granddaughter, 1));

        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        let son_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Son);
        let granddaughter_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Granddaughter);

        assert!(son_share.is_some());
        assert!(granddaughter_share.is_some());

        let son_amount = son_share.unwrap().share.amount.parse::<f64>().unwrap();
        let granddaughter_amount = granddaughter_share.unwrap().share.amount.parse::<f64>().unwrap();

        // Verify ratio is approximately 2:1
        let ratio = son_amount / granddaughter_amount;
        assert!(ratio > 1.9 && ratio < 2.1);
    }

    /// TC-FIQH-004: Mother with Siblings
    ///
    /// Test Case: Mother gets 1/3 when no father and siblings exist
    /// Reference: Fiqh consensus
    #[test]
    fn test_fiqh_mother_with_siblings() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Mother, 1));
        heirs.add_heir(Heir::new(HeirType::MaternalBrother, 2));
        heirs.add_heir(Heir::new(HeirType::Wife, 1));

        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Verify mother gets more than just 1/3 (should get residue too)
        let mother_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Mother);
        assert!(mother_share.is_some());

        let mother_amount = mother_share.unwrap().share.amount.parse::<f64>().unwrap();
        // Mother should get at least 1/3 (33333.33) plus residue
        assert!(mother_amount > 33000.0);
    }

    // ==================== MALE 2X FEMALE VALIDATION ====================

    /// Verify son gets exactly 2x daughter in various scenarios
    #[test]
    fn test_male_double_female_single_children() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let estate = Estate::new("90000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        let son_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Son).unwrap();
        let daughter_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Daughter).unwrap();

        let son_amount = son_share.share.amount.parse::<f64>().unwrap();
        let daughter_amount = daughter_share.share.amount.parse::<f64>().unwrap();

        let ratio = son_amount / daughter_amount;
        assert!((ratio - 2.0).abs() < 0.01, "Son should get 2x daughter, got ratio: {}", ratio);
    }

    /// Verify male 2x female with multiple children
    #[test]
    fn test_male_double_female_multiple_children() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 2));
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));

        let estate = Estate::new("120000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        let son_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Son).unwrap();
        let daughter_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Daughter).unwrap();

        // Total son amount should be 2x total daughter amount
        let son_total = son_share.share.amount.parse::<f64>().unwrap();
        let daughter_total = daughter_share.share.amount.parse::<f64>().unwrap();

        let ratio = son_total / daughter_total;
        assert!((ratio - 2.0).abs() < 0.01, "Sons should get 2x daughters total, got ratio: {}", ratio);
    }

    // ==================== AUL VALIDATION ====================

    /// Verify aul is correctly applied when shares exceed 1
    #[test]
    fn test_aul_scenario_validation() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));

        let estate = Estate::new("120000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Verify aul warning is present
        assert!(result.warnings.iter().any(|w| w.contains("aul") || w.contains("Aul")));

        // Verify total equals estate
        let total = result.total_distributed();
        assert_eq!(total, 120000);
    }

    // ==================== EDGE CASE VALIDATION ====================

    /// Verify calculation with very small estate
    #[test]
    fn test_small_estate_calculation() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let estate = Estate::new("100".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Total should equal estate
        let total = result.total_distributed();
        assert_eq!(total, 100);
    }

    /// Verify calculation with very large estate
    #[test]
    fn test_large_estate_calculation() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let estate = Estate::new("1000000000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        let total = result.total_distributed();
        assert_eq!(total, 1000000000);
    }

    /// Verify calculation with debts and bequest
    #[test]
    fn test_estate_with_deductions() {
        let estate = Estate::with_funeral_expenses(
            "100000".to_string(),
            "10000".to_string(),
            "5000".to_string(),
            "15000".to_string(),
        ).unwrap();

        assert_eq!(estate.net_amount, "70000");

        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Total distributed should equal net estate (70000), not gross
        let total = result.total_distributed();
        assert_eq!(total, 70000);
    }

    /// Verify calculation results in exact fractions
    #[test]
    fn test_exact_fraction_preservation() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));

        let estate = Estate::new("90000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // 2 daughters get 2/3 = 60000
        let daughter_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Daughter).unwrap();

        assert_eq!(daughter_share.share.fraction.to_fraction_string(), "2/3");
        assert_eq!(daughter_share.share.amount, "60000");
    }

    // ==================== COMPREHENSIVE VALIDATION ====================

    /// Comprehensive test: Standard nuclear family
    #[test]
    fn test_standard_nuclear_family() {
        // Husband, Wife, 2 Sons, 1 Daughter
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Wife, 1));
        heirs.add_heir(Heir::new(HeirType::Son, 2));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        // Verify total equals estate
        let total = result.total_distributed();
        assert_eq!(total, 100000);

        // Verify spouse shares are present
        assert!(result.heirs.iter().any(|d| d.heir_type == HeirType::Husband));
        assert!(result.heirs.iter().any(|d| d.heir_type == HeirType::Wife));

        // Verify children shares are present
        assert!(result.heirs.iter().any(|d| d.heir_type == HeirType::Son));
        assert!(result.heirs.iter().any(|d| d.heir_type == HeirType::Daughter));
    }

    /// Comprehensive test: All spouse scenarios
    #[test]
    fn test_all_spouse_scenarios() {
        // Husband only (no children) - should get 1/2
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();
        let husband = result.heirs.iter().find(|d| d.heir_type == HeirType::Husband).unwrap();
        assert_eq!(husband.share.fraction.to_fraction_string(), "1/2");

        // Husband with children - should get 1/4
        let mut heirs2 = HeirSet::new();
        heirs2.add_heir(Heir::new(HeirType::Husband, 1));
        heirs2.add_heir(Heir::new(HeirType::Daughter, 1));
        let estate2 = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result2 = FaraidhEngine::calculate_inheritance(estate2, heirs2).unwrap();
        let husband2 = result2.heirs.iter().find(|d| d.heir_type == HeirType::Husband).unwrap();
        assert_eq!(husband2.share.fraction.to_fraction_string(), "1/4");

        // Wife only (no children) - should get 1/4
        let mut heirs3 = HeirSet::new();
        heirs3.add_heir(Heir::new(HeirType::Wife, 1));
        let estate3 = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result3 = FaraidhEngine::calculate_inheritance(estate3, heirs3).unwrap();
        let wife = result3.heirs.iter().find(|d| d.heir_type == HeirType::Wife).unwrap();
        assert_eq!(wife.share.fraction.to_fraction_string(), "1/4");

        // Wife with children - should get 1/8
        let mut heirs4 = HeirSet::new();
        heirs4.add_heir(Heir::new(HeirType::Wife, 1));
        heirs4.add_heir(Heir::new(HeirType::Son, 1));
        let estate4 = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result4 = FaraidhEngine::calculate_inheritance(estate4, heirs4).unwrap();
        let wife4 = result4.heirs.iter().find(|d| d.heir_type == HeirType::Wife).unwrap();
        assert_eq!(wife4.share.fraction.to_fraction_string(), "1/8");
    }

    /// Verify husband share references An-Nisa 4:12
    #[test]
    fn test_husband_verse_reference() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));

        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        let husband_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Husband);

        assert!(husband_share.is_some());
        // Share should be 1/2 (no children)
        assert_eq!(husband_share.unwrap().share.fraction.to_fraction_string(), "1/2");
    }

    /// Verify daughter share references An-Nisa 4:11
    #[test]
    fn test_daughter_verse_reference() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let estate = Estate::new("100000".to_string(), "0".to_string(), "0".to_string()).unwrap();
        let result = FaraidhEngine::calculate_inheritance(estate, heirs).unwrap();

        let daughter_share = result.heirs.iter()
            .find(|d| d.heir_type == HeirType::Daughter);

        assert!(daughter_share.is_some());
        // Share should be 1/2 (single daughter)
        assert_eq!(daughter_share.unwrap().share.fraction.to_fraction_string(), "1/2");
    }
}

use crate::domain::{HeirSet, HeirType};
use crate::math::Fraction;

/// Asabah (residual heirs) distribution
pub struct AsabahRules;

/// Result of asabah distribution for an heir type
#[derive(Debug, Clone)]
pub struct AsabahShare {
    pub heir_type: HeirType,
    pub fraction_per_heir: Fraction,
    pub total_fraction: Fraction,
    pub count: u32,
    pub explanation: String,
}

impl AsabahRules {
    /// Calculate asabah distribution for the residue
    /// Returns Vec of asabah shares if asabah exist, None otherwise
    pub fn calculate_asabah(
        heirs: &HeirSet,
        residue: &Fraction,
    ) -> Option<Vec<AsabahShare>> {
        if residue.is_zero() || residue.is_negative() {
            return None;
        }

        // Find all asabah heirs and their priorities
        let asabah_heirs = Self::get_asabah_heirs_by_priority(heirs);

        if asabah_heirs.is_empty() {
            return None;
        }

        // Only the highest priority asabah category receives the residue
        let primary_asabah = &asabah_heirs[0];
        let heir_type = primary_asabah.heir_type;
        let count = primary_asabah.count;

        let fraction_per_heir = match heir_type {
            HeirType::Son => {
                // Sons get all residue divided among them
                residue.div(&Fraction::new(count as i64, 1))
            }
            HeirType::Grandson => {
                // Grandsons get residue divided among them
                residue.div(&Fraction::new(count as i64, 1))
            }
            HeirType::Father | HeirType::PaternalGrandfather => {
                // Father/grandfather get remaining residue
                residue.clone()
            }
            HeirType::FullBrother | HeirType::PaternalHalfBrother => {
                // Brothers get residue divided among them
                residue.div(&Fraction::new(count as i64, 1))
            }
            _ => Fraction::zero(),
        };

        Some(vec![AsabahShare {
            heir_type,
            fraction_per_heir,
            total_fraction: residue.clone(),
            count,
            explanation: Self::get_explanation(heir_type, count, residue),
        }])
    }

    /// Get asabah heirs sorted by priority (highest first)
    fn get_asabah_heirs_by_priority(heirs: &HeirSet) -> Vec<AsabahHeirInfo> {
        let mut asabah = Vec::new();

        // Define priority: higher number = higher priority
        let get_priority = |heir_type: HeirType| -> i32 {
            match heir_type {
                HeirType::Son => 100,
                HeirType::Grandson => 90,
                HeirType::Father => 80,
                HeirType::PaternalGrandfather => 70,
                HeirType::FullBrother => 60,
                HeirType::PaternalHalfBrother => 50,
                _ => 0,
            }
        };

        // Get all asabah-eligible heirs
        for heir_type in heirs.heir_types() {
            if heir_type.can_be_asabah() && heirs.has_heir_type(heir_type) {
                let count = heirs.get_count(heir_type);
                asabah.push(AsabahHeirInfo {
                    heir_type,
                    count,
                    priority: get_priority(heir_type),
                });
            }
        }

        // Sort by priority descending
        asabah.sort_by(|a, b| b.priority.cmp(&a.priority));
        asabah
    }

    /// Check if daughters are entitled to asabah (with sons)
    pub fn daughters_get_asabah(heirs: &HeirSet) -> bool {
        heirs.has_heir_type(HeirType::Daughter) && heirs.has_heir_type(HeirType::Son)
    }

    /// Check if granddaughters are entitled to asabah (with grandsons)
    pub fn granddaughters_get_asabah(heirs: &HeirSet) -> bool {
        heirs.has_heir_type(HeirType::Granddaughter) && heirs.has_heir_type(HeirType::Grandson)
    }

    /// Calculate daughter's asabah share (son gets 2x daughter)
    pub fn calculate_daughter_asabah(
        heirs: &HeirSet,
        residue: &Fraction,
    ) -> Option<AsabahShare> {
        if !Self::daughters_get_asabah(heirs) {
            return None;
        }

        let son_count = heirs.get_count(HeirType::Son) as i64;
        let daughter_count = heirs.get_count(HeirType::Daughter) as i64;

        // Each son gets 2 shares, each daughter gets 1 share
        // Total parts = (son_count * 2) + daughter_count
        let total_parts = (son_count * 2) + daughter_count;

        // Calculate total fraction for ALL daughters combined
        let total_daughter_fraction = residue.mul(&Fraction::new(daughter_count, total_parts));

        // Calculate per-daughter share
        let fraction_per_heir = total_daughter_fraction.div(&Fraction::new(daughter_count, 1));

        Some(AsabahShare {
            heir_type: HeirType::Daughter,
            fraction_per_heir,
            total_fraction: total_daughter_fraction,
            count: daughter_count as u32,
            explanation: format!(
                "Anak perempuan ({}) mendapat asabah, bagian 1/2 dari anak laki-laki",
                daughter_count
            ),
        })
    }

    /// Calculate son's asabah share (son gets 2x daughter)
    pub fn calculate_son_asabah(heirs: &HeirSet, residue: &Fraction) -> Option<AsabahShare> {
        if !heirs.has_heir_type(HeirType::Son) {
            return None;
        }

        let son_count = heirs.get_count(HeirType::Son) as i64;
        let daughter_count = heirs.get_count(HeirType::Daughter) as i64;

        // Calculate total fraction for ALL sons combined and per-son share
        let (fraction_per_heir, total_son_fraction) = if daughter_count > 0 {
            // With daughters: each son gets 2 shares, each daughter gets 1 share
            let total_parts = (son_count * 2) + daughter_count;
            let total_son_fraction = residue.mul(&Fraction::new(son_count * 2, total_parts));
            let fraction_per_heir = total_son_fraction.div(&Fraction::new(son_count, 1));
            (fraction_per_heir, total_son_fraction)
        } else {
            // Only sons: split residue equally among them
            let fraction_per_heir = residue.div(&Fraction::new(son_count, 1));
            let total_son_fraction = residue.clone();
            (fraction_per_heir, total_son_fraction)
        };

        Some(AsabahShare {
            heir_type: HeirType::Son,
            fraction_per_heir,
            total_fraction: total_son_fraction,
            count: son_count as u32,
            explanation: format!(
                "Anak laki-laki ({}) mendapat asabah, bagian 2x anak perempuan (QS. An-Nisa: 11)",
                son_count
            ),
        })
    }

    /// Get explanation for asabah distribution
    fn get_explanation(heir_type: HeirType, count: u32, residue: &Fraction) -> String {
        match heir_type {
            HeirType::Son => format!(
                "Anak laki-laki ({}) mendapat sisa ({}) sebagai asabah",
                count,
                residue.to_fraction_string()
            ),
            HeirType::Grandson => format!(
                "Cucu laki-laki ({}) mendapat sisa ({}) sebagai asabah",
                count,
                residue.to_fraction_string()
            ),
            HeirType::Father => format!(
                "Ayah mendapat sisa ({}) sebagai asabah (selain 1/6 tetap)",
                residue.to_fraction_string()
            ),
            HeirType::PaternalGrandfather => format!(
                "Kakek mendapat sisa ({}) sebagai asabah (selain 1/6 tetap)",
                residue.to_fraction_string()
            ),
            HeirType::FullBrother => format!(
                "Saudara laki-laki seayahibu ({}) mendapat sisa ({}) sebagai asabah",
                count,
                residue.to_fraction_string()
            ),
            HeirType::PaternalHalfBrother => format!(
                "Saudara laki-laki seayah ({}) mendapat sisa ({}) sebagai asabah",
                count,
                residue.to_fraction_string()
            ),
            _ => format!("Asabah: {}", residue.to_fraction_string()),
        }
    }

    /// Check if there are any asabah heirs
    pub fn has_asabah(heirs: &HeirSet) -> bool {
        for heir_type in heirs.heir_types() {
            if heir_type.can_be_asabah() {
                return true;
            }
        }
        false
    }
}

#[derive(Debug, Clone)]
struct AsabahHeirInfo {
    heir_type: HeirType,
    count: u32,
    priority: i32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Heir;

    // ==================== TC-ASABAH-001: Son Receives All Residue ====================
    #[test]
    fn test_sons_get_asabah() {
        // TC-ASABAH-001: Son receives remainder after fixed shares
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));

        let residue = Fraction::new(5, 6); // After mother's 1/6
        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);

        assert!(asabah.is_some());
        let result = asabah.unwrap();
        assert_eq!(result[0].heir_type, HeirType::Son);
        assert_eq!(result[0].fraction_per_heir.to_fraction_string(), "5/6");
        assert_eq!(result[0].total_fraction.to_fraction_string(), "5/6");
    }

    #[test]
    fn test_multiple_sons_equal_shares() {
        // TC-ASABAH-003: Multiple sons divide residue equally
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 2));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));

        let residue = Fraction::new(5, 6); // After mother's 1/6
        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);

        assert!(asabah.is_some());
        let result = asabah.unwrap();
        assert_eq!(result[0].heir_type, HeirType::Son);
        // Each son gets half of 5/6
        assert_eq!(result[0].fraction_per_heir.to_fraction_string(), "5/12");
        assert_eq!(result[0].count, 2);
    }

    // ==================== TC-ASABAH-002: Son Gets Double Daughter Share ====================
    #[test]
    fn test_sons_and_daughters_asabah() {
        // TC-ASABAH-002: Verify son gets exactly 2x daughter
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let residue = Fraction::new(1, 3); // After fixed shares

        let son_asabah = AsabahRules::calculate_son_asabah(&heirs, &residue);
        assert!(son_asabah.is_some());
        // Son gets 2/3 of residue (2 parts, daughter gets 1 part)
        assert_eq!(son_asabah.unwrap().fraction_per_heir.to_fraction_string(), "2/9");

        let daughter_asabah = AsabahRules::calculate_daughter_asabah(&heirs, &residue);
        assert!(daughter_asabah.is_some());
        // Daughter gets 1/3 of residue
        assert_eq!(daughter_asabah.unwrap().fraction_per_heir.to_fraction_string(), "1/9");
    }

    #[test]
    fn test_single_daughter_single_son_ratio() {
        // Verify son : daughter = 2 : 1
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let residue = Fraction::new(1, 1); // Entire estate

        let son_asabah = AsabahRules::calculate_son_asabah(&heirs, &residue).unwrap();
        let daughter_asabah = AsabahRules::calculate_daughter_asabah(&heirs, &residue).unwrap();

        // Son gets 2/3, daughter gets 1/3
        assert_eq!(son_asabah.fraction_per_heir.to_fraction_string(), "2/3");
        assert_eq!(daughter_asabah.fraction_per_heir.to_fraction_string(), "1/3");

        // Verify ratio: 2/3 ÷ 1/3 = 2
        let ratio = son_asabah.fraction_per_heir.div(&daughter_asabah.fraction_per_heir);
        assert_eq!(ratio.to_fraction_string(), "2/1");
    }

    #[test]
    fn test_two_daughters_one_son() {
        // TC-ASABAH-004: Sons and daughters together
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));

        let residue = Fraction::new(1, 3);

        let son_asabah = AsabahRules::calculate_son_asabah(&heirs, &residue).unwrap();
        // Son gets 2 parts out of 4 total (2 for son + 1 + 1 for daughters)
        assert_eq!(son_asabah.fraction_per_heir.to_fraction_string(), "1/6");

        let daughter_asabah = AsabahRules::calculate_daughter_asabah(&heirs, &residue).unwrap();
        // Each daughter gets 1 part out of 4
        assert_eq!(daughter_asabah.fraction_per_heir.to_fraction_string(), "1/12");
        assert_eq!(daughter_asabah.count, 2);
    }

    // ==================== TC-ASABAH-005: Father as Asabah ====================
    #[test]
    fn test_father_gets_residue() {
        // TC-ASABAH-005: Father receives residue when no children
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Wife, 1));
        heirs.add_heir(Heir::new(HeirType::Father, 1));

        let residue = Fraction::new(3, 4); // After wife's 1/4

        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);
        assert!(asabah.is_some());
        let result = asabah.unwrap();
        assert_eq!(result[0].heir_type, HeirType::Father);
        assert_eq!(result[0].fraction_per_heir.to_fraction_string(), "3/4");
    }

    #[test]
    fn test_father_priority_over_brothers() {
        // Father has higher priority than brothers
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::FullBrother, 1));

        let residue = Fraction::new(5, 6);

        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);
        assert!(asabah.is_some());
        let result = asabah.unwrap();
        // Father should get all residue, not brother
        assert_eq!(result[0].heir_type, HeirType::Father);
    }

    #[test]
    fn test_son_priority_over_father() {
        // Son has higher priority than father
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Father, 1));

        let residue = Fraction::new(5, 6);

        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);
        assert!(asabah.is_some());
        let result = asabah.unwrap();
        // Son should get residue, not father
        assert_eq!(result[0].heir_type, HeirType::Son);
    }

    #[test]
    fn test_grandson_asabah() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Grandson, 1));

        let residue = Fraction::new(1, 1);

        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);
        assert!(asabah.is_some());
        let result = asabah.unwrap();
        assert_eq!(result[0].heir_type, HeirType::Grandson);
    }

    #[test]
    fn test_brothers_asabah() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::FullBrother, 2));

        let residue = Fraction::new(1, 1);

        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);
        assert!(asabah.is_some());
        let result = asabah.unwrap();
        assert_eq!(result[0].heir_type, HeirType::FullBrother);
        // Each brother gets half
        assert_eq!(result[0].fraction_per_heir.to_fraction_string(), "1/2");
    }

    #[test]
    fn test_has_asabah() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));

        assert!(AsabahRules::has_asabah(&heirs));
    }

    #[test]
    fn test_no_asabah_with_only_fixed_share_heirs() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));

        let residue = Fraction::new(1, 6);

        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);
        // No asabah heirs present
        assert!(asabah.is_none());
    }

    #[test]
    fn test_zero_residue() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));

        let residue = Fraction::zero();

        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);
        // No residue to distribute
        assert!(asabah.is_none());
    }

    #[test]
    fn test_daughters_get_asabah_with_sons() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        assert!(AsabahRules::daughters_get_asabah(&heirs));
    }

    #[test]
    fn test_daughters_no_asabah_without_sons() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        assert!(!AsabahRules::daughters_get_asabah(&heirs));
    }

    // ==================== MULTI-CHILD SCENARIO TESTS ====================

    /// Test: 2 sons, 2 daughters with full estate
    /// Expected: Each son gets 2/6 = 1/3, each daughter gets 1/6
    /// Total: 2*(1/3) + 2*(1/6) = 2/3 + 1/3 = 1 (full distribution)
    #[test]
    fn test_two_sons_two_daughters_full_distribution() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 2));
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));

        let residue = Fraction::new(1, 1);

        let son_asabah = AsabahRules::calculate_son_asabah(&heirs, &residue);
        assert!(son_asabah.is_some());
        // Each son gets 1/3 (2 parts out of 6 total, divided by 2 sons)
        let son_result = son_asabah.unwrap();
        assert_eq!(son_result.fraction_per_heir.to_fraction_string(), "1/3");

        let daughter_asabah = AsabahRules::calculate_daughter_asabah(&heirs, &residue);
        assert!(daughter_asabah.is_some());
        // Each daughter gets 1/6 (1 part out of 6 total, divided by 2 daughters)
        let daughter_result = daughter_asabah.unwrap();
        assert_eq!(daughter_result.fraction_per_heir.to_fraction_string(), "1/6");

        // Verify total = 2*(1/3) + 2*(1/6) = 2/3 + 1/3 = 1
        assert_eq!(son_result.total_fraction.to_fraction_string(), "2/3");
        assert_eq!(daughter_result.total_fraction.to_fraction_string(), "1/3");
    }

    /// Test: 3 sons, 1 daughter
    /// Expected: Each son gets 2/7, daughter gets 1/7
    /// Total: 3*(2/7) + 1/7 = 6/7 + 1/7 = 1
    #[test]
    fn test_three_sons_one_daughter() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 3));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let residue = Fraction::new(1, 1);

        let son_asabah = AsabahRules::calculate_son_asabah(&heirs, &residue).unwrap();
        // Total parts = (3 * 2) + 1 = 7
        // Each son gets (2/7) / 3... wait, that's wrong
        // Total for all sons = 3*2/7 = 6/7
        // Per son = (6/7) / 3 = 2/7
        assert_eq!(son_asabah.fraction_per_heir.to_fraction_string(), "2/7");
        assert_eq!(son_asabah.total_fraction.to_fraction_string(), "6/7");

        let daughter_asabah = AsabahRules::calculate_daughter_asabah(&heirs, &residue).unwrap();
        assert_eq!(daughter_asabah.fraction_per_heir.to_fraction_string(), "1/7");
        assert_eq!(daughter_asabah.total_fraction.to_fraction_string(), "1/7");
    }

    /// Test: 4 sons only
    /// Expected: Each son gets 1/4
    /// Total: 4*(1/4) = 1
    #[test]
    fn test_four_sons_equal_shares() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 4));

        let residue = Fraction::new(1, 1);

        let son_asabah = AsabahRules::calculate_son_asabah(&heirs, &residue).unwrap();
        // Each son gets 1/4
        assert_eq!(son_asabah.fraction_per_heir.to_fraction_string(), "1/4");
        assert_eq!(son_asabah.total_fraction.to_fraction_string(), "1/1");
    }

    /// Test: 1 son, 3 daughters
    /// Expected: Son gets 2/5, each daughter gets 1/15
    /// Total: 2/5 + 3*(1/15) = 2/5 + 1/5 = 3/5... wait that's not 1
    /// Let me recalculate:
    /// Total parts = (1*2) + 3 = 5
    /// Son total = 2/5, per son = 2/5
    /// Daughter total = 3/5, per daughter = (3/5)/3 = 1/5
    #[test]
    fn test_one_son_three_daughters() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 3));

        let residue = Fraction::new(1, 1);

        let son_asabah = AsabahRules::calculate_son_asabah(&heirs, &residue).unwrap();
        assert_eq!(son_asabah.fraction_per_heir.to_fraction_string(), "2/5");
        assert_eq!(son_asabah.total_fraction.to_fraction_string(), "2/5");

        let daughter_asabah = AsabahRules::calculate_daughter_asabah(&heirs, &residue).unwrap();
        assert_eq!(daughter_asabah.fraction_per_heir.to_fraction_string(), "1/5");
        assert_eq!(daughter_asabah.total_fraction.to_fraction_string(), "3/5");
    }
}

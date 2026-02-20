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
        let daughter_share = residue.div(&Fraction::new(total_parts, 1));

        Some(AsabahShare {
            heir_type: HeirType::Daughter,
            fraction_per_heir: daughter_share,
            total_fraction: residue.mul(&Fraction::new(daughter_count, total_parts)),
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

        let total_parts = if daughter_count > 0 {
            // Each son gets 2 shares, each daughter gets 1 share
            (son_count * 2) + daughter_count
        } else {
            // Only sons
            son_count
        };

        let son_share = residue.mul(&Fraction::new(2, total_parts));

        Some(AsabahShare {
            heir_type: HeirType::Son,
            fraction_per_heir: son_share.div(&Fraction::new(son_count, 1)),
            total_fraction: residue.mul(&Fraction::new(son_count * 2, total_parts)),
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

    #[test]
    fn test_sons_get_asabah() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 2));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));

        let residue = Fraction::new(1, 3); // After mother's 1/3
        let asabah = AsabahRules::calculate_asabah(&heirs, &residue);

        assert!(asabah.is_some());
        let result = asabah.unwrap();
        assert_eq!(result[0].heir_type, HeirType::Son);
        // Each son gets 1/6 (1/3 divided by 2)
        assert_eq!(result[0].fraction_per_heir.to_fraction_string(), "1/6");
    }

    #[test]
    fn test_sons_and_daughters_asabah() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));
        heirs.add_heir(Heir::new(HeirType::Wife, 1));

        let residue = Fraction::new(3, 8); // After wife's 1/8 = 5/8, wife takes 1/8, residue = 3/8

        let son_asabah = AsabahRules::calculate_son_asabah(&heirs, &residue);
        assert!(son_asabah.is_some());
        // Son gets 2/3 of residue (2 parts out of 3 total: 2 for son, 1 for daughter)
        assert_eq!(son_asabah.unwrap().fraction_per_heir.to_fraction_string(), "1/4");

        let daughter_asabah = AsabahRules::calculate_daughter_asabah(&heirs, &residue);
        assert!(daughter_asabah.is_some());
        // Daughter gets 1/3 of residue (1 part out of 3 total)
        assert_eq!(daughter_asabah.unwrap().fraction_per_heir.to_fraction_string(), "1/8");
    }

    #[test]
    fn test_has_asabah() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));

        assert!(AsabahRules::has_asabah(&heirs));
    }
}

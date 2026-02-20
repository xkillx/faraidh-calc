use crate::domain::{HeirSet, HeirType};
use crate::math::Fraction;

/// Fixed share calculation result
#[derive(Debug, Clone)]
pub struct FixedShareResult {
    pub heir_type: HeirType,
    pub share: Fraction,
    pub explanation: String,
    pub verse: String,
}

/// Implements fixed share rules (Ashabul Furudh)
pub struct FixedShareRules;

impl FixedShareRules {
    /// Calculate all fixed shares based on present heirs
    pub fn calculate_fixed_shares(heirs: &HeirSet) -> Vec<FixedShareResult> {
        let mut results = Vec::new();

        // Calculate husband's share
        if let Some(share) = Self::calculate_husband_share(heirs) {
            results.push(share);
        }

        // Calculate wife's share
        if let Some(share) = Self::calculate_wife_share(heirs) {
            results.push(share);
        }

        // Calculate father's share
        if let Some(share) = Self::calculate_father_share(heirs) {
            results.push(share);
        }

        // Calculate mother's share
        if let Some(share) = Self::calculate_mother_share(heirs) {
            results.push(share);
        }

        // Calculate daughter's shares
        results.extend(Self::calculate_daughter_shares(heirs));

        // Calculate granddaughter's shares
        results.extend(Self::calculate_granddaughter_shares(heirs));

        // Calculate sister's shares
        results.extend(Self::calculate_sister_shares(heirs));

        // Calculate maternal sibling shares
        results.extend(Self::calculate_maternal_sibling_shares(heirs));

        // Calculate paternal grandfather share
        if let Some(share) = Self::calculate_paternal_grandfather_share(heirs) {
            results.push(share);
        }

        results
    }

    /// Husband's share: 1/2 if no children, 1/4 if children exist
    /// Reference: QS. An-Nisa: 12
    fn calculate_husband_share(heirs: &HeirSet) -> Option<FixedShareResult> {
        if !heirs.has_heir_type(HeirType::Husband) {
            return None;
        }

        let count = heirs.get_count(HeirType::Husband);
        let has_children = heirs.has_children() || heirs.has_grandchildren();

        let (share, explanation) = if has_children {
            (
                Fraction::new(1, 4),
                "Suami mendapat 1/4 karena ada anak/cucu",
            )
        } else {
            (
                Fraction::new(1, 2),
                "Suami mendapat 1/2 karena tidak ada anak/cucu",
            )
        };

        Some(FixedShareResult {
            heir_type: HeirType::Husband,
            share: share.mul(&Fraction::new(count as i64, 1)),
            explanation: explanation.to_string(),
            verse: "QS. An-Nisa: 12".to_string(),
        })
    }

    /// Wife's share: 1/4 if no children, 1/8 if children exist
    /// Reference: QS. An-Nisa: 12
    fn calculate_wife_share(heirs: &HeirSet) -> Option<FixedShareResult> {
        if !heirs.has_heir_type(HeirType::Wife) {
            return None;
        }

        let count = heirs.get_count(HeirType::Wife);
        let has_children = heirs.has_children() || heirs.has_grandchildren();

        let (share, explanation) = if has_children {
            (Fraction::new(1, 8), "Istri mendapat 1/8 karena ada anak/cucu")
        } else {
            (Fraction::new(1, 4), "Istri mendapat 1/4 karena tidak ada anak/cucu")
        };

        Some(FixedShareResult {
            heir_type: HeirType::Wife,
            share: share.mul(&Fraction::new(count as i64, 1)),
            explanation: explanation.to_string(),
            verse: "QS. An-Nisa: 12".to_string(),
        })
    }

    /// Father's share: 1/6 fixed + potential asabah
    /// Reference: QS. An-Nisa: 11
    fn calculate_father_share(heirs: &HeirSet) -> Option<FixedShareResult> {
        if !heirs.has_heir_type(HeirType::Father) {
            return None;
        }

        let share = Fraction::new(1, 6);
        let explanation = if heirs.has_children() {
            "Ayah mendapat 1/6 tetap + asabah (sisa) karena ada anak"
        } else {
            "Ayah mendapat 1/6 tetap + asabah (sisa)"
        };

        Some(FixedShareResult {
            heir_type: HeirType::Father,
            share,
            explanation: explanation.to_string(),
            verse: "QS. An-Nisa: 11".to_string(),
        })
    }

    /// Mother's share: 1/6, or 1/3 in certain cases
    /// Reference: QS. An-Nisa: 11
    fn calculate_mother_share(heirs: &HeirSet) -> Option<FixedShareResult> {
        if !heirs.has_heir_type(HeirType::Mother) {
            return None;
        }

        let has_children = heirs.has_children() || heirs.has_grandchildren();
        let has_siblings = heirs.has_siblings();
        let count_parents = if heirs.has_father() { 1 } else { 0 }
            + if heirs.has_paternal_grandfather() { 1 } else { 0 };

        let (share, explanation) = if has_children {
            (Fraction::new(1, 6), "Ibu mendapat 1/6 karena ada anak/cucu")
        } else if has_siblings && count_parents >= 1 {
            (Fraction::new(1, 6), "Ibu mendapat 1/6 karena ada saudara dan salah satu orang tua")
        } else if count_parents >= 2 {
            (Fraction::new(1, 6), "Ibu mendapat 1/6 karena ada dua orang tua")
        } else {
            (Fraction::new(1, 3), "Ibu mendapat 1/3 karena tidak ada anak/saudara/seorang tua")
        };

        Some(FixedShareResult {
            heir_type: HeirType::Mother,
            share,
            explanation: explanation.to_string(),
            verse: "QS. An-Nisa: 11".to_string(),
        })
    }

    /// Daughter's share: 1/2 if single, 2/3 if multiple, with asabah when sons exist
    /// Reference: QS. An-Nisa: 11
    fn calculate_daughter_shares(heirs: &HeirSet) -> Vec<FixedShareResult> {
        if !heirs.has_heir_type(HeirType::Daughter) {
            return Vec::new();
        }

        let count = heirs.get_count(HeirType::Daughter);
        let has_sons = heirs.has_heir_type(HeirType::Son);

        let (share, explanation) = if count == 1 && !has_sons {
            (Fraction::new(1, 2), "Anak perempuan tunggal mendapat 1/2")
        } else if count >= 2 && !has_sons {
            (Fraction::new(2, 3), "Anak perempuan lebih dari satu mendapat 2/3 bersama-sama")
        } else {
            // With sons - they become asabah
            (Fraction::zero(), "Anak perempuan mendapat bagian asabah bersama anak laki-laki")
        };

        vec![FixedShareResult {
            heir_type: HeirType::Daughter,
            share,
            explanation: explanation.to_string(),
            verse: "QS. An-Nisa: 11".to_string(),
        }]
    }

    /// Granddaughter's share: 1/6 or 1/2
    /// Reference: QS. An-Nisa: 11 (qiyas)
    fn calculate_granddaughter_shares(heirs: &HeirSet) -> Vec<FixedShareResult> {
        if !heirs.has_heir_type(HeirType::Granddaughter) {
            return Vec::new();
        }

        let count = heirs.get_count(HeirType::Granddaughter);
        let has_daughters = heirs.has_heir_type(HeirType::Daughter);
        let has_grandsons = heirs.has_heir_type(HeirType::Grandson);

        // If daughters exist, granddaughters are blocked (hijab)
        if has_daughters {
            return Vec::new();
        }

        // If grandsons exist, granddaughters become asabah
        if has_grandsons {
            return vec![FixedShareResult {
                heir_type: HeirType::Granddaughter,
                share: Fraction::zero(),
                explanation: "Cucu perempuan mendapat bagian asabah bersama cucu laki-laki".to_string(),
                verse: "QS. An-Nisa: 11 (qiyas)".to_string(),
            }];
        }

        let (share, explanation) = if count == 1 {
            (Fraction::new(1, 2), "Cucu perempuan tunggal mendapat 1/2")
        } else {
            (Fraction::new(2, 3), "Cucu perempuan lebih dari satu mendapat 2/3 bersama-sama")
        };

        vec![FixedShareResult {
            heir_type: HeirType::Granddaughter,
            share,
            explanation: explanation.to_string(),
            verse: "QS. An-Nisa: 11 (qiyas)".to_string(),
        }]
    }

    /// Full sister and paternal half-sister shares
    /// Reference: QS. An-Nisa: 12, 176
    fn calculate_sister_shares(heirs: &HeirSet) -> Vec<FixedShareResult> {
        let mut results = Vec::new();

        // Check for blocking conditions
        let father_exists = heirs.has_heir_type(HeirType::Father)
            || heirs.has_heir_type(HeirType::PaternalGrandfather);
        let sons_exist = heirs.has_heir_type(HeirType::Son)
            || heirs.has_heir_type(HeirType::Grandson);

        // Sisters are blocked by father/grandfather and sons/grandsons
        if father_exists || sons_exist {
            return results;
        }

        // Full sisters
        if heirs.has_heir_type(HeirType::FullSister) {
            let count = heirs.get_count(HeirType::FullSister);
            let has_brothers = heirs.has_heir_type(HeirType::FullBrother);

            let (share, explanation) = if count == 1 && !has_brothers {
                (Fraction::new(1, 2), "Saudara perempuan seayahibu tunggal mendapat 1/2")
            } else if count >= 2 && !has_brothers {
                (Fraction::new(2, 3), "Saudara perempuan seayahibu lebih dari satu mendapat 2/3")
            } else {
                (Fraction::zero(), "Saudara perempuan seayahibu mendapat asabah bersama saudara laki-laki")
            };

            results.push(FixedShareResult {
                heir_type: HeirType::FullSister,
                share,
                explanation: explanation.to_string(),
                verse: "QS. An-Nisa: 176".to_string(),
            });
        }

        // Paternal half-sisters (only if no full sisters)
        if !heirs.has_heir_type(HeirType::FullSister) && heirs.has_heir_type(HeirType::PaternalHalfSister) {
            let count = heirs.get_count(HeirType::PaternalHalfSister);
            let has_half_brothers = heirs.has_heir_type(HeirType::PaternalHalfBrother);

            let (share, explanation) = if count == 1 && !has_half_brothers {
                (Fraction::new(1, 6), "Saudara perempuan seayah tunggal mendapat 1/6")
            } else if count >= 2 && !has_half_brothers {
                (Fraction::new(1, 2), "Saudara perempuan seayah lebih dari satu mendapat 1/2")
            } else {
                (Fraction::zero(), "Saudara perempuan seayah mendapat asabah bersama saudara laki-laki")
            };

            results.push(FixedShareResult {
                heir_type: HeirType::PaternalHalfSister,
                share,
                explanation: explanation.to_string(),
                verse: "QS. An-Nisa: 12".to_string(),
            });
        }

        results
    }

    /// Maternal siblings (1/6 shared equally)
    /// Reference: QS. An-Nisa: 12
    fn calculate_maternal_sibling_shares(heirs: &HeirSet) -> Vec<FixedShareResult> {
        if !heirs.has_heir_type(HeirType::MaternalBrother)
            && !heirs.has_heir_type(HeirType::MaternalSister) {
            return Vec::new();
        }

        // Maternal siblings are blocked by father/grandfather and children
        let blocked = heirs.has_father()
            || heirs.has_paternal_grandfather()
            || heirs.has_children()
            || heirs.has_grandchildren();

        if blocked {
            return Vec::new();
        }

        let count = heirs.get_count(HeirType::MaternalBrother)
            + heirs.get_count(HeirType::MaternalSister);

        let share = Fraction::new(1, 6);

        vec![FixedShareResult {
            heir_type: HeirType::MaternalBrother,
            share,
            explanation: format!("Saudara seibu ({} orang) mendapat 1/6 bersama-sama", count),
            verse: "QS. An-Nisa: 12".to_string(),
        }]
    }

    /// Paternal grandfather's share (same as father if father is absent)
    fn calculate_paternal_grandfather_share(heirs: &HeirSet) -> Option<FixedShareResult> {
        if !heirs.has_heir_type(HeirType::PaternalGrandfather) {
            return None;
        }

        // Grandfather is blocked by father
        if heirs.has_heir_type(HeirType::Father) {
            return None;
        }

        let share = Fraction::new(1, 6);

        Some(FixedShareResult {
            heir_type: HeirType::PaternalGrandfather,
            share,
            explanation: "Kakek mendapat 1/6 tetap + asabah (sisa) jika tidak ada ayah".to_string(),
            verse: "QS. An-Nisa: 11 (qiyas)".to_string(),
        })
    }
}

/// Get total of all fixed shares
pub fn get_total_fixed_shares(fixed_shares: &[FixedShareResult]) -> Fraction {
    fixed_shares
        .iter()
        .fold(Fraction::zero(), |acc, result| acc.add(&result.share))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_husband_share_no_children() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(crate::domain::Heir::new(HeirType::Husband, 1));

        let results = FixedShareRules::calculate_fixed_shares(&heirs);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].share.to_fraction_string(), "1/2");
    }

    #[test]
    fn test_husband_share_with_children() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(crate::domain::Heir::new(HeirType::Husband, 1));
        heirs.add_heir(crate::domain::Heir::new(HeirType::Daughter, 1));

        let results = FixedShareRules::calculate_fixed_shares(&heirs);
        let husband_share = results.iter().find(|r| r.heir_type == HeirType::Husband);
        assert!(husband_share.is_some());
        assert_eq!(husband_share.unwrap().share.to_fraction_string(), "1/4");
    }

    #[test]
    fn test_total_fixed_shares() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(crate::domain::Heir::new(HeirType::Husband, 1));
        heirs.add_heir(crate::domain::Heir::new(HeirType::Mother, 1));

        let results = FixedShareRules::calculate_fixed_shares(&heirs);
        let total = get_total_fixed_shares(&results);
        // 1/2 + 1/3 = 5/6
        assert_eq!(total.to_fraction_string(), "5/6");
    }
}

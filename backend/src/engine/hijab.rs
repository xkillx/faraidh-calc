use crate::domain::{HeirSet, HeirType};
use std::collections::HashSet;

/// Hijab (blocking) rules - determines which heirs are blocked or have reduced shares
pub struct HijabRules;

impl HijabRules {
    /// Apply hijab rules to determine which heirs are eligible
    /// Returns a new HeirSet with only eligible heirs
    pub fn apply_hijab(heirs: &HeirSet) -> HeirSet {
        let blocked = Self::get_blocked_heirs(heirs);
        let mut filtered = HeirSet::new();

        for heir in &heirs.heirs {
            if !blocked.contains(&heir.heir_type) && heir.is_alive {
                filtered.add_heir(heir.clone());
            }
        }

        filtered
    }

    /// Get set of heir types that are blocked
    pub fn get_blocked_heirs(heirs: &HeirSet) -> HashSet<HeirType> {
        let mut blocked = HashSet::new();

        // Father blocks paternal grandfather
        if heirs.has_heir_type(HeirType::Father) {
            blocked.insert(HeirType::PaternalGrandfather);
        }

        // Sons and grandsons block many heirs
        if heirs.has_heir_type(HeirType::Son) || heirs.has_heir_type(HeirType::Grandson) {
            // Blocked from receiving fixed shares (except as asabah)
            blocked.insert(HeirType::FullBrother);
            blocked.insert(HeirType::FullSister);
            blocked.insert(HeirType::PaternalHalfBrother);
            blocked.insert(HeirType::PaternalHalfSister);
            blocked.insert(HeirType::MaternalBrother);
            blocked.insert(HeirType::MaternalSister);
        }

        // Father and grandfather block siblings
        if heirs.has_heir_type(HeirType::Father) || heirs.has_heir_type(HeirType::PaternalGrandfather) {
            blocked.insert(HeirType::FullBrother);
            blocked.insert(HeirType::FullSister);
            blocked.insert(HeirType::PaternalHalfBrother);
            blocked.insert(HeirType::PaternalHalfSister);
        }

        // Daughters block granddaughters from fixed shares
        if heirs.has_heir_type(HeirType::Daughter) {
            blocked.insert(HeirType::Granddaughter);
        }

        // Full siblings block paternal half-siblings in some cases
        if heirs.has_heir_type(HeirType::FullBrother) || heirs.has_heir_type(HeirType::FullSister) {
            // Paternal half-sisters only get fixed share if no full sisters
            // (this is handled in rule.rs, not as a complete block)
        }

        // Father, children, and grandchildren block maternal siblings
        if heirs.has_heir_type(HeirType::Father)
            || heirs.has_heir_type(HeirType::PaternalGrandfather)
            || heirs.has_heir_type(HeirType::Son)
            || heirs.has_heir_type(HeirType::Daughter)
            || heirs.has_heir_type(HeirType::Grandson)
            || heirs.has_heir_type(HeirType::Granddaughter)
        {
            blocked.insert(HeirType::MaternalBrother);
            blocked.insert(HeirType::MaternalSister);
        }

        blocked
    }

    /// Check if a specific heir type is blocked
    pub fn is_heir_blocked(heirs: &HeirSet, heir_type: HeirType) -> bool {
        let blocked = Self::get_blocked_heirs(heirs);
        blocked.contains(&heir_type)
    }

    /// Get partial hijab (reduction) information
    /// Returns Some with explanation if heir's share is reduced
    pub fn get_partial_hijab(heirs: &HeirSet, heir_type: HeirType) -> Option<String> {
        match heir_type {
            HeirType::PaternalHalfSister => {
                if heirs.has_heir_type(HeirType::FullSister) {
                    Some("Dihalangi oleh saudara seayahibu dari mendapat 1/2, hanya dapat 1/6".to_string())
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Heir;

    // ==================== TC-HIJAB-001: Father Blocks Paternal Grandfather ====================
    #[test]
    fn test_father_blocks_grandfather() {
        // TC-HIJAB-001: Verify father blocks paternal grandfather
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::PaternalGrandfather, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::PaternalGrandfather));
        assert!(HijabRules::is_heir_blocked(&heirs, HeirType::PaternalGrandfather));
    }

    #[test]
    fn test_father_blocks_grandfather_apply() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::PaternalGrandfather, 1));

        let filtered = HijabRules::apply_hijab(&heirs);
        assert!(filtered.has_heir_type(HeirType::Father));
        assert!(!filtered.has_heir_type(HeirType::PaternalGrandfather));
    }

    // ==================== TC-HIJAB-002: Son Blocks Siblings ====================
    #[test]
    fn test_sons_block_siblings() {
        // TC-HIJAB-002: Verify son blocks all siblings
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::FullBrother, 1));
        heirs.add_heir(Heir::new(HeirType::PaternalHalfBrother, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::FullBrother));
        assert!(blocked.contains(&HeirType::FullSister));
        assert!(blocked.contains(&HeirType::PaternalHalfBrother));
        assert!(blocked.contains(&HeirType::PaternalHalfSister));
        assert!(blocked.contains(&HeirType::MaternalBrother));
        assert!(blocked.contains(&HeirType::MaternalSister));
    }

    #[test]
    fn test_grandsons_also_block_siblings() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Grandson, 1));
        heirs.add_heir(Heir::new(HeirType::FullBrother, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::FullBrother));
    }

    #[test]
    fn test_son_receives_inheritance() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::FullBrother, 1));

        let filtered = HijabRules::apply_hijab(&heirs);
        assert!(filtered.has_heir_type(HeirType::Son));
        assert!(!filtered.has_heir_type(HeirType::FullBrother));
    }

    // ==================== TC-HIJAB-003: Daughter Blocks Granddaughter ====================
    #[test]
    fn test_daughters_block_granddaughters() {
        // TC-HIJAB-003: Verify daughter blocks granddaughter from fixed share
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));
        heirs.add_heir(Heir::new(HeirType::Granddaughter, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::Granddaughter));
    }

    #[test]
    fn test_multiple_daughters_block_granddaughters() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Daughter, 2));
        heirs.add_heir(Heir::new(HeirType::Granddaughter, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::Granddaughter));
    }

    // ==================== TC-HIJAB-004: Multiple Blocking Rules ====================
    #[test]
    fn test_father_and_son_together() {
        // TC-HIJAB-004: Verify multiple blocks work together
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::PaternalGrandfather, 1));
        heirs.add_heir(Heir::new(HeirType::FullBrother, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        // Father blocks grandfather
        assert!(blocked.contains(&HeirType::PaternalGrandfather));
        // Son blocks siblings
        assert!(blocked.contains(&HeirType::FullBrother));
        // Father and Son should NOT be blocked
        assert!(!blocked.contains(&HeirType::Father));
        assert!(!blocked.contains(&HeirType::Son));
    }

    #[test]
    fn test_no_blocking_when_no_conflicts() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Husband, 1));
        heirs.add_heir(Heir::new(HeirType::Mother, 1));
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert_eq!(blocked.len(), 0);
    }

    #[test]
    fn test_father_blocks_paternal_half_siblings() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::PaternalHalfBrother, 1));
        heirs.add_heir(Heir::new(HeirType::PaternalHalfSister, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::PaternalHalfBrother));
        assert!(blocked.contains(&HeirType::PaternalHalfSister));
    }

    #[test]
    fn test_children_block_maternal_siblings() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::MaternalBrother, 1));
        heirs.add_heir(Heir::new(HeirType::MaternalSister, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::MaternalBrother));
        assert!(blocked.contains(&HeirType::MaternalSister));
    }

    #[test]
    fn test_grandchildren_block_maternal_siblings() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Granddaughter, 1));
        heirs.add_heir(Heir::new(HeirType::MaternalBrother, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::MaternalBrother));
    }

    #[test]
    fn test_partial_hijab_for_paternal_half_sister() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::FullSister, 1));
        heirs.add_heir(Heir::new(HeirType::PaternalHalfSister, 1));

        let partial = HijabRules::get_partial_hijab(&heirs, HeirType::PaternalHalfSister);
        assert!(partial.is_some());
        assert!(partial.unwrap().contains("dihalangi"));
    }

    #[test]
    fn test_no_partial_hijab_without_full_sister() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::PaternalHalfSister, 1));

        let partial = HijabRules::get_partial_hijab(&heirs, HeirType::PaternalHalfSister);
        assert!(partial.is_none());
    }
}

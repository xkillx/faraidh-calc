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

    #[test]
    fn test_father_blocks_grandfather() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Father, 1));
        heirs.add_heir(Heir::new(HeirType::PaternalGrandfather, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::PaternalGrandfather));
    }

    #[test]
    fn test_sons_block_siblings() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Son, 1));
        heirs.add_heir(Heir::new(HeirType::FullBrother, 1));
        heirs.add_heir(Heir::new(HeirType::FullSister, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::FullBrother));
        assert!(blocked.contains(&HeirType::FullSister));
    }

    #[test]
    fn test_daughters_block_granddaughters() {
        let mut heirs = HeirSet::new();
        heirs.add_heir(Heir::new(HeirType::Daughter, 1));
        heirs.add_heir(Heir::new(HeirType::Granddaughter, 1));

        let blocked = HijabRules::get_blocked_heirs(&heirs);
        assert!(blocked.contains(&HeirType::Granddaughter));
    }
}

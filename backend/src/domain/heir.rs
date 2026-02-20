use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;

/// Category of heir in Islamic inheritance law
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeirCategory {
    /// Fixed share heirs (Ashabul Furudh)
    FixedShare,
    /// Residual heirs (Asabah)
    Residual,
    /// Distant relatives (Dhawi Arham)
    Distant,
}

/// Islamic inheritance heir types with their properties
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeirType {
    // Fixed Share Heirs (Ashabul Furudh)
    #[serde(rename = "husband")]
    Husband,
    #[serde(rename = "wife")]
    Wife,
    #[serde(rename = "father")]
    Father,
    #[serde(rename = "mother")]
    Mother,
    #[serde(rename = "paternal_grandfather")]
    PaternalGrandfather,
    #[serde(rename = "paternal_grandmother")]
    PaternalGrandmother,
    #[serde(rename = "maternal_grandmother")]
    MaternalGrandmother,
    #[serde(rename = "daughter")]
    Daughter,
    #[serde(rename = "granddaughter")]
    Granddaughter,
    #[serde(rename = "full_sister")]
    FullSister,
    #[serde(rename = "paternal_half_sister")]
    PaternalHalfSister,
    #[serde(rename = "maternal_brother")]
    MaternalBrother,
    #[serde(rename = "maternal_sister")]
    MaternalSister,

    // Residual Heirs (Asabah)
    #[serde(rename = "son")]
    Son,
    #[serde(rename = "grandson")]
    Grandson,
    #[serde(rename = "full_brother")]
    FullBrother,
    #[serde(rename = "paternal_half_brother")]
    PaternalHalfBrother,

    // For database compatibility
    #[serde(other)]
    Unknown,
}

impl HeirType {
    /// Get the category of this heir
    pub fn category(&self) -> HeirCategory {
        match self {
            HeirType::Husband
            | HeirType::Wife
            | HeirType::Father
            | HeirType::Mother
            | HeirType::PaternalGrandfather
            | HeirType::PaternalGrandmother
            | HeirType::MaternalGrandmother
            | HeirType::Daughter
            | HeirType::Granddaughter
            | HeirType::FullSister
            | HeirType::PaternalHalfSister
            | HeirType::MaternalBrother
            | HeirType::MaternalSister => HeirCategory::FixedShare,

            HeirType::Son
            | HeirType::Grandson
            | HeirType::FullBrother
            | HeirType::PaternalHalfBrother => HeirCategory::Residual,

            HeirType::Unknown => HeirCategory::Distant,
        }
    }

    /// Check if this heir can be a residual heir (asabah)
    pub fn can_be_asabah(&self) -> bool {
        matches!(
            self,
            HeirType::Son
                | HeirType::Grandson
                | HeirType::Father
                | HeirType::PaternalGrandfather
                | HeirType::FullBrother
                | HeirType::PaternalHalfBrother
        )
    }

    /// Get display name for this heir type
    pub fn display_name(&self) -> &'static str {
        match self {
            HeirType::Husband => "Suami",
            HeirType::Wife => "Istri",
            HeirType::Father => "Ayah",
            HeirType::Mother => "Ibu",
            HeirType::PaternalGrandfather => "Kakek",
            HeirType::PaternalGrandmother => "Nenek (pihak ayah)",
            HeirType::MaternalGrandmother => "Nenek (pihak ibu)",
            HeirType::Son => "Anak laki-laki",
            HeirType::Daughter => "Anak perempuan",
            HeirType::Grandson => "Cucu laki-laki",
            HeirType::Granddaughter => "Cucu perempuan",
            HeirType::FullBrother => "Saudara laki-laki seayahibu",
            HeirType::FullSister => "Saudara perempuan seayahibu",
            HeirType::PaternalHalfBrother => "Saudara laki-laki seayah",
            HeirType::PaternalHalfSister => "Saudara perempuan seayah",
            HeirType::MaternalBrother => "Saudara laki-laki seibu",
            HeirType::MaternalSister => "Saudara perempuan seibu",
            HeirType::Unknown => "Tidak diketahui",
        }
    }
}

impl fmt::Display for HeirType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

/// Represents an heir in a calculation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Heir {
    pub heir_type: HeirType,
    pub count: u32,
    pub is_alive: bool,
}

impl Heir {
    pub fn new(heir_type: HeirType, count: u32) -> Self {
        Self {
            heir_type,
            count,
            is_alive: true,
        }
    }

    pub fn with_status(heir_type: HeirType, count: u32, is_alive: bool) -> Self {
        Self {
            heir_type,
            count,
            is_alive,
        }
    }
}

/// Collection of heirs for a calculation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeirSet {
    pub heirs: Vec<Heir>,
}

impl HeirSet {
    pub fn new() -> Self {
        Self { heirs: Vec::new() }
    }

    pub fn add_heir(&mut self, heir: Heir) {
        self.heirs.push(heir);
    }

    /// Check if a specific heir type exists in the set
    pub fn has_heir_type(&self, heir_type: HeirType) -> bool {
        self.heirs.iter().any(|h| h.heir_type == heir_type && h.is_alive)
    }

    /// Get count of specific heir type
    pub fn get_count(&self, heir_type: HeirType) -> u32 {
        self.heirs
            .iter()
            .filter(|h| h.heir_type == heir_type && h.is_alive)
            .map(|h| h.count)
            .sum()
    }

    /// Get all unique heir types present
    pub fn heir_types(&self) -> HashSet<HeirType> {
        self.heirs
            .iter()
            .filter(|h| h.is_alive)
            .map(|h| h.heir_type)
            .collect()
    }

    /// Check if any children exist (sons or daughters)
    pub fn has_children(&self) -> bool {
        self.has_heir_type(HeirType::Son) || self.has_heir_type(HeirType::Daughter)
    }

    /// Check if any grandchildren exist
    pub fn has_grandchildren(&self) -> bool {
        self.has_heir_type(HeirType::Grandson) || self.has_heir_type(HeirType::Granddaughter)
    }

    /// Check if father exists
    pub fn has_father(&self) -> bool {
        self.has_heir_type(HeirType::Father)
    }

    /// Check if paternal grandfather exists
    pub fn has_paternal_grandfather(&self) -> bool {
        self.has_heir_type(HeirType::PaternalGrandfather)
    }

    /// Check if any siblings exist
    pub fn has_siblings(&self) -> bool {
        self.has_heir_type(HeirType::FullBrother)
            || self.has_heir_type(HeirType::FullSister)
            || self.has_heir_type(HeirType::PaternalHalfBrother)
            || self.has_heir_type(HeirType::PaternalHalfSister)
            || self.has_heir_type(HeirType::MaternalBrother)
            || self.has_heir_type(HeirType::MaternalSister)
    }
}

impl Default for HeirSet {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heir_type_category() {
        assert_eq!(HeirType::Husband.category(), HeirCategory::FixedShare);
        assert_eq!(HeirType::Son.category(), HeirCategory::Residual);
    }

    #[test]
    fn test_heir_set_has_children() {
        let mut set = HeirSet::new();
        assert!(!set.has_children());

        set.add_heir(Heir::new(HeirType::Son, 1));
        assert!(set.has_children());
    }

    #[test]
    fn test_heir_set_get_count() {
        let mut set = HeirSet::new();
        set.add_heir(Heir::new(HeirType::Daughter, 2));
        set.add_heir(Heir::new(HeirType::Daughter, 1));

        assert_eq!(set.get_count(HeirType::Daughter), 3);
    }
}

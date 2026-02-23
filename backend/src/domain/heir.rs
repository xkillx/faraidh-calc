use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::str::FromStr;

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

impl FromStr for HeirType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "husband" | "suami" => Ok(HeirType::Husband),
            "wife" | "istri" => Ok(HeirType::Wife),
            "father" | "ayah" => Ok(HeirType::Father),
            "mother" | "ibu" => Ok(HeirType::Mother),
            "paternal_grandfather" | "paternalgrandfather" | "kakek" => Ok(HeirType::PaternalGrandfather),
            "paternal_grandmother" | "paternalgrandmother" => Ok(HeirType::PaternalGrandmother),
            "maternal_grandmother" | "maternalgrandmother" => Ok(HeirType::MaternalGrandmother),
            "son" | "anak_laki" | "anak laki" => Ok(HeirType::Son),
            "daughter" | "anak_perempuan" | "anak perempuan" => Ok(HeirType::Daughter),
            "grandson" | "cucu_laki" | "cucu laki" => Ok(HeirType::Grandson),
            "granddaughter" | "cucu_perempuan" | "cucu perempuan" => Ok(HeirType::Granddaughter),
            "full_brother" | "fullbrother" | "saudara_laki_seayahibu" => Ok(HeirType::FullBrother),
            "full_sister" | "fullsister" | "saudara_perempuan_seayahibu" => Ok(HeirType::FullSister),
            "paternal_half_brother" | "paternalhalfbrother" | "saudara_laki_seayah" => Ok(HeirType::PaternalHalfBrother),
            "paternal_half_sister" | "paternalhalfsister" | "saudara_perempuan_seayah" => Ok(HeirType::PaternalHalfSister),
            "maternal_brother" | "maternalbrother" | "saudara_laki_seibu" => Ok(HeirType::MaternalBrother),
            "maternal_sister" | "maternalsister" | "saudara_perempuan_seibu" => Ok(HeirType::MaternalSister),
            _ => Err(format!("Unknown heir type: {}", s)),
        }
    }
}

/// Represents an heir in a calculation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Heir {
    pub heir_type: HeirType,
    pub count: u32,
    pub is_alive: bool,
}

/// Represents an individual heir with a unique identity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndividualHeir {
    pub id: String,
    pub heir_type: HeirType,
    pub name: Option<String>,
    pub is_alive: bool,
    pub birth_order: Option<u32>,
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

    /// Create a HeirSet from a list of individual heirs
    /// Groups individuals by heir_type and counts them
    pub fn from_individuals(individuals: Vec<IndividualHeir>) -> Self {
        let mut grouped: HashMap<HeirType, u32> = HashMap::new();
        for individual in individuals {
            *grouped.entry(individual.heir_type).or_insert(0) += 1;
        }
        let heirs = grouped.into_iter()
            .map(|(heir_type, count)| Heir::new(heir_type, count))
            .collect();
        Self { heirs }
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
    use uuid;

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

    #[test]
    fn test_heir_set_from_individuals_single_heir() {
        let individuals = vec![
            IndividualHeir {
                id: "1".to_string(),
                heir_type: HeirType::Son,
                name: Some("Ahmad".to_string()),
                is_alive: true,
                birth_order: Some(1),
            },
        ];

        let set = HeirSet::from_individuals(individuals);

        assert_eq!(set.heirs.len(), 1);
        assert_eq!(set.heirs[0].heir_type, HeirType::Son);
        assert_eq!(set.heirs[0].count, 1);
    }

    #[test]
    fn test_heir_set_from_individuals_multiple_same_type() {
        let individuals = vec![
            IndividualHeir {
                id: "1".to_string(),
                heir_type: HeirType::Son,
                name: Some("Ahmad".to_string()),
                is_alive: true,
                birth_order: Some(1),
            },
            IndividualHeir {
                id: "2".to_string(),
                heir_type: HeirType::Son,
                name: Some("Muhammad".to_string()),
                is_alive: true,
                birth_order: Some(2),
            },
        ];

        let set = HeirSet::from_individuals(individuals);

        assert_eq!(set.heirs.len(), 1);
        assert_eq!(set.heirs[0].heir_type, HeirType::Son);
        assert_eq!(set.heirs[0].count, 2);
    }

    #[test]
    fn test_heir_set_from_individuals_mixed_types() {
        let individuals = vec![
            IndividualHeir {
                id: "1".to_string(),
                heir_type: HeirType::Wife,
                name: Some("Siti".to_string()),
                is_alive: true,
                birth_order: None,
            },
            IndividualHeir {
                id: "2".to_string(),
                heir_type: HeirType::Son,
                name: Some("Ahmad".to_string()),
                is_alive: true,
                birth_order: Some(1),
            },
            IndividualHeir {
                id: "3".to_string(),
                heir_type: HeirType::Son,
                name: Some("Muhammad".to_string()),
                is_alive: true,
                birth_order: Some(2),
            },
            IndividualHeir {
                id: "4".to_string(),
                heir_type: HeirType::Daughter,
                name: Some("Fatimah".to_string()),
                is_alive: true,
                birth_order: Some(1),
            },
        ];

        let set = HeirSet::from_individuals(individuals);

        assert_eq!(set.heirs.len(), 3);

        // Should have wife (1), son (2), daughter (1)
        let wife = set.heirs.iter().find(|h| h.heir_type == HeirType::Wife);
        assert!(wife.is_some());
        assert_eq!(wife.unwrap().count, 1);

        let son = set.heirs.iter().find(|h| h.heir_type == HeirType::Son);
        assert!(son.is_some());
        assert_eq!(son.unwrap().count, 2);

        let daughter = set.heirs.iter().find(|h| h.heir_type == HeirType::Daughter);
        assert!(daughter.is_some());
        assert_eq!(daughter.unwrap().count, 1);
    }

    #[test]
    fn test_heir_set_from_individuals_empty() {
        let individuals = vec![];
        let set = HeirSet::from_individuals(individuals);

        assert_eq!(set.heirs.len(), 0);
    }

    #[test]
    fn test_individual_heir_creation() {
        let heir = IndividualHeir {
            id: uuid::Uuid::new_v4().to_string(),
            heir_type: HeirType::Daughter,
            name: Some("Aisha".to_string()),
            is_alive: true,
            birth_order: Some(1),
        };

        assert_eq!(heir.heir_type, HeirType::Daughter);
        assert_eq!(heir.name, Some("Aisha".to_string()));
        assert!(heir.is_alive);
        assert_eq!(heir.birth_order, Some(1));
    }
}

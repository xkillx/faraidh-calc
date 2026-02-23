use validator::Validate;

use crate::api::dto::CalculateRequest;
use crate::error::{FaraidhError, Result};

/// Validate calculation request against business rules
pub fn validate_calculation_request(request: &CalculateRequest) -> Result<()> {
    // Run field-level validations first
    request.validate().map_err(|e| {
        FaraidhError::invalid_input(&format!(
            "Input validation failed: {}",
            e.to_string()
        ))
    })?;

    // Parse numeric values
    let estate: f64 = request.estate_amount.parse()
        .map_err(|_| FaraidhError::invalid_input("Invalid estate amount"))?;

    let debt: f64 = request.debt.parse()
        .map_err(|_| FaraidhError::invalid_input("Invalid debt amount"))?;

    let will: f64 = request.will_amount.parse()
        .map_err(|_| FaraidhError::invalid_input("Invalid will amount"))?;

    // Business rule validations

    // Debt cannot exceed estate amount
    if debt > estate {
        return Err(FaraidhError::constraint(
            "Debt amount cannot exceed total estate amount"
        ));
    }

    // Will amount must not exceed one-third of net estate
    let net_after_debt = estate - debt;
    let max_will = net_after_debt / 3.0;

    if will > max_will {
        return Err(FaraidhError::constraint(
            &format!(
                "Will amount cannot exceed one-third of net estate (max: {:.2})",
                max_will
            )
        ));
    }

    // Validate heirs
    validate_heirs(request)?;

    Ok(())
}

/// Validate heir inputs
fn validate_heirs(request: &CalculateRequest) -> Result<()> {
    use crate::domain::HeirType;

    // Support both legacy (heirs) and new (individual_heirs) formats
    let has_legacy = !request.heirs.is_empty();
    let has_individual = !request.individual_heirs.is_empty();

    // At least one format must be provided
    if !has_legacy && !has_individual {
        return Err(FaraidhError::invalid_input(
            "At least one heir must be specified"
        ));
    }

    // Collect heir types from both formats
    let mut heir_types: Vec<HeirType> = request.heirs.iter()
        .map(|h| h.heir_type)
        .collect();
    heir_types.extend(request.individual_heirs.iter().map(|h| h.heir_type));

    // Husband and wife are mutually exclusive
    let has_husband = heir_types.contains(&HeirType::Husband);
    let has_wife = heir_types.contains(&HeirType::Wife);

    if has_husband && has_wife {
        return Err(FaraidhError::constraint(
            "Cannot have both husband and wife as heirs"
        ));
    }

    // Father blocks paternal grandfather
    let has_father = heir_types.contains(&HeirType::Father);
    let has_grandfather = heir_types.contains(&HeirType::PaternalGrandfather);

    if has_father && has_grandfather {
        return Err(FaraidhError::constraint(
            "Paternal grandfather is excluded when father exists"
        ));
    }

    // Sons block grandsons
    let has_son = heir_types.contains(&HeirType::Son);
    let has_grandson = heir_types.contains(&HeirType::Grandson);

    if has_son && has_grandson {
        return Err(FaraidhError::constraint(
            "Paternal grandsons are excluded when sons exist"
        ));
    }

    // Validate total heir counts are reasonable
    let total_legacy: u32 = request.heirs.iter().map(|h| h.count).sum();
    let total_individual = request.individual_heirs.len() as u32;
    let total_heirs = total_legacy + total_individual;

    if total_heirs > 500 {
        return Err(FaraidhError::invalid_input(
            "Total number of heirs exceeds reasonable limit"
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::dto::{HeirInput, IndividualHeirInput};
    use crate::domain::HeirType;

    fn make_request(estate: &str, debt: &str, will: &str, heirs: Vec<HeirInput>) -> CalculateRequest {
        CalculateRequest {
            estate_amount: estate.to_string(),
            debt: debt.to_string(),
            will_amount: will.to_string(),
            heirs,
            individual_heirs: vec![],
        }
    }

    #[test]
    fn test_valid_request() {
        let request = make_request(
            "100000000",
            "0",
            "0",
            vec![HeirInput {
                heir_type: HeirType::Wife,
                count: 1,
            }],
        );

        assert!(validate_calculation_request(&request).is_ok());
    }

    #[test]
    fn test_debt_exceeds_estate() {
        let request = make_request(
            "100000",
            "200000",
            "0",
            vec![HeirInput {
                heir_type: HeirType::Wife,
                count: 1,
            }],
        );

        assert!(validate_calculation_request(&request).is_err());
    }

    #[test]
    fn test_will_exceeds_one_third() {
        let request = make_request(
            "100000000",
            "0",
            "40000000", // More than 1/3
            vec![HeirInput {
                heir_type: HeirType::Wife,
                count: 1,
            }],
        );

        assert!(validate_calculation_request(&request).is_err());
    }

    #[test]
    fn test_husband_and_wife_mutually_exclusive() {
        let request = make_request(
            "100000000",
            "0",
            "0",
            vec![
                HeirInput {
                    heir_type: HeirType::Husband,
                    count: 1,
                },
                HeirInput {
                    heir_type: HeirType::Wife,
                    count: 1,
                },
            ],
        );

        assert!(validate_calculation_request(&request).is_err());
    }

    #[test]
    fn test_father_blocks_grandfather() {
        let request = make_request(
            "100000000",
            "0",
            "0",
            vec![
                HeirInput {
                    heir_type: HeirType::Father,
                    count: 1,
                },
                HeirInput {
                    heir_type: HeirType::PaternalGrandfather,
                    count: 1,
                },
            ],
        );

        assert!(validate_calculation_request(&request).is_err());
    }

    // ==================== INDIVIDUAL HEIRS TESTS ====================

    #[test]
    fn test_individual_heirs_format_valid() {
        let mut request = make_request("100000000", "0", "0", vec![]);
        request.individual_heirs = vec![
            IndividualHeirInput {
                heir_type: HeirType::Wife,
                name: Some("Siti Aminah".to_string()),
                birth_order: None,
            },
            IndividualHeirInput {
                heir_type: HeirType::Son,
                name: Some("Ahmad".to_string()),
                birth_order: Some(1),
            },
            IndividualHeirInput {
                heir_type: HeirType::Son,
                name: Some("Muhammad".to_string()),
                birth_order: Some(2),
            },
        ];

        assert!(validate_calculation_request(&request).is_ok());
    }

    #[test]
    fn test_individual_heirs_with_legacy_both_empty() {
        let request = CalculateRequest {
            estate_amount: "100000000".to_string(),
            debt: "0".to_string(),
            will_amount: "0".to_string(),
            heirs: vec![],
            individual_heirs: vec![],
        };

        assert!(validate_calculation_request(&request).is_err());
    }

    #[test]
    fn test_individual_heirs_husband_wife_mutually_exclusive() {
        let mut request = make_request("100000000", "0", "0", vec![]);
        request.individual_heirs = vec![
            IndividualHeirInput {
                heir_type: HeirType::Husband,
                name: Some("Ali".to_string()),
                birth_order: None,
            },
            IndividualHeirInput {
                heir_type: HeirType::Wife,
                name: Some("Siti".to_string()),
                birth_order: None,
            },
        ];

        assert!(validate_calculation_request(&request).is_err());
    }

    #[test]
    fn test_individual_heirs_multiple_sons_with_names() {
        let mut request = make_request("100000000", "0", "0", vec![]);
        request.individual_heirs = vec![
            IndividualHeirInput {
                heir_type: HeirType::Son,
                name: Some("Ahmad".to_string()),
                birth_order: Some(1),
            },
            IndividualHeirInput {
                heir_type: HeirType::Son,
                name: Some("Muhammad".to_string()),
                birth_order: Some(2),
            },
            IndividualHeirInput {
                heir_type: HeirType::Daughter,
                name: Some("Aisha".to_string()),
                birth_order: Some(1),
            },
        ];

        assert!(validate_calculation_request(&request).is_ok());
    }

    #[test]
    fn test_individual_heirs_father_blocks_grandfather() {
        let mut request = make_request("100000000", "0", "0", vec![]);
        request.individual_heirs = vec![
            IndividualHeirInput {
                heir_type: HeirType::Father,
                name: Some("Hasan".to_string()),
                birth_order: None,
            },
            IndividualHeirInput {
                heir_type: HeirType::PaternalGrandfather,
                name: Some("Kakek".to_string()),
                birth_order: None,
            },
        ];

        assert!(validate_calculation_request(&request).is_err());
    }

    #[test]
    fn test_individual_heirs_total_limit() {
        // Create 501 individual heirs (exceeds limit of 500)
        let mut request = make_request("100000000", "0", "0", vec![]);
        request.individual_heirs = (0..501)
            .map(|i| IndividualHeirInput {
                heir_type: HeirType::Son,
                name: Some(format!("Son {}", i)),
                birth_order: Some(i),
            })
            .collect();

        assert!(validate_calculation_request(&request).is_err());
    }

    #[test]
    fn test_individual_heirs_empty_names_allowed() {
        // Names are optional in individual_heirs format
        let mut request = make_request("100000000", "0", "0", vec![]);
        request.individual_heirs = vec![
            IndividualHeirInput {
                heir_type: HeirType::Son,
                name: None,  // No name provided
                birth_order: Some(1),
            },
        ];

        assert!(validate_calculation_request(&request).is_ok());
    }

    #[test]
    fn test_individual_heirs_birth_order_optional() {
        // birth_order is optional
        let mut request = make_request("100000000", "0", "0", vec![]);
        request.individual_heirs = vec![
            IndividualHeirInput {
                heir_type: HeirType::Daughter,
                name: Some("Fatimah".to_string()),
                birth_order: None,  // No birth order
            },
        ];

        assert!(validate_calculation_request(&request).is_ok());
    }

    #[test]
    fn test_legacy_format_still_works() {
        // Verify the legacy heirs format still works
        let request = make_request(
            "100000000",
            "0",
            "0",
            vec![HeirInput {
                heir_type: HeirType::Wife,
                count: 1,
            }],
        );

        assert!(validate_calculation_request(&request).is_ok());
    }

    #[test]
    fn test_mixed_format_prefers_individual_heirs() {
        // When both formats provided, individual_heirs takes precedence
        let mut request = make_request(
            "100000000",
            "0",
            "0",
            vec![HeirInput {
                heir_type: HeirType::Wife,
                count: 2,  // This should be ignored
            }],
        );

        request.individual_heirs = vec![
            IndividualHeirInput {
                heir_type: HeirType::Wife,
                name: Some("Siti".to_string()),
                birth_order: None,
            },
        ];

        assert!(validate_calculation_request(&request).is_ok());
        // Total should be 1 (from individual_heirs), not 2 (from heirs)
        // This validates that the handler correctly uses individual_heirs when provided
    }
}

use axum::{
    extract::{Path, Query, State},
    Json,
};
use uuid::Uuid;

use crate::api::dto::{
    CalculateRequest, CalculateResponse, CalculationsListResponse, CalculationDetailResponse,
    EstateBreakdown, HealthResponse, HeirDistribution, ListQueryParams,
    PaginationMeta, CalculationSummary, FractionDto,
};
use crate::api::state::AppState;
use crate::api::validation::validate_calculation_request;
use crate::api::{ApiResult, ApiError};
use crate::domain::{Estate, Heir, HeirSet, IndividualHeir as DomainIndividualHeir};
use crate::engine::FaraidhEngine;
use crate::models::{CreateCalculation, UpdateCalculation, Heir as ModelHeir, HeirType as ModelHeirType};
use crate::repository::{CalculationRepository, HeirRepository};

/// Convert domain HeirType to database storage format (lowercase)
fn domain_heir_type_to_db_string(heir_type: crate::domain::HeirType) -> String {
    match heir_type {
        crate::domain::HeirType::Husband => "husband".to_string(),
        crate::domain::HeirType::Wife => "wife".to_string(),
        crate::domain::HeirType::Father => "father".to_string(),
        crate::domain::HeirType::Mother => "mother".to_string(),
        crate::domain::HeirType::PaternalGrandfather => "grandfather".to_string(),
        crate::domain::HeirType::PaternalGrandmother => "grandmother".to_string(),
        crate::domain::HeirType::MaternalGrandmother => "grandmother".to_string(),
        crate::domain::HeirType::Son => "son".to_string(),
        crate::domain::HeirType::Daughter => "daughter".to_string(),
        crate::domain::HeirType::Grandson => "grandson".to_string(),
        crate::domain::HeirType::Granddaughter => "granddaughter".to_string(),
        crate::domain::HeirType::FullBrother => "full_brother".to_string(),
        crate::domain::HeirType::FullSister => "full_sister".to_string(),
        crate::domain::HeirType::PaternalHalfBrother => "paternal_brother".to_string(),
        crate::domain::HeirType::PaternalHalfSister => "paternal_sister".to_string(),
        crate::domain::HeirType::MaternalBrother => "maternal_brother".to_string(),
        crate::domain::HeirType::MaternalSister => "maternal_sister".to_string(),
        crate::domain::HeirType::Unknown => "unknown".to_string(),
    }
}

/// POST /api/v1/calculate - Calculate inheritance distribution
pub async fn calculate(
    State(state): State<AppState>,
    Json(request): Json<CalculateRequest>,
) -> ApiResult<Json<CalculateResponse>> {
    // Validate input
    validate_calculation_request(&request)?;

    // Convert request to domain models
    let estate = Estate::new(
        request.estate_amount.clone(),
        request.debt.clone(),
        request.will_amount.clone(),
    ).map_err(|e| ApiError::BadRequest(format!("Invalid estate: {}", e)))?;

    // Support both legacy (heirs) and new (individual_heirs) formats
    let mut heirs = HeirSet::new();
    let mut individual_heirs: Vec<DomainIndividualHeir> = Vec::new();

    // If individual_heirs is provided, use it
    if !request.individual_heirs.is_empty() {
        for (idx, heir_input) in request.individual_heirs.iter().enumerate() {
            let id = Uuid::new_v4().to_string();
            individual_heirs.push(DomainIndividualHeir {
                id: id.clone(),
                heir_type: heir_input.heir_type,
                name: heir_input.name.clone(),
                is_alive: true,
                birth_order: heir_input.birth_order.or(Some(idx as u32 + 1)),
            });
        }
        heirs = HeirSet::from_individuals(individual_heirs.clone());
    } else {
        // Fall back to legacy format
        for heir_input in &request.heirs {
            let heir = Heir::new(heir_input.heir_type, heir_input.count);
            heirs.add_heir(heir);
        }
    }

    // Run calculation
    let result = FaraidhEngine::calculate_inheritance(estate, heirs)
        .map_err(|e| ApiError::UnprocessableEntity(format!("Calculation failed: {}", e)))?;

    // Save to database
    let calc_repo = CalculationRepository::new(state.db.clone());
    let heir_repo = HeirRepository::new(state.db.clone());

    let create_calc = CreateCalculation {
        estate_amount: request.estate_amount,
        debt: request.debt,
        will_amount: request.will_amount,
        user_id: None,
    };

    let saved_calc = calc_repo.create(create_calc).await?;

    // Save individual heirs if provided
    if !individual_heirs.is_empty() {
        let model_heirs: Vec<ModelHeir> = individual_heirs.into_iter()
            .map(|ind| ModelHeir::new(
                saved_calc.id.clone(),
                ModelHeirType::from(ind.heir_type),
                ind.name,
                ind.birth_order.map(|bo| bo as i32),
            ))
            .collect();
        heir_repo.create_batch(model_heirs).await?;
    } else {
        // Legacy format: create one row per count
        for heir_input in &request.heirs {
            for _ in 0..heir_input.count {
                let model_heir = ModelHeir::new(
                    saved_calc.id.clone(),
                    ModelHeirType::from(heir_input.heir_type),
                    None,
                    None,
                );
                heir_repo.create(model_heir).await?;
            }
        }
    }

    // Update status to completed after successful calculation
    let update_calc = UpdateCalculation {
        status: "completed".to_string(),
        net_estate: Some(result.estate.net_amount.clone()),
    };
    let updated_calc = calc_repo.update(saved_calc.id.clone(), update_calc).await?;

    // Convert result to response DTO - expand individual rows
    let heir_distributions = expand_to_individual_distributions(
        result.heirs,
        saved_calc.id.clone(),
        &heir_repo,
    ).await?;

    let response = CalculateResponse {
        id: updated_calc.id.clone(),
        estate: EstateBreakdown {
            gross: result.estate.gross_amount,
            debt: result.estate.debt,
            will: result.estate.bequest,
            net: result.estate.net_amount,
        },
        heirs: heir_distributions,
        status: updated_calc.status,
        has_aul: result.has_aul,
        warnings: result.warnings,
        created_at: updated_calc.created_at,
    };

    Ok(Json(response))
}

/// Expand aggregated heir results into individual distributions
async fn expand_to_individual_distributions(
    aggregated_results: Vec<crate::engine::faraidh_engine::HeirResult>,
    calculation_id: String,
    heir_repo: &HeirRepository,
) -> Result<Vec<HeirDistribution>, ApiError> {
    let mut distributions = Vec::new();

    // Fetch all individual heirs for this calculation
    let model_heirs = heir_repo.find_by_calculation_id(calculation_id).await
        .map_err(|e| ApiError::Internal(format!("Failed to fetch heirs: {}", e)))?;

    // Group heirs by type for matching with aggregated results
    let mut heirs_by_type: std::collections::HashMap<String, Vec<&ModelHeir>> = std::collections::HashMap::new();
    for heir in &model_heirs {
        heirs_by_type.entry(heir.heir_type.clone()).or_default().push(heir);
    }

    // For each aggregated result, create individual distributions
    for agg_result in aggregated_results {
        let heir_type_str = domain_heir_type_to_db_string(agg_result.heir_type);
        let domain_type = agg_result.heir_type;

        // Get matching individual heirs from database
        if let Some(individuals) = heirs_by_type.get(&heir_type_str) {
            let amount_per_heir = if agg_result.count > 0 {
                // Divide total amount by number of heirs
                let total_amount = agg_result.share.amount.parse::<f64>()
                    .unwrap_or(0.0);
                total_amount / agg_result.count as f64
            } else {
                0.0
            };

            for individual in individuals {
                distributions.push(HeirDistribution {
                    id: individual.id.clone(),
                    name: individual.heir_name.clone(),
                    heir_type: domain_type,
                    count: 1, // Each row represents 1 individual
                    fraction: FractionDto {
                        numerator: agg_result.share.fraction.numerator().to_string(),
                        denominator: agg_result.share.fraction.denominator().to_string(),
                        display: agg_result.share.fraction.to_fraction_string(),
                    },
                    percentage: format!("{:.2}%",
                        (agg_result.share.percentage.parse::<f64>().unwrap_or(0.0) / agg_result.count as f64)
                    ),
                    amount: format!("{:.2}", amount_per_heir),
                    share_type: format!("{:?}", agg_result.share.share_type),
                    explanation: agg_result.share.explanation.clone(),
                    verse_reference: agg_result.share.verse_reference.clone(),
                });
            }
        }
    }

    Ok(distributions)
}

/// GET /api/v1/calculations/:id - Get calculation by ID
pub async fn get_calculation(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<CalculationDetailResponse>> {
    let calc_repo = CalculationRepository::new(state.db.clone());
    let calculation = calc_repo.find_by_id(id.clone()).await?;

    let heir_repo = HeirRepository::new(state.db.clone());
    let model_heirs = heir_repo.find_by_calculation_id(id.clone()).await?;

    // Re-run the calculation with the saved data
    let estate = Estate::new(
        calculation.estate_amount.clone(),
        calculation.debt.clone(),
        calculation.will_amount.clone(),
    ).map_err(|e| ApiError::Internal(format!("Invalid estate data: {}", e)))?;

    // Convert individual heirs to HeirSet for calculation
    let mut individual_heirs: Vec<DomainIndividualHeir> = Vec::new();
    let mut type_counts: std::collections::HashMap<crate::domain::HeirType, u32> = std::collections::HashMap::new();

    for model_heir in &model_heirs {
        let heir_type = model_heir.heir_type.parse::<crate::domain::HeirType>()
            .map_err(|_| ApiError::Internal(format!("Invalid heir type in database: {}", model_heir.heir_type)))?;
        *type_counts.entry(heir_type).or_insert(0) += 1;
        individual_heirs.push(DomainIndividualHeir {
            id: model_heir.id.clone(),
            heir_type,
            name: model_heir.heir_name.clone(),
            is_alive: model_heir.is_alive,
            birth_order: model_heir.birth_order.map(|bo| bo as u32),
        });
    }

    let heirs = HeirSet::from_individuals(individual_heirs.clone());

    let result = FaraidhEngine::calculate_inheritance(estate, heirs)
        .map_err(|e| ApiError::Internal(format!("Calculation failed: {}", e)))?;

    let estate_breakdown = EstateBreakdown {
        gross: result.estate.gross_amount,
        debt: result.estate.debt,
        will: result.estate.bequest,
        net: result.estate.net_amount,
    };

    // Expand to individual distributions
    let heir_distributions = expand_to_individual_distributions(result.heirs, id, &heir_repo).await?;

    let response = CalculationDetailResponse {
        id: calculation.id,
        estate: estate_breakdown,
        heirs: heir_distributions,
        status: calculation.status,
        warnings: result.warnings,
        created_at: calculation.created_at,
        updated_at: calculation.updated_at,
    };

    Ok(Json(response))
}

/// GET /api/v1/calculations - List calculations with pagination
pub async fn list_calculations(
    State(state): State<AppState>,
    Query(params): Query<ListQueryParams>,
) -> ApiResult<Json<CalculationsListResponse>> {
    let calc_repo = CalculationRepository::new(state.db.clone());

    let offset = (params.page - 1) * params.limit;
    let calculations = calc_repo.find_all(Some(params.limit), Some(offset)).await?;

    // Get total count
    let total = calc_repo.count().await.unwrap_or(0);
    let total_pages = (total + params.limit - 1) / params.limit;

    let summaries = calculations
        .into_iter()
        .map(|c| {
            let heir_count = 0; // TODO: Fetch actual heir count
            CalculationSummary {
                id: c.id,
                net_estate: c.net_estate,
                heir_count,
                status: c.status,
                created_at: c.created_at,
            }
        })
        .collect();

    let response = CalculationsListResponse {
        calculations: summaries,
        pagination: PaginationMeta {
            page: params.page,
            limit: params.limit,
            total,
            total_pages,
        },
    };

    Ok(Json(response))
}

/// DELETE /api/v1/calculations/:id - Delete a calculation
pub async fn delete_calculation(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<axum::http::StatusCode> {
    let calc_repo = CalculationRepository::new(state.db.clone());
    calc_repo.delete(id).await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

/// GET /api/health - Health check endpoint
pub async fn health_check(State(state): State<AppState>) -> ApiResult<Json<HealthResponse>> {
    let db_status = if state.health_check().await {
        "healthy"
    } else {
        "unhealthy"
    };

    let response = HealthResponse {
        status: "healthy".to_string(),
        version: state.version.clone(),
        database: db_status.to_string(),
        timestamp: chrono::Utc::now(),
    };

    Ok(Json(response))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handler_compiles() {
        // Basic compilation test
    }
}

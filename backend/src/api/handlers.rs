use axum::{
    extract::{Path, Query, State},
    Json,
};

use crate::api::dto::{
    CalculateRequest, CalculateResponse, CalculationsListResponse, CalculationDetailResponse,
    EstateBreakdown, HealthResponse, HeirDistribution, ListQueryParams,
    PaginationMeta, CalculationSummary, FractionDto,
};
use crate::api::state::AppState;
use crate::api::validation::validate_calculation_request;
use crate::api::{ApiResult, ApiError};
use crate::domain::{Estate, Heir, HeirSet};
use crate::engine::FaraidhEngine;
use crate::models::{CreateCalculation, UpdateCalculation, Heir as ModelHeir, HeirType as ModelHeirType};
use crate::repository::{CalculationRepository, HeirRepository};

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

    let mut heirs = HeirSet::new();
    for heir_input in &request.heirs {
        let heir = Heir::new(heir_input.heir_type, heir_input.count);
        heirs.add_heir(heir);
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

    // Save heirs
    for heir_input in &request.heirs {
        let model_heir = ModelHeir::new(
            saved_calc.id.clone(),
            ModelHeirType::from(heir_input.heir_type),
            heir_input.count as i32,
        );
        heir_repo.create(model_heir).await?;
    }

    // Update status to completed after successful calculation
    let update_calc = UpdateCalculation {
        status: "completed".to_string(),
        net_estate: Some(result.estate.net_amount.clone()),
    };
    let updated_calc = calc_repo.update(saved_calc.id.clone(), update_calc).await?;

    // Convert result to response DTO
    let response = CalculateResponse {
        id: updated_calc.id.clone(),
        estate: EstateBreakdown {
            gross: result.estate.gross_amount,
            debt: result.estate.debt,
            will: result.estate.bequest,
            net: result.estate.net_amount,
        },
        heirs: result
            .heirs
            .into_iter()
            .map(|h| convert_heir_result(h))
            .collect(),
        status: updated_calc.status,
        has_aul: result.has_aul,
        warnings: result.warnings,
        created_at: updated_calc.created_at,
    };

    Ok(Json(response))
}

/// GET /api/v1/calculations/:id - Get calculation by ID
pub async fn get_calculation(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<CalculationDetailResponse>> {
    let calc_repo = CalculationRepository::new(state.db.clone());
    let calculation = calc_repo.find_by_id(id.clone()).await?;

    let heir_repo = HeirRepository::new(state.db.clone());
    let model_heirs = heir_repo.find_by_calculation_id(id).await?;

    // Re-run the calculation with the saved data
    let estate = Estate::new(
        calculation.estate_amount.clone(),
        calculation.debt.clone(),
        calculation.will_amount.clone(),
    ).map_err(|e| ApiError::Internal(format!("Invalid estate data: {}", e)))?;

    let mut heirs = HeirSet::new();
    for model_heir in model_heirs {
        let heir_type = model_heir.heir_type.parse::<crate::domain::HeirType>()
            .map_err(|_| ApiError::Internal(format!("Invalid heir type in database: {}", model_heir.heir_type)))?;
        let count: u32 = model_heir.count.try_into()
            .map_err(|_| ApiError::Internal(format!("Invalid heir count: {}", model_heir.count)))?;
        let heir = Heir::new(heir_type, count);
        heirs.add_heir(heir);
    }

    let result = FaraidhEngine::calculate_inheritance(estate, heirs)
        .map_err(|e| ApiError::Internal(format!("Calculation failed: {}", e)))?;

    let estate_breakdown = EstateBreakdown {
        gross: result.estate.gross_amount,
        debt: result.estate.debt,
        will: result.estate.bequest,
        net: result.estate.net_amount,
    };

    let heir_distributions: Vec<HeirDistribution> = result
        .heirs
        .into_iter()
        .map(|h| convert_heir_result(h))
        .collect();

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

/// Convert engine HeirResult to API HeirDistribution
fn convert_heir_result(heir_result: crate::engine::faraidh_engine::HeirResult) -> HeirDistribution {
    let fraction = &heir_result.share.fraction;

    HeirDistribution {
        heir_type: heir_result.heir_type,
        count: heir_result.count,
        fraction: FractionDto {
            numerator: fraction.numerator().to_string(),
            denominator: fraction.denominator().to_string(),
            display: fraction.to_fraction_string(),
        },
        percentage: heir_result.share.percentage.clone(),
        amount: heir_result.share.amount.clone(),
        share_type: format!("{:?}", heir_result.share.share_type),
        explanation: heir_result.share.explanation.clone(),
        verse_reference: heir_result.share.verse_reference.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_heir_result() {
        // This would require setting up a proper HeirResult
        // For now, we'll skip actual tests
    }
}

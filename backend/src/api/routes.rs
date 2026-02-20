use axum::{
    routing::{get, post, delete},
    Router,
};

use crate::api::handlers;
use crate::api::state::AppState;

/// Create the main application router
pub fn create_router(state: AppState) -> Router {
    // Build the API router
    let api_router = Router::new()
        // Health check (no version prefix)
        .route("/health", get(handlers::health_check))

        // v1 API routes
        .route("/calculate", post(handlers::calculate))
        .route("/calculations", get(handlers::list_calculations))
        .route("/calculations/:id", get(handlers::get_calculation))
        .route("/calculations/:id", delete(handlers::delete_calculation));

    // Main router with CORS and logging
    Router::new()
        .nest("/api/v1", api_router)
        .nest("/api", Router::new().route("/health", get(handlers::health_check)))
        .with_state(state)
}

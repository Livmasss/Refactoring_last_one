use axum::{extract::State, Json};
use chrono::Utc;
use serde_json::json;

use crate::domain::Health;
use crate::middleware::response::{ApiResponse, SuccessResponse};
use crate::middleware::state::AppState;

pub async fn health_handler(
    State(state): State<AppState>,
) -> Json<ApiResponse<Health>> {
    let health = Health {
        status: "operational".to_string(),
        now: Utc::now(),
        database: "connected".to_string(),
    };

    Json(state.success_response(SuccessResponse::new(health)))
}

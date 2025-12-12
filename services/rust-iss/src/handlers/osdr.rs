use axum::{extract::State, Json};

use crate::middleware::response::{ApiResponse, SuccessResponse};
use crate::middleware::state::AppState;
use crate::domain::Error;

pub async fn osdr_sync_handler(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, Error> {
    let written = state.services.osdr.sync_datasets().await?;

    Ok(Json(state.success_response(SuccessResponse::new(
        serde_json::json!({"written": written})
    ))))
}

pub async fn osdr_list_handler(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, Error> {
    let limit = state.config.osdr_list_limit;
    let items = state.services.osdr.list(limit, 0).await?;

    Ok(Json(state.success_response(SuccessResponse::new(
        serde_json::json!({
            "items": items,
            "count": items.len(),
        })
    ))))
}

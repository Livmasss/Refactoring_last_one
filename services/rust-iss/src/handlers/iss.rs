use axum::{extract::State, Json};

use crate::middleware::response::{ApiResponse, SuccessResponse};
use crate::middleware::state::AppState;
use crate::domain::Error;

pub async fn iss_last_handler(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, Error> {
    let record = state.services.iss.get_latest().await?;
    let data = record
        .map(|r| serde_json::json!({
            "id": r.id,
            "fetched_at": r.fetched_at,
            "source_url": r.source_url,
            "payload": r.payload,
        }))
        .unwrap_or_else(|| serde_json::json!({"message": "no data"}));

    Ok(Json(state.success_response(SuccessResponse::new(data))))
}

pub async fn iss_fetch_handler(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, Error> {
    let record = state.services.iss.sync_latest().await?;
    let data = serde_json::json!({
        "id": record.id,
        "fetched_at": record.fetched_at,
        "source_url": record.source_url,
        "payload": record.payload,
    });

    Ok(Json(state.success_response(SuccessResponse::new(data))))
}

pub async fn iss_trend_handler(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, Error> {
    let trend = state.services.iss.compute_trend().await?;
    
    Ok(Json(state.success_response(SuccessResponse::new(
        serde_json::to_value(trend).unwrap()
    ))))
}

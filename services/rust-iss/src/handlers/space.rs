use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use std::collections::HashMap;

use crate::middleware::response::{ApiResponse, SuccessResponse};
use crate::middleware::state::AppState;
use crate::domain::Error;

#[derive(Deserialize)]
pub struct RefreshQuery {
    src: Option<String>,
}

pub async fn space_latest_handler(
    Path(source): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, Error> {
    let entry = state.services.cache.get_latest(&source).await?;
    
    let data = entry
        .map(|e| serde_json::json!({
            "source": e.source,
            "fetched_at": e.fetched_at,
            "payload": e.payload,
        }))
        .unwrap_or_else(|| serde_json::json!({"source": source, "message": "no data"}));

    Ok(Json(state.success_response(SuccessResponse::new(data))))
}

pub async fn space_refresh_handler(
    Query(params): Query<RefreshQuery>,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, Error> {
    let list = params.src.unwrap_or_else(|| "apod,neo,flr,cme,spacex".to_string());
    let mut done = Vec::new();

    for src in list.split(',').map(|x| x.trim().to_lowercase()) {
        match src.as_str() {
            "apod" => {
                let _ = state.services.cache.refresh_apod().await;
                done.push("apod");
            }
            "neo" => {
                let _ = state.services.cache.refresh_neo().await;
                done.push("neo");
            }
            "flr" => {
                let _ = state.services.cache.refresh_flr().await;
                done.push("flr");
            }
            "cme" => {
                let _ = state.services.cache.refresh_cme().await;
                done.push("cme");
            }
            "spacex" => {
                let _ = state.services.cache.refresh_spacex().await;
                done.push("spacex");
            }
            _ => {}
        }
    }

    Ok(Json(state.success_response(SuccessResponse::new(
        serde_json::json!({"refreshed": done})
    ))))
}

pub async fn space_summary_handler(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<serde_json::Value>>, Error> {
    let summary = state.services.cache.get_summary().await?;
    Ok(Json(state.success_response(SuccessResponse::new(summary))))
}

use axum::{
    extract::DefaultBodyLimit,
    middleware::Next,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use http::Request;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use uuid::Uuid;

use crate::handlers;
use crate::middleware::state::AppState;

pub fn create_router(state: AppState) -> Router {
    let app = Router::new()
        // Health
        .route("/health", get(handlers::health::health_handler))
        // ISS
        .route("/last", get(handlers::iss::iss_last_handler))
        .route("/fetch", get(handlers::iss::iss_fetch_handler))
        .route("/iss/trend", get(handlers::iss::iss_trend_handler))
        // OSDR
        .route("/osdr/sync", get(handlers::osdr::osdr_sync_handler))
        .route("/osdr/list", get(handlers::osdr::osdr_list_handler))
        // Space Cache
        .route("/space/:src/latest", get(handlers::space::space_latest_handler))
        .route("/space/refresh", get(handlers::space::space_refresh_handler))
        .route("/space/summary", get(handlers::space::space_summary_handler))
        .with_state(state)
        .layer(CorsLayer::permissive())
        .layer(DefaultBodyLimit::max(100 * 1024 * 1024))
        .layer(axum::middleware::from_fn(trace_id_middleware));

    app
}

async fn trace_id_middleware<B>(
    req: Request<B>,
    next: Next,
) -> impl IntoResponse {
    let trace_id = req
        .headers()
        .get("x-trace-id")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    next.run(req).await
}

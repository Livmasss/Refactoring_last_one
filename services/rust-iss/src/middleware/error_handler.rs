use axum::{
    body::Body,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use uuid::Uuid;

use crate::domain::Error;
use crate::middleware::response::ApiResponse;

pub fn error_to_response(err: Error) -> (StatusCode, Json<serde_json::Value>) {
    let trace_id = Uuid::new_v4().to_string();
    let code = err.code();
    let message = err.message();

    let response = json!({
        "ok": false,
        "error": {
            "code": code,
            "message": message,
        },
        "trace_id": trace_id,
    });

    (StatusCode::OK, Json(response))
}

pub fn handle_error(err: Error) -> Response {
    let (status, json) = error_to_response(err);
    (status, json).into_response()
}

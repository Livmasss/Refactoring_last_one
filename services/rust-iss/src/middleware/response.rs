use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize, Clone)]
pub struct ApiResponse<T: Serialize> {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorInfo>,
    pub trace_id: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct ErrorInfo {
    pub code: String,
    pub message: String,
}

pub struct SuccessResponse<T: Serialize> {
    data: T,
}

impl<T: Serialize> SuccessResponse<T> {
    pub fn new(data: T) -> Self {
        SuccessResponse { data }
    }

    pub fn into_api_response(self, trace_id: String) -> ApiResponse<T> {
        ApiResponse {
            ok: true,
            data: Some(self.data),
            error: None,
            trace_id,
        }
    }
}

pub struct ErrorResponse {
    code: String,
    message: String,
}

impl ErrorResponse {
    pub fn new(code: String, message: String) -> Self {
        ErrorResponse { code, message }
    }

    pub fn into_api_response<T: Serialize>(self, trace_id: String) -> ApiResponse<T> {
        ApiResponse {
            ok: false,
            data: None,
            error: Some(ErrorInfo {
                code: self.code,
                message: self.message,
            }),
            trace_id,
        }
    }
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T, trace_id: String) -> Self {
        ApiResponse {
            ok: true,
            data: Some(data),
            error: None,
            trace_id,
        }
    }

    pub fn error(code: String, message: String, trace_id: String) -> Self {
        ApiResponse {
            ok: false,
            data: None,
            error: Some(ErrorInfo { code, message }),
            trace_id,
        }
    }
}

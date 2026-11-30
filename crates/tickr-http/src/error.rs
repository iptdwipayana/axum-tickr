use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use tickr_app::AppError;

use crate::response::{ApiErrorResponse, ApiMetaResponse, ApiResponse, ApiStatus};

#[derive(Debug)]
pub struct ApiError {
    code: StatusCode,
    response: ApiResponse,
}

impl From<AppError> for ApiError {
    fn from(e: AppError) -> Self {
        match e {
            AppError::Probe(tickr_domain::ProbeError::Unavailable { code, reason, .. }) => Self {
                code: StatusCode::SERVICE_UNAVAILABLE,
                response: ApiResponse {
                    status: ApiStatus::NotHealthy,
                    error: Some(ApiErrorResponse { code, reason }),
                    meta: Some(ApiMetaResponse {
                        request_id: None,
                        trace_id: None,
                    }),
                },
            },
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.code, Json(self.response)).into_response()
    }
}

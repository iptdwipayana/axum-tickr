pub type Result =
    std::result::Result<(axum::http::StatusCode, axum::Json<ApiResponse>), crate::error::ApiError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApiStatus {
    Healthy,
    NotHealthy,
    Ok,
    NotOk,
}

#[derive(Debug, serde::Serialize)]
pub struct ApiResponse {
    pub status: ApiStatus,
    pub error: Option<ApiErrorResponse>,
    pub meta: Option<ApiMetaResponse>,
}

#[derive(Debug, serde::Serialize)]
pub struct ApiErrorResponse {
    pub code: String,
    pub reason: String,
}

#[derive(Debug, serde::Serialize)]
pub struct ApiMetaResponse {
    pub request_id: Option<String>,
    pub trace_id: Option<String>,
}

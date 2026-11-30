use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::response::ApiResponse;

pub async fn liveness(State(state): State<crate::State>) -> crate::response::Result {
    state.probe_service.check_liveness().await?;
    Ok((
        StatusCode::OK,
        Json(ApiResponse {
            status: crate::response::ApiStatus::Ok,
            error: None,
            meta: None,
        }),
    ))
}

pub async fn healthiness(State(state): State<crate::State>) -> crate::response::Result {
    state.probe_service.check_healthiness().await?;
    Ok((
        StatusCode::OK,
        Json(ApiResponse {
            status: crate::response::ApiStatus::Healthy,
            error: None,
            meta: None,
        }),
    ))
}

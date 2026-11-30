pub async fn liveness() -> (axum::http::StatusCode, String) {
    (axum::http::StatusCode::OK, "OK".into())
}

pub async fn healthiness() -> (axum::http::StatusCode, String) {
    (axum::http::StatusCode::OK, "OK".into())
}

use std::{error::Error, time::Duration};

#[derive(Debug)]
pub struct TimeoutOptions {
    pub request_timeout: Duration,
}

pub fn build(
    options: &TimeoutOptions,
) -> Result<tower_http::timeout::TimeoutLayer, Box<dyn Error>> {
    Ok(tower_http::timeout::TimeoutLayer::with_status_code(
        axum::http::StatusCode::REQUEST_TIMEOUT,
        options.request_timeout,
    ))
}

use std::{error::Error, fmt};

use axum::http::{HeaderName, HeaderValue, Method};

#[derive(Debug)]
pub struct CorsOptions {
    pub enabled: bool,
    pub allow_credentials: bool,
    pub allowed_origins: Vec<String>,
    pub allowed_methods: Vec<String>,
    pub allowed_headers: Vec<String>,
    pub exposed_headers: Vec<String>,
    pub max_age: std::time::Duration,
}

impl CorsOptions {
    fn allowed_origins(&self) -> Result<Vec<HeaderValue>, CorsOptionsError> {
        if self.allowed_origins.contains(&"*".to_owned()) && self.allow_credentials {
            return Err(CorsOptionsError(
                "invalid CORS origin: wildcard cannot be used with credentials".into(),
            ));
        }
        self.allowed_origins
            .iter()
            .map(|origin| {
                origin
                    .parse::<HeaderValue>()
                    .map_err(|e| CorsOptionsError(format!("invalid CORS origin `{origin}`: {e}")))
            })
            .collect::<Result<Vec<_>, _>>()
    }

    fn allowed_methods(&self) -> Result<Vec<Method>, CorsOptionsError> {
        self.allowed_methods
            .iter()
            .map(|method| {
                Method::from_bytes(method.as_bytes())
                    .map_err(|e| CorsOptionsError(format!("invalid CORS method `{method}`: {e}")))
            })
            .collect::<Result<Vec<_>, _>>()
    }

    fn allowed_headers(&self) -> Result<Vec<HeaderName>, CorsOptionsError> {
        self.allowed_headers
            .iter()
            .map(|header| {
                header
                    .parse::<HeaderName>()
                    .map_err(|e| CorsOptionsError(format!("invalid CORS header `{header}`: {e}")))
            })
            .collect::<Result<Vec<_>, _>>()
    }

    fn exposed_headers(&self) -> Result<Vec<HeaderName>, CorsOptionsError> {
        self.exposed_headers
            .iter()
            .map(|header| {
                header
                    .parse::<HeaderName>()
                    .map_err(|e| CorsOptionsError(format!("invalid CORS header `{header}`: {e}")))
            })
            .collect::<Result<Vec<_>, _>>()
    }
}

#[derive(Debug)]
pub struct CorsOptionsError(String);

impl fmt::Display for CorsOptionsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for CorsOptionsError {}

pub fn build(options: &CorsOptions) -> Result<tower_http::cors::CorsLayer, CorsOptionsError> {
    let mut cors = tower_http::cors::CorsLayer::new()
        .allow_credentials(options.allow_credentials)
        .allow_methods(options.allowed_methods()?)
        .allow_headers(options.allowed_headers()?)
        .expose_headers(options.exposed_headers()?)
        .max_age(options.max_age);
    cors = if options.allowed_origins.iter().any(|origin| origin == "*") {
        cors.allow_origin(tower_http::cors::Any)
    } else {
        cors.allow_origin(options.allowed_origins()?)
    };
    Ok(cors)
}

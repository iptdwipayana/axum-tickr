mod handler;

pub fn router() -> axum::Router<crate::State> {
    axum::Router::new()
        .route("/livez", axum::routing::get(handler::liveness))
        .route("/healthz", axum::routing::get(handler::healthiness))
}

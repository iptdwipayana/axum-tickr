mod health;

pub fn router() -> axum::Router<crate::State> {
    axum::Router::new().nest("/api/v1", health::router())
}

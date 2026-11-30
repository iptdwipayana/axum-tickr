mod health;

pub fn router(state: crate::State) -> axum::Router {
    axum::Router::new()
        .nest("/api/v1", health::router())
        .with_state(state)
}

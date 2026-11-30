mod error;
mod middlewares;
mod response;
mod routes;
mod state;

use std::convert::Infallible;
use std::future::Future;
use std::io::Result;

use axum::{Router, response::IntoResponse, routing::Route};
use tokio::net::TcpListener;
use tower::{Layer, Service};

pub use middlewares::cors;
pub use middlewares::limit;
pub use middlewares::timeout;
pub use middlewares::trace;
pub use state::State;

pub fn router<L>(state: State, middlewares: L) -> Router
where
    L: Layer<Route> + Clone + Send + Sync + 'static,
    L::Service: Service<axum::extract::Request> + Clone + Send + Sync + 'static,
    <L::Service as Service<axum::extract::Request>>::Response: IntoResponse + 'static,
    <L::Service as Service<axum::extract::Request>>::Error: Into<Infallible> + 'static,
    <L::Service as Service<axum::extract::Request>>::Future: Send + 'static,
{
    routes::router().layer(middlewares).with_state(state)
}

pub async fn serve(
    listener: TcpListener,
    router: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<()> {
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown)
        .await
}

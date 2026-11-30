mod error;
mod middlewares;
mod response;
mod routes;
mod state;

use std::future::Future;
use std::io::Result;

use tokio::net::TcpListener;

pub use state::State;

pub async fn serve(
    listener: TcpListener,
    state: State,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<()> {
    axum::serve(listener, routes::router(state))
        .with_graceful_shutdown(shutdown)
        .await
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let environment = tickr::environment::load()?;
    let config = tickr::config::load(environment)?;

    tickr::telemetry::init(&config.log)?;
    let span = tracing::info_span!("startup", env = %environment);
    let _ = span.enter();
    tracing::info!("environment loaded");
    tracing::info!("config loaded");
    tracing::info!("telemetry initiated");

    let listener = tokio::net::TcpListener::bind(&config.app.addr()).await?;
    tracing::info!(addr = %listener.local_addr()?, "tcp is listening");

    tickr_http::serve(
        listener,
        tickr::wire::build_state().await?,
        tickr::shutdown::signal(),
    )
    .await?;

    Ok(())
}

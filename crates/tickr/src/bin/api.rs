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

    let router = tickr_http::router(
        tickr::wire::build_state(&config).await?,
        tower::ServiceBuilder::new()
            .layer(tickr_http::trace::build()?)
            .layer(tickr_http::cors::build(&tickr_http::cors::CorsOptions {
                enabled: config.http.cors.enabled,
                allow_credentials: config.http.cors.allow_credentials,
                allowed_origins: config.http.cors.allowed_origins,
                allowed_methods: config.http.cors.allowed_methods,
                allowed_headers: config.http.cors.allowed_headers,
                exposed_headers: config.http.cors.exposed_headers,
                max_age: std::time::Duration::from_secs(config.http.cors.max_age_secs),
            })?)
            .layer(tickr_http::limit::build(
                &tickr_http::limit::LimitOptions {
                    max_body_bytes: config.http.max_body_bytes,
                },
            )?)
            .layer(tickr_http::timeout::build(
                &tickr_http::timeout::TimeoutOptions {
                    request_timeout: std::time::Duration::from_secs(
                        config.http.request_timeout_secs,
                    ),
                },
            )?),
    );
    tracing::info!("router initiated");

    tickr_http::serve(listener, router, tickr::shutdown::signal()).await?;
    Ok(())
}

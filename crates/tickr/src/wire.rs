use std::{error::Error, sync::Arc, time::Duration};

use tickr_app::ProbeService;
use tickr_db::Pool;

pub async fn build_state(
    config: &crate::config::Config,
) -> Result<tickr_http::State, Box<dyn Error>> {
    Ok(tickr_http::State {
        probe_service: Arc::new(ProbeService::new(
            Box::new(tickr_app::probe::AppLivenessProbe::new()),
            vec![Box::new(tickr_db::probe::DbHealthinessProbe::new(
                build_db(&config.database).await?,
            ))],
        )),
    })
}

pub async fn build_db(config: &crate::config::DatabaseConfig) -> Result<Pool, tickr_db::DbError> {
    let pool = tickr_db::connect(
        &config.url(),
        config.min_connections,
        config.max_connections,
        Duration::from_secs(config.acquire_timeout_secs),
        Duration::from_secs(config.idle_timeout_secs),
        Duration::from_secs(config.max_lifetime_secs),
    )
    .await?;
    tracing::info!("database connected");

    if config.migrates_on_startup {
        tickr_db::migrate(&pool).await?;
        tracing::info!("database migrated");
    }

    Ok(pool)
}

mod app;
mod database;
mod http;
mod log;

use config::{Config as Cfg, Environment, File};

pub use app::AppConfig;
pub use database::DatabaseConfig;
pub use http::{HttpConfig, HttpCorsConfig, HttpHeaderConfig, HttpTraceConfig};
pub use log::LogConfig;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub app: AppConfig,
    pub database: DatabaseConfig,
    pub http: HttpConfig,
    pub log: LogConfig,
}

#[allow(clippy::disallowed_methods)]
pub fn load() -> Result<Config, config::ConfigError> {
    dotenvy::dotenv().ok();

    let env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_owned());
    Cfg::builder()
        .add_source(File::with_name("config/base"))
        .add_source(File::with_name(&format!("config/{env}")).required(false))
        .add_source(File::with_name("config/local").required(false))
        .add_source(Environment::with_prefix("APP").separator("__"))
        .build()?
        .try_deserialize()
}

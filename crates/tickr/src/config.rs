mod error;

pub mod app;
pub mod database;
pub mod http;
pub mod log;

use config::{Environment, File};

pub use app::AppConfig;
pub use database::DatabaseConfig;
pub use http::HttpConfig;
pub use log::LogConfig;

pub use crate::config::error::ConfigError;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub app: AppConfig,
    pub database: DatabaseConfig,
    pub http: HttpConfig,
    pub log: LogConfig,
}

#[allow(clippy::disallowed_methods)]
pub fn load(environment: crate::environment::Environment) -> Result<Config, ConfigError> {
    let env = match environment {
        crate::environment::Environment::Development => "development",
        crate::environment::Environment::Production => "production",
        crate::environment::Environment::Test => "test",
    };
    let config = ::config::Config::builder()
        .add_source(File::with_name("config/base"))
        .add_source(File::with_name(&format!("config/{env}")).required(false))
        .add_source(File::with_name("config/local").required(false))
        .add_source(Environment::with_prefix("APP").separator("__"))
        .build()?
        .try_deserialize()?;
    Ok(config)
}

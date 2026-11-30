mod error;

use std::fmt;

pub use error::EnvironmentError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    Development,
    Production,
    Test,
}

impl fmt::Display for Environment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Development => f.write_str("development"),
            Self::Production => f.write_str("production"),
            Self::Test => f.write_str("test"),
        }
    }
}

#[allow(clippy::disallowed_methods)]
pub fn load() -> Result<Environment, EnvironmentError> {
    let _ = dotenvy::dotenv();
    let environment = match std::env::var("APP_ENV")
        .unwrap_or_else(|_| "development".to_owned())
        .to_lowercase()
        .as_str()
    {
        "development" | "dev" => Environment::Development,
        "production" | "prod" => Environment::Production,
        "test" => Environment::Test,
        other => {
            return Err(EnvironmentError::UnknownEnvironmentMode(other.into()));
        }
    };
    let environment_filename = match environment {
        Environment::Development => ".env.development",
        Environment::Production => ".env.production",
        Environment::Test => ".env.test",
    };
    dotenvy::from_filename(environment_filename)?;

    Ok(environment)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    Development,
    Production,
    Test,
}

#[allow(clippy::disallowed_methods)]
pub fn load() -> Result<Environment, dotenvy::Error> {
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
            return Err(dotenvy::Error::LineParse(
                format!("unknown application environment: {other}"),
                0,
            ));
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

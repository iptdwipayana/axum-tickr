use secrecy::{ExposeSecret, SecretString};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scheme {
    Pg,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatabaseConfig {
    pub scheme: Scheme,
    pub host: String,
    pub port: u16,
    pub user: SecretString,
    pub password: SecretString,
    pub db: SecretString,
    pub min_connections: u32,
    pub max_connections: u32,
    pub acquire_timeout_secs: u64,
    pub idle_timeout_secs: u64,
    pub max_lifetime_secs: u64,
    pub migrates_on_startup: bool,
}

impl DatabaseConfig {
    #[must_use]
    pub fn scheme(&self) -> String {
        match self.scheme {
            Scheme::Pg => "postgres".into(),
        }
    }

    #[must_use]
    pub fn url(&self) -> String {
        let scheme = self.scheme();
        let user = self.user.expose_secret();
        let password = self.password.expose_secret();
        let db = self.db.expose_secret();

        format!(
            "{}://{}:{}@{}:{}/{}",
            scheme, user, password, self.host, self.port, db
        )
    }
}

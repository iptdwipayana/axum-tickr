use std::{error::Error, fmt};

#[derive(Debug)]
pub enum EnvironmentError {
    UnknownEnvironmentMode(String),
    Load(dotenvy::Error),
}

impl From<dotenvy::Error> for EnvironmentError {
    fn from(e: dotenvy::Error) -> Self {
        Self::Load(e)
    }
}

impl fmt::Display for EnvironmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownEnvironmentMode(mode) => {
                write!(f, "unknown application environment mode: {mode}")
            }
            Self::Load(e) => write!(f, "failed to load environment: {e}"),
        }
    }
}

impl Error for EnvironmentError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::UnknownEnvironmentMode(_) => None,
            Self::Load(e) => Some(e),
        }
    }
}

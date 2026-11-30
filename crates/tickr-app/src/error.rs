use std::{error::Error, fmt};

use tickr_domain::ProbeError;

#[derive(Debug)]
pub enum AppError {
    Probe(ProbeError),
}

impl From<ProbeError> for AppError {
    fn from(e: ProbeError) -> Self {
        Self::Probe(e)
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Probe(e) => e.fmt(f),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Probe(e) => Some(e),
        }
    }
}

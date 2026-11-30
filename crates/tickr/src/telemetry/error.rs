use std::{error::Error, fmt};

#[derive(Debug)]
pub enum TelemetryError {
    Init(Box<dyn Error + Send + Sync>),
}

impl From<Box<dyn Error + Send + Sync>> for TelemetryError {
    fn from(e: Box<dyn Error + Send + Sync>) -> Self {
        Self::Init(e)
    }
}

impl fmt::Display for TelemetryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Init(e) => write!(f, "telemetry initialization failed: {e}"),
        }
    }
}

impl Error for TelemetryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Init(e) => Some(e.as_ref()),
        }
    }
}

use std::{error::Error, fmt};

#[derive(Debug)]
pub enum ProbeError {
    Unavailable {
        code: String,
        reason: String,
        source: Box<dyn Error + Send + Sync + 'static>,
    },
}

impl ProbeError {
    #[must_use]
    pub fn unavailable(
        code: impl Into<String>,
        reason: impl Into<String>,
        source: impl Error + Send + Sync + 'static,
    ) -> Self {
        Self::Unavailable {
            code: code.into(),
            reason: reason.into(),
            source: Box::new(source),
        }
    }
}

impl fmt::Display for ProbeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable { reason, .. } => f.write_str(reason),
        }
    }
}

impl Error for ProbeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Unavailable { source, .. } => Some(source.as_ref()),
        }
    }
}

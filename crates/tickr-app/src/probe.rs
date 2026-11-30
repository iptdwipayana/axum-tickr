mod service;

pub use service::ProbeService;

pub struct AppLivenessProbe;

impl AppLivenessProbe {
    #[must_use]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl tickr_domain::LivenessProbe for AppLivenessProbe {
    async fn check(&self) -> Result<(), tickr_domain::ProbeError> {
        Ok(())
    }
}

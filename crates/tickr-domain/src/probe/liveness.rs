use crate::error::ProbeError;

#[async_trait::async_trait]
pub trait LivenessProbe: Send + Sync {
    async fn check(&self) -> Result<(), ProbeError>;
}

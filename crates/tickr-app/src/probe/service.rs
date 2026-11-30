use tickr_domain::{HealthinessProbe, LivenessProbe};

pub struct ProbeService {
    liveness: Box<dyn LivenessProbe>,
    healthiness: Vec<Box<dyn HealthinessProbe>>,
}

impl ProbeService {
    #[must_use]
    pub fn new(
        liveness: Box<dyn LivenessProbe>,
        healthiness: Vec<Box<dyn HealthinessProbe>>,
    ) -> Self {
        Self {
            liveness,
            healthiness,
        }
    }

    pub async fn check_liveness(&self) -> Result<(), crate::error::AppError> {
        self.liveness.check().await?;
        Ok(())
    }

    pub async fn check_healthiness(&self) -> Result<(), crate::error::AppError> {
        for probe in &self.healthiness {
            probe.check().await?;
        }
        Ok(())
    }
}

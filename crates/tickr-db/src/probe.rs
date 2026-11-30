use crate::pool::Pool;

pub struct DbHealthinessProbe {
    pool: Pool,
}

impl DbHealthinessProbe {
    #[must_use]
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

#[async_trait::async_trait]
impl tickr_domain::HealthinessProbe for DbHealthinessProbe {
    async fn check(&self) -> Result<(), tickr_domain::ProbeError> {
        self.pool.acquire().await.map_err(|e| {
            tickr_domain::ProbeError::unavailable(
                "DATABASE_UNAVAILABLE",
                "database is unavailable",
                e,
            )
        })?;
        Ok(())
    }
}

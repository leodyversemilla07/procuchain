use laravel::cache;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::json;

use crate::services::{integrity_repairs, integrity_verification, multichain::MultiChain};

#[derive(Queueable)]
pub struct RunIntegrityVerification {
    pub cache_key: String,
    pub active_key: String,
    pub run_id: String,
    pub actor_name: String,
    pub auto_repair: bool,
}

#[job(name = "integrity.verify", tries = 1, timeout = 30.minutes())]
impl RunIntegrityVerification {
    pub async fn handle(self, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        cache::put(&self.cache_key, json!({ "status": "running" }), 1.hour()).await?;

        let result = integrity_verification::verify_all(&multichain, &self.run_id, "manual").await?;
        let repairs = if self.auto_repair {
            integrity_repairs::restore_run(&self.run_id, &self.actor_name, &multichain).await?
        } else {
            integrity_repairs::RepairCounts::default()
        };
        let result = json!({
            "run_id": self.run_id,
            "verified": result.verified,
            "violations": result.violations,
            "restored": repairs.restored,
            "failed": repairs.failed,
        });

        cache::put(
            &self.cache_key,
            json!({ "status": "completed", "result": result }),
            1.hour(),
        )
        .await?;
        cache::forget(&self.active_key).await?;

        Ok(())
    }

    pub async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        cache::put(
            &self.cache_key,
            json!({
                "status": "failed",
                "run_id": self.run_id,
                "error": "Verification failed. Please try again or contact support.",
            }),
            1.hour(),
        )
        .await?;
        cache::forget(&self.active_key).await?;
        Ok(())
    }
}

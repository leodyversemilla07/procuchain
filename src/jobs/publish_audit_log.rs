use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::{Value, json};

use crate::models::AuditLog;
use crate::services::multichain::MultiChain;

#[derive(Queueable)]
pub struct PublishAuditLog {
    pub audit_log_id: i64,
    pub payload: Value,
    pub data_hash: String,
}

#[job(
    name = "audit-logs.publish",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl PublishAuditLog {
    pub async fn handle(self, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        let txid = multichain
            .publish(
                "audit.trail",
                &self.audit_log_id.to_string(),
                json!({"json": self.payload}),
            )
            .await?;
        let mut entry = AuditLog::query().find_or_fail(self.audit_log_id).await?;
        update!(entry {
            txid: Some(txid),
            data_hash: Some(self.data_hash),
            blockchain_synced_at: Some(laravel::now()),
        })
        .await?;
        Ok(())
    }

    pub async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        tracing::error!(audit_log_id = self.audit_log_id, %error, "Failed to publish audit log to MultiChain");
        Ok(())
    }
}

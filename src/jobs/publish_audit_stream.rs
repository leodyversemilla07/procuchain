use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::models::{DocumentViewLog, ProcurementWorkflowConfig, StageDocumentConfig, UserLoginLog};
use crate::services::multichain::MultiChain;

/// The row an audit stream entry belongs to, so the transaction can be recorded on it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum StreamTarget {
    DocumentView(i64),
    WorkflowConfig(i64),
    StageDocumentConfig(i64),
    LoginSession(i64),
}

#[derive(Queueable)]
pub struct PublishAuditStream {
    pub stream: String,
    pub key: String,
    pub payload: Value,
    pub data_hash: String,
    pub target: StreamTarget,
}

#[job(
    name = "audit-streams.publish",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl PublishAuditStream {
    pub async fn handle(self, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        let txid = multichain
            .publish(&self.stream, &self.key, json!({"json": self.payload}))
            .await?;
        let data_hash = self.data_hash;

        match self.target {
            StreamTarget::DocumentView(id) => {
                let mut row = DocumentViewLog::query().find_or_fail(id).await?;
                update!(row {
                    txid: Some(txid),
                    data_hash: Some(data_hash),
                    blockchain_synced_at: Some(laravel::now()),
                })
                .await?;
            }
            StreamTarget::WorkflowConfig(id) => {
                let mut row = ProcurementWorkflowConfig::query().find_or_fail(id).await?;
                update!(row {
                    txid: Some(txid),
                    data_hash: Some(data_hash),
                    blockchain_synced_at: Some(laravel::now()),
                })
                .await?;
            }
            StreamTarget::StageDocumentConfig(id) => {
                let mut row = StageDocumentConfig::query().find_or_fail(id).await?;
                update!(row {
                    txid: Some(txid),
                    data_hash: Some(data_hash),
                    blockchain_synced_at: Some(laravel::now()),
                })
                .await?;
            }
            StreamTarget::LoginSession(id) => {
                let mut row = UserLoginLog::query().find_or_fail(id).await?;
                update!(row {
                    txid: Some(txid),
                    data_hash: Some(data_hash),
                    blockchain_synced_at: Some(laravel::now()),
                })
                .await?;
            }
        }

        Ok(())
    }

    pub async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        tracing::error!(
            stream = %self.stream,
            key = %self.key,
            %error,
            "Failed to publish audit stream entry to MultiChain"
        );
        Ok(())
    }
}

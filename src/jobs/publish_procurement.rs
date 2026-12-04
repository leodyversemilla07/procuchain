use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Attempt, Queueable, job};
use serde_json::json;

use crate::models::{Procurement, ProcurementStage};
use crate::services::{blockchain_jobs, multichain::MultiChain, notifications};

#[derive(Queueable)]
pub struct PublishProcurement {
    pub procurement: Procurement,
    pub user_name: String,
    /// The user who submitted the procurement, told when the write fails.
    pub user_id: Option<i64>,
}

#[job(
    name = "procurements.publish",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl PublishProcurement {
    pub async fn handle(self, attempt: &Attempt, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        let procurement_id = self.procurement.id;
        let persisted_job_id = self.procurement.job_id.clone();

        if let Err(error) = blockchain_jobs::mark_retry_if_needed(
            attempt,
            persisted_job_id.as_deref(),
            procurement_id,
            "Retrying the blockchain write.",
        )
        .await
        {
            tracing::warn!(%error, "Failed to store retrying blockchain job status");
        }

        let mut procurement = self.procurement;
        let initiated_at = procurement.initiated_at.unwrap_or_else(|| laravel::now().timestamp());
        let user_address = procurement.user_address.as_deref().unwrap_or_default();
        let metadata_txid = multichain
            .publish(
                "procurement.metadata",
                &procurement.pr_number,
                json!({ "json": procurement.blockchain_metadata() }),
            )
            .await?;
        let status_metadata = json!({
            "pr_number": procurement.pr_number,
            "procurement_title": procurement.title,
            "stage": "procurement_initiation",
            "current_status": "procurement_initiated",
            "user_address": user_address,
            "timestamp": initiated_at.format("%Y-%m-%dT%H:%M:%S%:z"),
            "previous_status": null,
            "metadata": {
                "initiated_by": self.user_name,
                "initiated_at": initiated_at.format("%Y-%m-%dT%H:%M:%S%:z"),
            }
        });
        let status_txid = multichain
            .publish(
                "procurement.status",
                &procurement.pr_number,
                json!({ "json": status_metadata }),
            )
            .await?;

        create!(ProcurementStage {
            procurement_id: procurement.id,
            stage: "procurement_initiation",
            status: "procurement_initiated",
            previous_status: None::<String>,
            entered_at: initiated_at,
            completed_at: None::<laravel::time::Timestamp>,
            user_address: procurement.user_address.as_deref(),
            user_name: &self.user_name,
            metadata: Some(
                json!({ "initiated_by": self.user_name, "initiated_at": initiated_at.format("%Y-%m-%dT%H:%M:%S%:z") })
            ),
            txid: Some(&status_txid),
            is_blockchain_verified: false,
            has_breach: false,
            ..
        })
        .await?;

        update!(procurement {
            current_stage: Some("procurement_initiation".to_owned()),
            current_status: Some("procurement_initiated".to_owned()),
            metadata_txid: Some(metadata_txid.clone()),
            status_txid: Some(status_txid.clone()),
            txid: Some(status_txid),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        let result = json!({
            "pr_number": procurement.pr_number,
            "metadata_txid": procurement.metadata_txid,
            "status_txid": procurement.status_txid,
        });
        if let Err(error) =
            blockchain_jobs::complete_attempt(attempt, persisted_job_id.as_deref(), procurement_id, result).await
        {
            tracing::warn!(%error, "Failed to store completed blockchain job status");
        }

        Ok(())
    }

    pub async fn failed(self, error: &laravel::Error, attempt: &Attempt) -> laravel::Result<()> {
        let procurement_id = self.procurement.id;
        let persisted_job_id = self.procurement.job_id.clone();
        let pr_number = self.procurement.pr_number.clone();
        let user_id = self.user_id;
        let mut procurement = self.procurement;
        let message = error.to_string();
        update!(procurement {
            blockchain_write_status: "failed".to_owned(),
            blockchain_write_error: Some(message.chars().take(200).collect::<String>()),
        })
        .await?;
        if let Err(error) =
            blockchain_jobs::fail_attempt(attempt, persisted_job_id.as_deref(), procurement_id, &message).await
        {
            tracing::warn!(%error, "Failed to store failed blockchain job status");
        }
        if let Err(error) = notifications::blockchain_job_failed(
            user_id,
            "initiate_procurement",
            &pr_number,
            persisted_job_id.as_deref().unwrap_or_default(),
            &message,
        )
        .await
        {
            tracing::warn!(%error, "Failed to notify the user about the failed blockchain job");
        }
        Ok(())
    }
}

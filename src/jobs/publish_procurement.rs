use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::json;

use crate::models::{Procurement, ProcurementStage};
use crate::services::multichain::MultiChain;

#[derive(Queueable)]
pub struct PublishProcurement {
    pub procurement: Procurement,
    pub user_name: String,
}

#[job(
    name = "procurements.publish",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl PublishProcurement {
    pub async fn handle(self, multichain: Inject<MultiChain>) -> laravel::Result<()> {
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

        Ok(())
    }

    pub async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let mut procurement = self.procurement;
        let message = error.to_string();
        update!(procurement {
            blockchain_write_status: "failed".to_owned(),
            blockchain_write_error: Some(message.chars().take(200).collect::<String>()),
        })
        .await?;
        Ok(())
    }
}

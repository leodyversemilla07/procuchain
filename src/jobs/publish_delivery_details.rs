use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Attempt, Queueable, job};
use laravel::time::civil::Date;
use serde_json::json;

use crate::models::Procurement;
use crate::services::{blockchain_jobs, multichain::MultiChain, notifications};

#[derive(Queueable)]
pub struct PublishDeliveryDetails {
    pub procurement: Procurement,
    pub delivery_location: String,
    pub delivery_date: Date,
    pub delivery_term_days: i32,
    pub user_address: String,
    /// The user who submitted the update, told when the write fails.
    pub user_id: Option<i64>,
}

#[job(
    name = "procurements.delivery_details.publish",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl PublishDeliveryDetails {
    pub async fn handle(self, attempt: &Attempt, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        let procurement_id = self.procurement.id;
        let persisted_job_id = self.procurement.job_id.clone();
        let mut procurement = self.procurement;
        let date = self.delivery_date.to_string();
        let details = format!(
            "Delivery details updated: Location: {}, Date: {}, Term: {} days",
            self.delivery_location, date, self.delivery_term_days
        );
        let event_key = format!(
            "{}_{}",
            procurement.pr_number,
            procurement.title.to_lowercase().replace(' ', "_")
        );
        let txid = multichain
            .publish(
                "procurement.events",
                &event_key,
                json!({ "json": {
                    "pr_number": procurement.pr_number,
                    "procurement_title": procurement.title,
                    "stage": "notice_to_proceed",
                    "event_type": "delivery_details_updated",
                    "category": "procurement",
                    "severity": "info",
                    "details": details,
                    "document_count": 0,
                    "user_address": self.user_address,
                    "timestamp": laravel::now().format("%Y-%m-%dT%H:%M:%S%:z"),
                    "metadata": {
                        "delivery_location": self.delivery_location,
                        "delivery_date": date,
                        "delivery_term_days": self.delivery_term_days,
                    },
                }}),
            )
            .await?;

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

        update!(procurement {
            delivery_location: Some(self.delivery_location),
            delivery_date: Some(self.delivery_date),
            delivery_term_days: Some(self.delivery_term_days),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        let result = json!({
            "pr_number": procurement.pr_number,
            "txid": txid,
        });
        if let Err(error) =
            blockchain_jobs::complete_attempt(attempt, persisted_job_id.as_deref(), procurement_id, result).await
        {
            tracing::warn!(%error, "Failed to store completed delivery details job status");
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
            tracing::warn!(%error, "Failed to store failed delivery details job status");
        }

        if let Err(error) = notifications::blockchain_job_failed(
            user_id,
            "update_delivery_details",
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

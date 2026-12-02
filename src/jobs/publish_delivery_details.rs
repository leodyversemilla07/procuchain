use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::time::civil::Date;
use serde_json::json;

use crate::models::Procurement;
use crate::services::multichain::MultiChain;

#[derive(Queueable)]
pub struct PublishDeliveryDetails {
    pub procurement: Procurement,
    pub delivery_location: String,
    pub delivery_date: Date,
    pub delivery_term_days: i32,
    pub user_address: String,
}

#[job(
    name = "procurements.delivery_details.publish",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl PublishDeliveryDetails {
    pub async fn handle(self, multichain: Inject<MultiChain>) -> laravel::Result<()> {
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
        multichain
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

        update!(procurement {
            delivery_location: Some(self.delivery_location),
            delivery_date: Some(self.delivery_date),
            delivery_term_days: Some(self.delivery_term_days),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        Ok(())
    }

    pub async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let mut procurement = self.procurement;
        update!(procurement {
            blockchain_write_status: "failed".to_owned(),
            blockchain_write_error: Some(error.to_string().chars().take(200).collect::<String>()),
        })
        .await?;
        Ok(())
    }
}

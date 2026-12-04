use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Attempt, Queueable, job};
use serde_json::{Value, json};

use crate::models::{Procurement, ProcurementStage};
use crate::services::{blockchain_jobs, multichain::MultiChain, notifications};

#[derive(Queueable)]
pub struct PublishProcurementDecision {
    pub procurement: Procurement,
    pub decision_type: String,
    pub was_held: bool,
    pub user_address: String,
    pub user_name: String,
    /// The user who submitted the decision, told when the write fails.
    pub user_id: Option<i64>,
}

#[job(
    name = "procurements.decisions.publish",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl PublishProcurementDecision {
    pub async fn handle(self, attempt: &Attempt, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        let procurement_id = self.procurement.id;
        let persisted_job_id = self.procurement.job_id.clone();
        let mut procurement = self.procurement;
        let config = decision_config(&self.decision_type).ok_or_else(|| laravel::abort(422))?;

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
        let now = laravel::now().timestamp();
        let status = if self.was_held {
            config.held_status
        } else {
            config.skipped_status
        };
        let event_type = if self.was_held {
            config.held_event_type
        } else {
            config.skipped_event_type
        };
        let details = if self.was_held {
            config.held_details
        } else {
            config.skipped_details
        };
        let status_txid = publish_status(
            &multichain,
            &procurement,
            config.stage,
            status,
            &self.user_address,
            None,
            Value::Null,
        )
        .await?;
        let event_txid = publish_event(
            &multichain,
            &procurement,
            DecisionEvent {
                stage: config.stage,
                event_type,
                category: "Decision",
                details,
                user_address: &self.user_address,
                metadata: None,
                occurred_at: now,
            },
        )
        .await?;

        let (current_stage, current_status, final_status_txid) = if self.was_held {
            create!(ProcurementStage {
                procurement_id: procurement.id,
                stage: config.stage,
                status,
                previous_status: None::<String>,
                entered_at: now,
                completed_at: None::<laravel::time::Timestamp>,
                user_address: Some(self.user_address.clone()),
                user_name: &self.user_name,
                metadata: Some(json!({ "event_txid": event_txid, "decision_type": self.decision_type })),
                txid: Some(status_txid.clone()),
                is_blockchain_verified: false,
                has_breach: false,
                ..
            })
            .await?;
            (config.stage, status, status_txid)
        } else {
            let transition_status = initial_status(config.next_stage);
            let transition_txid = publish_status(
                &multichain,
                &procurement,
                config.next_stage,
                transition_status,
                &self.user_address,
                None,
                json!({
                    "transition": true,
                    "from_stage": config.stage,
                    "to_stage": config.next_stage,
                    "transition_timestamp": now.format("%Y-%m-%dT%H:%M:%S%:z"),
                }),
            )
            .await?;
            publish_event(
                &multichain,
                &procurement,
                DecisionEvent {
                    stage: config.next_stage,
                    event_type: "phase_transition",
                    category: "workflow",
                    details: &format!("Stage transitioned from {} to {}", config.stage, config.next_stage),
                    user_address: &self.user_address,
                    metadata: Some(json!({ "from_stage": config.stage, "to_stage": config.next_stage })),
                    occurred_at: now,
                },
            )
            .await?;
            create!(ProcurementStage {
                procurement_id: procurement.id,
                stage: config.stage,
                status,
                previous_status: procurement.current_status.clone(),
                entered_at: now,
                completed_at: Some(now),
                user_address: Some(self.user_address.clone()),
                user_name: &self.user_name,
                metadata: Some(json!({ "event_txid": event_txid, "decision_type": self.decision_type })),
                txid: Some(status_txid),
                is_blockchain_verified: false,
                has_breach: false,
                ..
            })
            .await?;
            create!(ProcurementStage {
                procurement_id: procurement.id,
                stage: config.next_stage,
                status: transition_status,
                previous_status: Some(status.to_owned()),
                entered_at: now,
                completed_at: None::<laravel::time::Timestamp>,
                user_address: Some(self.user_address.clone()),
                user_name: &self.user_name,
                metadata: Some(json!({ "transition_from": config.stage })),
                txid: Some(transition_txid.clone()),
                is_blockchain_verified: false,
                has_breach: false,
                ..
            })
            .await?;
            (config.next_stage, transition_status, transition_txid)
        };

        update!(procurement {
            current_stage: Some(current_stage.to_owned()),
            previous_status: procurement.current_status.clone(),
            current_status: Some(current_status.to_owned()),
            status_txid: Some(final_status_txid.clone()),
            txid: Some(final_status_txid.clone()),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        let result = json!({
            "pr_number": procurement.pr_number,
            "stage": current_stage,
            "status": current_status,
            "txid": final_status_txid,
        });
        if let Err(error) =
            blockchain_jobs::complete_attempt(attempt, persisted_job_id.as_deref(), procurement_id, result).await
        {
            tracing::warn!(%error, "Failed to store completed decision job status");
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
            tracing::warn!(%error, "Failed to store failed decision job status");
        }

        if let Err(error) = notifications::blockchain_job_failed(
            user_id,
            "publish_decision",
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

struct DecisionConfig {
    stage: &'static str,
    held_status: &'static str,
    skipped_status: &'static str,
    next_stage: &'static str,
    held_event_type: &'static str,
    skipped_event_type: &'static str,
    held_details: &'static str,
    skipped_details: &'static str,
}

struct DecisionEvent<'a> {
    stage: &'static str,
    event_type: &'static str,
    category: &'static str,
    details: &'a str,
    user_address: &'a str,
    metadata: Option<Value>,
    occurred_at: laravel::time::Timestamp,
}

fn decision_config(decision_type: &str) -> Option<DecisionConfig> {
    let config = match decision_type {
        "pre_procurement_conference" => DecisionConfig {
            stage: "pre_procurement_conference",
            held_status: "pre_procurement_conference_held",
            skipped_status: "pre_procurement_conference_skipped",
            next_stage: "bidding_documents",
            held_event_type: "conference_decision",
            skipped_event_type: "conference_skipped",
            held_details: "Pre-Procurement Conference will be conducted. Awaiting documents upload.",
            skipped_details: "Pre-Procurement Conference was not held. Proceeding to next stage.",
        },
        "pre_bid_conference" => DecisionConfig {
            stage: "pre_bid_conference",
            held_status: "pre_bid_conference_held",
            skipped_status: "pre_bid_conference_skipped",
            next_stage: "supplemental_bid_bulletin",
            held_event_type: "conference_decision",
            skipped_event_type: "conference_skipped",
            held_details: "Pre-Bid Conference will be conducted. Awaiting documents upload.",
            skipped_details: "Pre-Bid Conference was not held. Proceeding to Supplemental Bid Bulletin stage.",
        },
        "supplemental_bid_bulletin" => DecisionConfig {
            stage: "supplemental_bid_bulletin",
            held_status: "supplemental_bulletins_ongoing",
            skipped_status: "supplemental_bulletins_completed",
            next_stage: "bid_opening",
            held_event_type: "bulletin_decision",
            skipped_event_type: "bulletin_skipped",
            held_details: "Supplemental Bid Bulletin will be issued. Awaiting documents upload.",
            skipped_details: "Supplemental Bid Bulletin was not needed. Proceeding to Bid Opening.",
        },
        _ => return None,
    };

    Some(config)
}

fn initial_status(stage: &str) -> &'static str {
    match stage {
        "bidding_documents" => "pre_procurement_conference_completed",
        "supplemental_bid_bulletin" => "pre_bid_conference_completed",
        "bid_opening" => "supplemental_bulletins_completed",
        _ => "procurement_submitted",
    }
}

async fn publish_status(
    multichain: &MultiChain,
    procurement: &Procurement,
    stage: &str,
    status: &str,
    user_address: &str,
    previous_status: Option<&str>,
    metadata: Value,
) -> laravel::Result<String> {
    multichain
        .publish(
            "procurement.status",
            &procurement.pr_number,
            json!({ "json": {
                "pr_number": procurement.pr_number,
                "procurement_title": procurement.title,
                "stage": stage,
                "current_status": status,
                "user_address": user_address,
                "timestamp": laravel::now().format("%Y-%m-%dT%H:%M:%S%:z"),
                "previous_status": previous_status,
                "metadata": metadata,
            }}),
        )
        .await
}

async fn publish_event(
    multichain: &MultiChain,
    procurement: &Procurement,
    event: DecisionEvent<'_>,
) -> laravel::Result<String> {
    let key = format!(
        "{}_{}",
        procurement.pr_number,
        procurement.title.to_lowercase().replace(' ', "_")
    );
    multichain
        .publish(
            "procurement.events",
            &key,
            json!({ "json": {
                "pr_number": procurement.pr_number,
                "procurement_title": procurement.title,
                "stage": event.stage,
                "event_type": event.event_type,
                "category": event.category,
                "severity": "info",
                "details": event.details,
                "document_count": 0,
                "user_address": event.user_address,
                "timestamp": event.occurred_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                "metadata": event.metadata,
            }}),
        )
        .await
}

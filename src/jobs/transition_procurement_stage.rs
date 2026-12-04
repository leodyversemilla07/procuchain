use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Attempt, Queueable, job};
use serde_json::{Value, json};

use crate::models::{Procurement, ProcurementStage};
use crate::services::{blockchain_jobs, multichain::MultiChain, notifications};

#[derive(Queueable)]
pub struct TransitionProcurementStage {
    pub procurement: Procurement,
    pub stage: String,
    pub action: String,
    pub reason: Option<String>,
    pub completion_status: Option<String>,
    pub next_stage: Option<String>,
    pub next_stage_status: Option<String>,
    pub document_count: i32,
    pub user_address: String,
    pub user_name: String,
    /// The user who submitted the transition, told when the write fails.
    pub user_id: Option<i64>,
}

#[job(
    name = "procurements.stages.transition",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl TransitionProcurementStage {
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

        if self.action == "repeat" {
            return self
                .handle_repeat(multichain, attempt, procurement_id, persisted_job_id)
                .await;
        }

        let mut procurement = self.procurement;
        let now = laravel::now().timestamp();
        let (stage, status, metadata, event_type, details, event_metadata) = if self.action == "skip" {
            let reason = self.reason.as_deref().unwrap_or("Optional stage skipped.");
            (
                self.stage.as_str(),
                "stage_skipped",
                json!({ "skipped_at": now.format("%Y-%m-%dT%H:%M:%S%:z"), "skip_reason": reason, "procurement_mode": procurement.procurement_mode }),
                "stage_skipped",
                format!(
                    "Optional stage {} skipped. Reason: {reason}",
                    self.stage.replace('_', " ")
                ),
                json!({ "stage": self.stage, "skip_reason": reason, "procurement_mode": procurement.procurement_mode }),
            )
        } else if self.stage == "procurement_initiation" {
            let next_stage = self.next_stage.as_deref().ok_or_else(|| laravel::abort(422))?;
            let next_status = self.next_stage_status.as_deref().ok_or_else(|| laravel::abort(422))?;
            (
                next_stage,
                next_status,
                json!({ "documents_uploaded": self.document_count, "marked_complete_at": now.format("%Y-%m-%dT%H:%M:%S%:z"), "previous_stage": self.stage, "stage_transition": true }),
                "stage_completed",
                format!(
                    "Stage {} completed. Transitioned to {} with status {}.",
                    self.stage.replace('_', " "),
                    next_stage.replace('_', " "),
                    next_status.replace('_', " ")
                ),
                json!({ "previous_stage": self.stage, "new_stage": next_stage, "completion_status": next_status }),
            )
        } else {
            let completion_status = self.completion_status.as_deref().ok_or_else(|| laravel::abort(422))?;
            (
                self.stage.as_str(),
                completion_status,
                json!({ "documents_uploaded": self.document_count, "marked_complete_at": now.format("%Y-%m-%dT%H:%M:%S%:z"), "procurement_mode": procurement.procurement_mode }),
                "stage_completed",
                format!(
                    "Stage {} marked as complete with all required documents uploaded.",
                    self.stage.replace('_', " ")
                ),
                json!({ "stage": self.stage, "completion_status": completion_status, "procurement_mode": procurement.procurement_mode }),
            )
        };
        let notification_status = self.completion_status.as_deref().unwrap_or(status).to_owned();
        let status_txid =
            publish_status(&multichain, &procurement, stage, status, &self.user_address, metadata).await?;
        let mut current_status_txid = status_txid.clone();
        let event_txid = publish_event(
            &multichain,
            &procurement,
            StageEvent {
                stage,
                event_type,
                details: &details,
                user_address: &self.user_address,
                document_count: self.document_count,
                metadata: event_metadata,
                occurred_at: now,
            },
        )
        .await?;
        if self.action == "complete" && self.stage == "procurement_initiation" {
            let completion_status = self.completion_status.as_deref().ok_or_else(|| laravel::abort(422))?;
            let existing_stage = ProcurementStage::query()
                .filter(ProcurementStage::procurement_id.eq(procurement.id))
                .filter(ProcurementStage::stage.eq(&self.stage))
                .first()
                .await?;
            if let Some(mut existing_stage) = existing_stage {
                update!(existing_stage {
                    status: completion_status.to_owned(),
                    previous_status: procurement.current_status.clone(),
                    completed_at: Some(now),
                    metadata: Some(json!({ "action": "complete", "event_txid": event_txid })),
                    txid: Some(status_txid.clone()),
                })
                .await?;
            } else {
                create!(ProcurementStage {
                    procurement_id: procurement.id,
                    stage: &self.stage,
                    status: completion_status,
                    previous_status: procurement.current_status.clone(),
                    entered_at: procurement.initiated_at.unwrap_or(now),
                    completed_at: Some(now),
                    user_address: Some(self.user_address.clone()),
                    user_name: &self.user_name,
                    metadata: Some(json!({ "action": "complete", "event_txid": event_txid })),
                    txid: Some(status_txid.clone()),
                    is_blockchain_verified: false,
                    has_breach: false,
                    ..
                })
                .await?;
            }
            create!(ProcurementStage {
                procurement_id: procurement.id,
                stage,
                status,
                previous_status: Some(completion_status.to_owned()),
                entered_at: now,
                completed_at: None::<laravel::time::Timestamp>,
                user_address: Some(self.user_address.clone()),
                user_name: &self.user_name,
                metadata: Some(json!({ "transition_from": self.stage })),
                txid: Some(status_txid.clone()),
                is_blockchain_verified: false,
                has_breach: false,
                ..
            })
            .await?;
        } else {
            create!(ProcurementStage {
                procurement_id: procurement.id,
                stage,
                status,
                previous_status: procurement.current_status.as_deref(),
                entered_at: now,
                completed_at: (self.action == "complete" || self.action == "skip").then_some(now),
                user_address: Some(self.user_address.clone()),
                user_name: &self.user_name,
                metadata: Some(json!({ "action": self.action, "event_txid": event_txid })),
                txid: Some(&status_txid),
                is_blockchain_verified: false,
                has_breach: false,
                ..
            })
            .await?;
        }

        let (current_stage, current_status) = if self.action == "skip" {
            (self.stage.clone(), status.to_owned())
        } else if self.stage == "procurement_initiation" {
            (
                self.next_stage.clone().ok_or_else(|| laravel::abort(422))?,
                self.next_stage_status.clone().ok_or_else(|| laravel::abort(422))?,
            )
        } else if let (Some(next_stage), Some(next_status)) = (&self.next_stage, &self.next_stage_status) {
            let transition_txid = publish_status(
                &multichain,
                &procurement,
                next_stage,
                next_status,
                &self.user_address,
                json!({ "transition": true, "from_stage": self.stage, "to_stage": next_stage, "transition_timestamp": now.format("%Y-%m-%dT%H:%M:%S%:z") }),
            )
            .await?;
            current_status_txid = transition_txid.clone();
            let details = format!(
                "Transitioned from {} to {}.",
                self.stage.replace('_', " "),
                next_stage.replace('_', " ")
            );
            publish_event(
                &multichain,
                &procurement,
                StageEvent {
                    stage: next_stage,
                    event_type: "stage_transition",
                    details: &details,
                    user_address: &self.user_address,
                    document_count: 0,
                    metadata: json!({ "from_stage": self.stage, "to_stage": next_stage }),
                    occurred_at: now,
                },
            )
            .await?;
            create!(ProcurementStage {
                procurement_id: procurement.id,
                stage: next_stage,
                status: next_status,
                previous_status: Some(status.to_owned()),
                entered_at: now,
                completed_at: None::<laravel::time::Timestamp>,
                user_address: Some(self.user_address.clone()),
                user_name: &self.user_name,
                metadata: Some(json!({ "transition_from": self.stage })),
                txid: Some(&transition_txid),
                is_blockchain_verified: false,
                has_breach: false,
                ..
            })
            .await?;
            (next_stage.clone(), next_status.clone())
        } else {
            (self.stage.clone(), status.to_owned())
        };

        update!(procurement {
            current_stage: Some(current_stage.clone()),
            previous_status: procurement.current_status.clone(),
            current_status: Some(current_status.clone()),
            status_txid: Some(current_status_txid.clone()),
            txid: Some(current_status_txid.clone()),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        let result = json!({
            "pr_number": procurement.pr_number,
            "stage": current_stage,
            "status": current_status,
            "txid": current_status_txid,
        });
        if let Err(error) =
            blockchain_jobs::complete_attempt(attempt, persisted_job_id.as_deref(), procurement_id, result).await
        {
            tracing::warn!(%error, "Failed to store completed stage transition job status");
        }

        if self.action == "complete"
            && let Err(error) = notifications::stage_updated(
                &procurement,
                &self.stage,
                &notification_status,
                self.document_count,
                self.next_stage.as_deref(),
            )
            .await
        {
            tracing::warn!(%error, pr_number = procurement.pr_number, "Failed to store a procurement stage notification");
        }

        Ok(())
    }

    async fn handle_repeat(
        self,
        multichain: Inject<MultiChain>,
        attempt: &Attempt,
        procurement_id: i64,
        persisted_job_id: Option<String>,
    ) -> laravel::Result<()> {
        let mut procurement = self.procurement;
        let repeated_at = laravel::now().timestamp();
        let ongoing_status = ongoing_status(&self.stage);
        let event_txid = publish_event(
            &multichain,
            &procurement,
            StageEvent {
                stage: &self.stage,
                event_type: "stage_repeated",
                details: &format!(
                    "Another {} is being issued per NGPA IRR provisions.",
                    display_stage_name(&self.stage)
                ),
                user_address: &self.user_address,
                document_count: 0,
                metadata: json!({
                    "stage": self.stage,
                    "repeat_reason": self.reason.as_deref().unwrap_or("Additional bulletin required"),
                    "procurement_mode": procurement.procurement_mode,
                }),
                occurred_at: repeated_at,
            },
        )
        .await?;
        let status_txid = multichain
            .publish(
                "procurement.status",
                &procurement.pr_number,
                json!({ "json": {
                    "pr_number": procurement.pr_number,
                    "procurement_title": procurement.title,
                    "stage": self.stage,
                    "current_status": ongoing_status,
                    "user_address": self.user_address,
                    "timestamp": repeated_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                    "previous_status": null,
                    "metadata": {
                        "action": "repeat_stage",
                        "repeated_at": repeated_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                        "procurement_mode": procurement.procurement_mode,
                    }
                }}),
            )
            .await?;
        create!(ProcurementStage {
            procurement_id: procurement.id,
            stage: &self.stage,
            status: ongoing_status,
            previous_status: None::<String>,
            entered_at: repeated_at,
            completed_at: None::<laravel::time::Timestamp>,
            user_address: Some(self.user_address),
            user_name: &self.user_name,
            metadata: Some(json!({ "action": "repeat_stage", "event_txid": event_txid })),
            txid: Some(status_txid.clone()),
            is_blockchain_verified: false,
            has_breach: false,
            ..
        })
        .await?;
        update!(procurement {
            current_stage: Some(self.stage.clone()),
            previous_status: procurement.current_status.clone(),
            current_status: Some(ongoing_status.to_owned()),
            status_txid: Some(status_txid.clone()),
            txid: Some(status_txid.clone()),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        let result = json!({
            "pr_number": procurement.pr_number,
            "stage": self.stage,
            "status": ongoing_status,
            "txid": status_txid,
        });
        if let Err(error) =
            blockchain_jobs::complete_attempt(attempt, persisted_job_id.as_deref(), procurement_id, result).await
        {
            tracing::warn!(%error, "Failed to store completed stage repetition job status");
        }

        Ok(())
    }

    pub async fn failed(self, error: &laravel::Error, attempt: &Attempt) -> laravel::Result<()> {
        let procurement_id = self.procurement.id;
        let persisted_job_id = self.procurement.job_id.clone();
        let pr_number = self.procurement.pr_number.clone();
        let user_id = self.user_id;
        let operation = match self.action.as_str() {
            "skip" => "skip_stage",
            "repeat" => "repeat_stage",
            _ => "mark_stage_complete",
        };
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
            tracing::warn!(%error, "Failed to store failed stage transition job status");
        }

        if let Err(error) = notifications::blockchain_job_failed(
            user_id,
            operation,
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

fn ongoing_status(stage: &str) -> &'static str {
    match stage {
        "pre_procurement_conference" => "pre_procurement_conference_held",
        "supplemental_bid_bulletin" => "supplemental_bulletins_ongoing",
        "request_for_quotation" => "procurement_submitted",
        "bid_opening" => "supplemental_bulletins_completed",
        "abstract_of_quotations" => "quotations_received",
        "bid_evaluation" => "bids_opened",
        "post_qualification" => "bids_evaluated",
        "bac_resolution" => "post_qualification_verified",
        "notice_of_award" => "resolution_recorded",
        "performance_bond_contract_and_po" => "awarded",
        "notice_to_proceed" => "performance_bond_contract_and_po_recorded",
        "monitoring" => "ntp_recorded",
        "completion" => "monitoring_completed",
        "completed" => "completed",
        _ => "procurement_submitted",
    }
}

fn display_stage_name(stage: &str) -> String {
    stage
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

async fn publish_status(
    multichain: &MultiChain,
    procurement: &Procurement,
    stage: &str,
    status: &str,
    user_address: &str,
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
                "previous_status": procurement.current_status,
                "metadata": metadata,
            }}),
        )
        .await
}

struct StageEvent<'a> {
    stage: &'a str,
    event_type: &'a str,
    details: &'a str,
    user_address: &'a str,
    document_count: i32,
    metadata: Value,
    occurred_at: laravel::time::Timestamp,
}

async fn publish_event(
    multichain: &MultiChain,
    procurement: &Procurement,
    event: StageEvent<'_>,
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
                "category": "stage_transition",
                "severity": "info",
                "details": event.details,
                "document_count": event.document_count,
                "user_address": event.user_address,
                "timestamp": event.occurred_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                "metadata": event.metadata,
            }}),
        )
        .await
}

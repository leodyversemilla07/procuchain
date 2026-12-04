pub mod web_push;

use laravel::mail::Mailable;
use laravel::notification;
use laravel::notification::{Mail, Selected};
use serde_json::{Value, json};

use crate::mail::{
    AuditEventEmail, BlockchainJobFailedEmail, NewLocationLoginAlertEmail, ProcurementCorrectionSubmittedEmail,
    ProcurementStageUpdatedEmail,
};
use crate::models::User;
use crate::notifications::web_push::{WebPush, WebPushPayload};
use crate::services::notification_preferences;

/// A procurement stage moved on, and the stakeholders are told about it.
pub struct ProcurementStageUpdated {
    pub pr_number: String,
    pub procurement_title: String,
    pub stage_identifier: String,
    pub current_status: String,
    pub timestamp: String,
    pub action_type: String,
    pub document_count: i32,
    pub next_stage: Option<String>,
}

#[notification]
impl ProcurementStageUpdated {
    fn channels(&self, user: &User, channels: &mut Selected<Self, User>) {
        if notification_preferences::is_enabled(user, "procurement_stage_updates", "email") {
            channels.add(Mail);
        }
        if notification_preferences::is_enabled(user, "procurement_stage_updates", "push") {
            channels.add(WebPush);
        }
    }

    fn mail(&self, user: &User) -> impl Mailable {
        ProcurementStageUpdatedEmail {
            name: user.name.clone(),
            pr_number: self.pr_number.clone(),
            procurement_title: self.procurement_title.clone(),
            stage_identifier: self.stage_identifier.clone(),
            current_status: self.current_status.clone(),
            timestamp: self.timestamp.clone(),
            action_type: self.action_type.clone(),
            document_count: self.document_count,
            next_stage: self.next_stage.clone(),
            action_url: procurement_url(user, &self.pr_number),
        }
    }

    #[via(WebPush)]
    fn web_push(&self, user: &User) -> WebPushPayload {
        let action = formatted_action(&self.action_type);
        let mut body = format!(
            "The {} stage {action} for \"{}\".",
            self.stage_identifier, self.procurement_title
        );
        if let Some(next_stage) = &self.next_stage {
            body.push_str(&format!(" Moving to {next_stage} stage."));
        }

        WebPushPayload::new(
            format!("ProcuChain: {} Update", self.stage_identifier),
            body,
            "procurement-stage",
        )
        .data(json!({
            "pr_number": self.pr_number,
            "stage_identifier": self.stage_identifier,
            "current_status": self.current_status,
            "action_type": self.action_type,
            "timestamp": self.timestamp,
        }))
        .url(procurement_url(user, &self.pr_number))
    }
}

/// A critical audit event happened, and the administrators are told about it.
pub struct AuditEventOccurred {
    pub action: String,
    pub actor_name: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
    pub details: String,
    pub timestamp: String,
}

#[notification]
impl AuditEventOccurred {
    fn channels(&self, user: &User, channels: &mut Selected<Self, User>) {
        if notification_preferences::is_enabled(user, "account_security", "email") {
            channels.add(Mail);
        }
        if notification_preferences::is_enabled(user, "account_security", "push") {
            channels.add(WebPush);
        }
    }

    fn mail(&self, user: &User) -> impl Mailable {
        AuditEventEmail {
            name: user.name.clone(),
            action: self.action.clone(),
            actor_name: self.actor_name.clone(),
            subject_type: self.subject_type.clone(),
            subject_id: self.subject_id.clone(),
            details: self.details.clone(),
            severity: severity(&self.action).to_owned(),
            timestamp: self.timestamp.clone(),
            action_url: audit_url(&self.action),
        }
    }

    #[via(WebPush)]
    fn web_push(&self, _user: &User) -> WebPushPayload {
        let label = action_label(&self.action);

        WebPushPayload::new(
            format!("ProcuChain: {label}"),
            format!("{} performed {label} on the system", self.actor_name),
            "audit-event",
        )
        .data(json!({
            "action": self.action,
            "type": "audit_event",
        }))
        .url(audit_url(&self.action))
    }
}

/// A procurement correction was submitted, and the reviewers are told about it.
pub struct ProcurementCorrectionSubmitted {
    pub pr_number: String,
    pub procurement_title: String,
    pub corrected_by: String,
    pub reason: String,
    pub changed_fields: Vec<String>,
    pub timestamp: String,
    pub correction_txid: Option<String>,
}

#[notification]
impl ProcurementCorrectionSubmitted {
    fn channels(&self, user: &User, channels: &mut Selected<Self, User>) {
        if notification_preferences::is_enabled(user, "procurement_corrections", "email") {
            channels.add(Mail);
        }
        if notification_preferences::is_enabled(user, "procurement_corrections", "push") {
            channels.add(WebPush);
        }
    }

    fn mail(&self, user: &User) -> impl Mailable {
        ProcurementCorrectionSubmittedEmail {
            name: user.name.clone(),
            pr_number: self.pr_number.clone(),
            procurement_title: self.procurement_title.clone(),
            corrected_by: self.corrected_by.clone(),
            reason: self.reason.clone(),
            changed_fields: self.changed_fields.clone(),
            timestamp: self.timestamp.clone(),
            correction_txid: self.correction_txid.clone(),
            action_url: corrections_url(user, &self.pr_number),
        }
    }

    #[via(WebPush)]
    fn web_push(&self, user: &User) -> WebPushPayload {
        WebPushPayload::new(
            format!("ProcuChain: Correction Submitted - {}", self.pr_number),
            format!("{} corrected \"{}\".", self.corrected_by, self.procurement_title),
            "procurement-correction",
        )
        .data(json!({
            "pr_number": self.pr_number,
            "corrected_by": self.corrected_by,
            "type": "procurement_correction",
        }))
        .url(corrections_url(user, &self.pr_number))
    }
}

/// A blockchain write failed for good, and the user who submitted it is told.
pub struct BlockchainJobFailed {
    pub operation: String,
    pub pr_number: String,
    pub job_id: String,
    pub error_message: String,
}

#[notification]
impl BlockchainJobFailed {
    fn channels(&self, user: &User, channels: &mut Selected<Self, User>) {
        if notification_preferences::is_enabled(user, "procurement_stage_updates", "email") {
            channels.add(Mail);
        }
        if notification_preferences::is_enabled(user, "procurement_stage_updates", "push") {
            channels.add(WebPush);
        }
    }

    fn mail(&self, user: &User) -> impl Mailable {
        BlockchainJobFailedEmail {
            name: user.name.clone(),
            operation: self.operation.clone(),
            operation_label: operation_label(&self.operation).to_owned(),
            pr_number: self.pr_number.clone(),
            job_id: self.job_id.clone(),
            error_message: self.error_message.clone(),
            action_url: procurement_url(user, &self.pr_number),
        }
    }

    #[via(WebPush)]
    fn web_push(&self, user: &User) -> WebPushPayload {
        let label = operation_label(&self.operation);

        WebPushPayload::new(
            format!("ProcuChain: {label} Failed"),
            format!("Your \"{label}\" for {} failed. Please re-submit.", self.pr_number),
            "blockchain-job-failed",
        )
        .data(json!({
            "pr_number": self.pr_number,
            "operation": self.operation,
            "job_id": self.job_id,
            "action_type": "failed",
        }))
        .url(procurement_url(user, &self.pr_number))
    }
}

/// A login came from a location the user has not used before.
pub struct NewLocationLogin {
    pub location: String,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub login_time: String,
}

#[notification]
impl NewLocationLogin {
    fn channels(&self, user: &User, channels: &mut Selected<Self, User>) {
        if notification_preferences::is_enabled(user, "account_security", "email") {
            channels.add(Mail);
        }
        if notification_preferences::is_enabled(user, "account_security", "push") {
            channels.add(WebPush);
        }
    }

    fn mail(&self, user: &User) -> impl Mailable {
        NewLocationLoginAlertEmail {
            name: user.name.clone(),
            location: self.location.clone(),
            ip_address: self.ip_address.clone(),
            user_agent: self.user_agent.clone(),
            login_time: self.login_time.clone(),
        }
    }

    #[via(WebPush)]
    fn web_push(&self, _user: &User) -> WebPushPayload {
        WebPushPayload::new(
            "ProcuChain: New Login Location",
            format!("Your account was used from {}.", self.location),
            "new-location-login",
        )
        .data(json!({
            "location": self.location,
            "ip_address": self.ip_address,
            "type": "new_location_login",
        }))
    }
}

/// Send a notification to every recipient, without failing the request that triggered it.
pub async fn deliver(notification: impl notification::Notification<User>, recipients: &[User]) {
    if recipients.is_empty() {
        return;
    }

    if let Err(error) = laravel::notification::to(recipients).send(notification).await {
        tracing::error!(%error, "Failed to send notification");
    }
}

/// The label a notification gives an audit action.
pub fn action_label(action: &str) -> String {
    action
        .replace(['.', '_'], " ")
        .split_whitespace()
        .map(|word| {
            let mut characters = word.chars();
            characters
                .next()
                .map(|first| first.to_uppercase().collect::<String>() + characters.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The severity a notification gives an audit action.
pub fn severity(action: &str) -> &'static str {
    if action.contains("deleted") {
        "error"
    } else if action.contains("locked") {
        "warning"
    } else {
        "info"
    }
}

/// The label a notification gives a blockchain operation.
pub fn operation_label(operation: &str) -> &'static str {
    match operation {
        "upload_document" => "Document Upload",
        "initiate_procurement" => "Procurement Initiation",
        "mark_stage_complete" => "Stage Completion",
        "skip_stage" => "Stage Skip",
        "repeat_stage" => "Stage Repeat",
        "correct_document" => "Document Correction",
        "correct_procurement" => "Procurement Correction",
        "update_delivery_details" => "Delivery Details Update",
        "publish_decision" => "Decision Publication",
        _ => "Blockchain Operation",
    }
}

/// The phrase a notification uses for the action that happened.
fn formatted_action(action_type: &str) -> &'static str {
    match action_type.to_lowercase().as_str() {
        "submitted" => "has been submitted",
        "uploaded" => "has been uploaded",
        "completed" => "has been completed",
        "published" => "has been published",
        "opened" => "have been opened",
        "evaluated" => "have been evaluated",
        "verified" => "has been verified",
        "failed" => "has failed verification",
        "recorded" => "has been recorded",
        "awarded" => "has been awarded",
        "started" => "has begun",
        "held" => "was held",
        "skipped" => "was skipped",
        _ => "has been updated",
    }
}

/// The page a stakeholder opens to read about a procurement.
pub fn procurement_url(user: &User, pr_number: &str) -> String {
    match user.role.as_deref() {
        Some("bac_secretariat") => format!("/bac-secretariat/procurements-list/{pr_number}"),
        Some("bac_chairman") => format!("/bac-chairman/procurements-list/{pr_number}"),
        Some("hope") => format!("/hope/procurements-list/{pr_number}"),
        Some("admin") => format!("/admin/procurements-list/{pr_number}"),
        _ => format!("/procurements-list/{pr_number}"),
    }
}

/// The page a reviewer opens to read about a procurement correction.
fn corrections_url(user: &User, pr_number: &str) -> String {
    match user.role.as_deref() {
        Some("bac_secretariat") => format!("/bac-secretariat/procurements/{pr_number}/corrections"),
        Some("bac_chairman") => format!("/bac-chairman/procurements/{pr_number}/corrections"),
        Some("hope") => format!("/hope/procurements/{pr_number}/corrections"),
        Some("admin") => format!("/admin/procurements/{pr_number}/corrections"),
        _ => format!("/procurements/{pr_number}/corrections"),
    }
}

/// The page an administrator opens to read about an audit event.
fn audit_url(action: &str) -> String {
    if action.contains("account") {
        "/admin/locked-accounts".to_owned()
    } else if action.contains("user") {
        "/admin/users".to_owned()
    } else {
        "/admin/audit-log".to_owned()
    }
}

/// The data a notification carries about a procurement.
pub fn procurement_data(pr_number: &str, procurement_title: &str) -> Value {
    json!({ "pr_number": pr_number, "procurement_title": procurement_title })
}

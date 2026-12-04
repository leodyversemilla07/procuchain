use laravel::model::create;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::jobs::publish_audit_log::PublishAuditLog;
use crate::models::AuditLog;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct AuditContext {
    pub user_id: Option<i64>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub actor_name: Option<String>,
    pub blockchain_address: Option<String>,
}

const ACTION_LABELS: &[(&str, &str)] = &[
    ("user.created", "User created"),
    ("user.updated", "User updated"),
    ("user.deleted", "User deleted"),
    ("user.bulk_deleted", "Bulk user deletion"),
    ("user.password_reset_sent", "Password reset sent"),
    ("account.locked", "Account locked"),
    ("account.unlocked", "Account unlocked"),
    ("account.attempts_reset", "Login attempts reset"),
    ("account.bulk_unlocked", "Bulk accounts unlocked"),
    ("account.bulk_attempts_reset", "Bulk attempts reset"),
    ("procurement.initiated", "Procurement initiated"),
    ("procurement.stage_completed", "Procurement stage completed"),
    ("procurement.stage_skipped", "Procurement stage skipped"),
    ("procurement.stage_repeated", "Procurement stage repeated"),
    ("procurement.document_uploaded", "Procurement document uploaded"),
    ("procurement.decision_published", "Procurement decision published"),
    ("procurement.pre_bid_decision_published", "Pre-bid decision published"),
    (
        "procurement.supplemental_bulletin_published",
        "Supplemental bid bulletin published",
    ),
    ("procurement.delivery_updated", "Delivery details updated"),
    ("procurement.archived", "Procurement archived"),
    ("procurement.restored", "Procurement restored from archive"),
    ("procurement.corrected", "Procurement metadata corrected"),
    ("document.corrected", "Document correction applied"),
    ("document.downloaded", "Document downloaded"),
    ("auth.login", "User logged in"),
    ("auth.logout", "User logged out"),
    ("auth.password_reset", "Password reset completed"),
    ("auth.password_changed", "Password changed"),
    ("auth.password_reset_requested", "Password reset requested"),
    ("auth.invitation_accepted", "Invitation accepted"),
    ("admin.invitation_sent", "User invitation sent"),
    ("admin.invitation_resent", "User invitation resent"),
    ("admin.invitation_revoked", "User invitation revoked"),
    ("admin.workflow_config_updated", "Workflow configuration updated"),
    (
        "admin.workflow_config_reset",
        "Workflow configuration reset to defaults",
    ),
    (
        "admin.stage_document_config_updated",
        "Stage document configuration updated",
    ),
    (
        "admin.stage_document_config_reset",
        "Stage document configuration reset to defaults",
    ),
    ("admin.stage_config_updated", "Stage document configuration updated"),
    (
        "admin.stage_config_reset",
        "Stage document configuration reset to defaults",
    ),
    ("settings.profile_updated", "Profile updated"),
    (
        "settings.notification_preferences_updated",
        "Notification preferences updated",
    ),
    ("settings.password_changed", "Password changed"),
    ("settings.account_deleted", "Account deleted"),
    ("settings.two_factor_enabled", "Two-factor authentication enabled"),
    ("settings.two_factor_confirmed", "Two-factor authentication confirmed"),
    ("settings.two_factor_disabled", "Two-factor authentication disabled"),
    ("node.full_purge", "Full node purge — all data removed"),
    ("node.file_purge", "File-level node purge"),
    ("node.resync", "Node resync — data restored from peers"),
    ("security.ip_blocked", "IP address blocked"),
    ("security.ip_unblocked", "IP address unblocked"),
    ("security.notification_read", "Notification marked as read"),
    ("security.notifications_all_read", "All notifications marked as read"),
];

const CRITICAL_ACTIONS: &[&str] = &[
    "account.locked",
    "account.bulk_unlocked",
    "account.bulk_attempts_reset",
    "user.deleted",
    "user.bulk_deleted",
    "procurement.initiated",
    "procurement.corrected",
    "procurement.archived",
    "procurement.restored",
    "procurement.decision_published",
    "procurement.pre_bid_decision_published",
    "document.corrected",
    "node.full_purge",
    "node.file_purge",
    "node.resync",
    "auth.invitation_accepted",
    "auth.password_reset",
    "settings.password_changed",
    "settings.account_deleted",
    "settings.two_factor_enabled",
    "settings.two_factor_disabled",
    "admin.workflow_config_updated",
    "admin.workflow_config_reset",
    "admin.stage_document_config_updated",
    "admin.stage_document_config_reset",
    "security.ip_blocked",
    "security.ip_unblocked",
    "admin.invitation_revoked",
];

pub fn is_critical(action: &str) -> bool {
    CRITICAL_ACTIONS.contains(&action)
}

/// Record an append-only audit entry and queue its immutable MultiChain copy.
pub async fn record(
    action: &str,
    subject_type: Option<&str>,
    subject_id: Option<&str>,
    old_values: Option<Value>,
    new_values: Option<Value>,
) {
    let context = laravel::context::get_hidden::<AuditContext>("audit_context").unwrap_or_default();
    let action = action.to_owned();
    let subject_type = subject_type.map(str::to_owned);
    let subject_id = subject_id.map(str::to_owned);
    let old_values = old_values.filter(|value| !value.as_object().is_some_and(serde_json::Map::is_empty));
    let new_values = new_values.filter(|value| !value.as_object().is_some_and(serde_json::Map::is_empty));

    let entry = match create!(AuditLog {
        user_id: context.user_id,
        action: &action,
        subject_type: subject_type.as_deref(),
        subject_id: subject_id.as_deref(),
        old_values: old_values.clone(),
        new_values: new_values.clone(),
        ip_address: context.ip_address.as_deref(),
        user_agent: context.user_agent.as_deref(),
        ..
    })
    .await
    {
        Ok(entry) => entry,
        Err(error) => {
            tracing::error!(%error, action, "Failed to persist audit log entry");
            return;
        }
    };

    let actor_name = context.actor_name.clone().unwrap_or_else(|| "System".to_owned());
    let payload = json!({
        "id": entry.id,
        "user_id": entry.user_id,
        "action": action,
        "critical": is_critical(&action),
        "subject_type": subject_type,
        "subject_id": subject_id,
        "old_values": old_values,
        "new_values": new_values,
        "ip_address": context.ip_address,
        "user_agent": context.user_agent,
        "actor_name": actor_name,
        "actor_blockchain_address": context.blockchain_address,
        "created_at": entry.created_at,
    });
    let data_hash = format!("{:x}", Sha256::digest(payload.to_string().as_bytes()));

    if !matches!(laravel::config().app.env, laravel::config::app::Environment::Testing)
        && let Err(error) = (PublishAuditLog {
            audit_log_id: entry.id,
            payload,
            data_hash,
        })
        .dispatch()
        .await
    {
        tracing::error!(%error, audit_log_id = entry.id, "Failed to queue audit log publication");
    }

    if is_critical(&action) {
        let details = build_details(
            &action,
            subject_type.as_deref(),
            subject_id.as_deref(),
            old_values,
            new_values,
        );
        if let Err(error) = crate::services::notifications::audit_event(
            &action,
            &actor_name,
            subject_type.as_deref(),
            subject_id.as_deref(),
            &details,
        )
        .await
        {
            tracing::warn!(%error, action, "Failed to notify administrators about the audit event");
        }
    }
}

/// The sentence an audit notification describes the change with.
fn build_details(
    action: &str,
    subject_type: Option<&str>,
    subject_id: Option<&str>,
    old_values: Option<Value>,
    new_values: Option<Value>,
) -> String {
    let label = action_label(action);
    let mut subject = subject_type.unwrap_or_default().to_owned();
    if let Some(subject_id) = subject_id {
        subject.push_str(&format!(" #{subject_id}"));
    }

    let mut details = if subject.is_empty() {
        label
    } else {
        format!("{label}: {subject}")
    };

    match (old_values, new_values) {
        (Some(old_values), Some(new_values)) => {
            let mut changes = Vec::new();
            if let (Some(old_values), Some(new_values)) = (old_values.as_object(), new_values.as_object()) {
                for (key, new_value) in new_values {
                    let old_value = old_values.get(key).unwrap_or(&Value::Null);
                    if old_value != new_value {
                        changes.push(format!("{key}: {old_value} -> {new_value}"));
                    }
                }
            }
            if !changes.is_empty() {
                details.push_str(&format!(" — {}", changes.join("; ")));
            }
        }
        (None, Some(new_values)) => {
            details.push_str(&format!(" — {new_values}"));
        }
        _ => {}
    }

    details
}

pub fn action_label(action: &str) -> String {
    ACTION_LABELS
        .iter()
        .find_map(|(key, label)| (*key == action).then_some((*label).to_owned()))
        .unwrap_or_else(|| action.replace('_', " "))
}

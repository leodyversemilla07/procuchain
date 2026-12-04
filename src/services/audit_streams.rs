use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::config::services::MultiChainConfig;
use crate::jobs::publish_audit_stream::{PublishAuditStream, StreamTarget};
use crate::models::{DocumentViewLog, ProcurementWorkflowConfig, StageDocumentConfig, UserLoginLog};

pub const DOCUMENT_ACCESS: &str = "document.access";
pub const CONFIG_WORKFLOWS: &str = "config.workflows";
pub const CONFIG_STAGE_DOCS: &str = "config.stage_docs";
pub const USER_LOGIN_SESSIONS: &str = "user.login_sessions";

/// A stream entry, with the key it is stored under and its payload.
pub struct StreamEntry {
    pub key: String,
    pub payload: Value,
}

/// Build the entry that records a document access.
pub fn document_access_entry(view: &DocumentViewLog) -> StreamEntry {
    StreamEntry {
        key: format!("{}-{}-{}", view.file_key, view.user_id, view.viewed_at.as_second()),
        payload: json!({
            "id": view.id,
            "user_id": view.user_id,
            "file_key": view.file_key,
            "pr_number": view.pr_number,
            "procurement_title": view.procurement_title,
            "document_type": view.document_type,
            "stage": view.stage,
            "ip_address": view.ip_address,
            "user_agent": view.user_agent,
            "view_duration": view.view_duration,
            "metadata": view.metadata,
            "viewed_at": view.viewed_at,
        }),
    }
}

/// Build the entry that records a workflow configuration.
pub fn workflow_config_entry(config: &ProcurementWorkflowConfig, updated: bool) -> StreamEntry {
    let key = if updated {
        format!(
            "{}-v{}-{}",
            config.procurement_mode,
            config.id,
            laravel::now().timestamp().as_second()
        )
    } else {
        format!("{}-v{}", config.procurement_mode, config.id)
    };

    StreamEntry {
        key,
        payload: json!({
            "id": config.id,
            "procurement_mode": config.procurement_mode,
            "display_name": config.display_name,
            "description": config.description,
            "stages": config.stages,
            "optional_stages": config.optional_stages,
            "is_active": config.is_active,
            "updated_by": config.updated_by,
        }),
    }
}

/// Build the entry that records a stage document configuration.
pub fn stage_document_config_entry(config: &StageDocumentConfig, updated: bool) -> StreamEntry {
    let key = if updated {
        format!(
            "{}-{}-v{}-{}",
            config.stage,
            config.procurement_mode,
            config.id,
            laravel::now().timestamp().as_second()
        )
    } else {
        format!("{}-{}-v{}", config.stage, config.procurement_mode, config.id)
    };

    StreamEntry {
        key,
        payload: json!({
            "id": config.id,
            "stage": config.stage,
            "procurement_mode": config.procurement_mode,
            "stage_display_name": config.stage_display_name,
            "required_documents": config.required_documents,
            "optional_documents": config.optional_documents,
            "is_active": config.is_active,
            "updated_by": config.updated_by,
        }),
    }
}

/// Build the entry that records a login session.
pub fn login_session_entry(log: &UserLoginLog) -> StreamEntry {
    StreamEntry {
        key: format!(
            "{}-{}",
            log.user_id
                .map(|id| id.to_string())
                .unwrap_or_else(|| "unknown".to_owned()),
            log.login_at.as_second()
        ),
        payload: json!({
            "id": log.id,
            "user_id": log.user_id,
            "ip_address": log.ip_address,
            "user_agent": log.user_agent,
            "device_type": log.device_type,
            "browser": log.browser,
            "platform": log.platform,
            "location": log.location,
            "successful": log.successful,
            "login_at": log.login_at,
            "logout_at": log.logout_at,
        }),
    }
}

/// Queue the immutable copy of a document access record.
pub async fn document_access(view: &DocumentViewLog) {
    let entry = document_access_entry(view);
    publish(DOCUMENT_ACCESS, entry, StreamTarget::DocumentView(view.id)).await;
}

/// Queue the immutable copy of a workflow configuration.
pub async fn workflow_config(config: &ProcurementWorkflowConfig, updated: bool) {
    let entry = workflow_config_entry(config, updated);
    publish(CONFIG_WORKFLOWS, entry, StreamTarget::WorkflowConfig(config.id)).await;
}

/// Queue the immutable copy of a stage document configuration.
pub async fn stage_document_config(config: &StageDocumentConfig, updated: bool) {
    let entry = stage_document_config_entry(config, updated);
    publish(CONFIG_STAGE_DOCS, entry, StreamTarget::StageDocumentConfig(config.id)).await;
}

/// Queue the immutable copy of a login session.
pub async fn login_session(log: &UserLoginLog) {
    let entry = login_session_entry(log);
    publish(USER_LOGIN_SESSIONS, entry, StreamTarget::LoginSession(log.id)).await;
}

async fn publish(stream: &str, entry: StreamEntry, target: StreamTarget) {
    if !laravel::config().section::<MultiChainConfig>().audit_streams_enabled {
        return;
    }

    let data_hash = format!(
        "{:x}",
        Sha256::digest(serde_json::to_string(&entry.payload).unwrap_or_default().as_bytes())
    );

    if let Err(error) = (PublishAuditStream {
        stream: stream.to_owned(),
        key: entry.key,
        payload: entry.payload,
        data_hash,
        target,
    })
    .dispatch()
    .await
    {
        tracing::error!(%error, stream, "Failed to queue audit stream publication");
    }
}

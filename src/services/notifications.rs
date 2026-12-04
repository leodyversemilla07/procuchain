use laravel::model::create;
use laravel::time::Dates;
use serde_json::json;

use crate::models::{Notification, Procurement, User};
use crate::notifications::{
    AuditEventOccurred, BlockchainJobFailed, ProcurementCorrectionSubmitted, ProcurementStageUpdated, deliver,
    procurement_url,
};

pub async fn stage_updated(
    procurement: &Procurement,
    stage: &str,
    current_status: &str,
    document_count: i32,
    next_stage: Option<&str>,
) -> laravel::Result<()> {
    let users = User::query()
        .filter(
            User::role.eq(Some("admin".to_owned()))
                | User::role.eq(Some("bac_chairman".to_owned()))
                | User::role.eq(Some("hope".to_owned())),
        )
        .order_by(User::id)
        .get()
        .await?;
    let stage_name = display_name(stage);
    let next_stage_name = next_stage.map(display_name);
    let timestamp = laravel::now().format("%Y-%m-%dT%H:%M:%SZ");

    for user in &users {
        let url = procurement_url(user, &procurement.pr_number);
        let title = next_stage_name.as_ref().map_or_else(
            || format!("{stage_name} Update"),
            |next_stage| format!("Stage Transition: {stage_name} to {next_stage}"),
        );
        let mut message = format!(
            "The {stage_name} stage has been completed for \"{}\". Current status: {}.",
            procurement.title,
            display_name(current_status),
        );
        if let Some(next_stage) = next_stage_name.as_deref() {
            message.push_str(&format!(" The procurement is moving to the {next_stage} stage."));
        }
        let mut data = json!({
            "title": title,
            "message": message,
            "pr_number": procurement.pr_number,
            "procurement_title": procurement.title,
            "stage_identifier": stage_name,
            "current_status": current_status,
            "timestamp": timestamp,
            "document_count": document_count,
            "action_type": "completed",
            "url": url,
        });
        if let Some(next_stage) = next_stage_name.as_ref() {
            data["next_stage"] = json!(next_stage);
            data["transition_message"] = json!(message);
            data["next_stage_timestamp"] = json!(timestamp);
        }

        create!(Notification {
            user_id: user.id,
            kind: "info",
            data,
            ..
        })
        .await?;
    }

    deliver(
        ProcurementStageUpdated {
            pr_number: procurement.pr_number.clone(),
            procurement_title: procurement.title.clone(),
            stage_identifier: stage_name,
            current_status: current_status.to_owned(),
            timestamp,
            action_type: "completed".to_owned(),
            document_count,
            next_stage: next_stage_name,
        },
        &users,
    )
    .await;

    Ok(())
}

/// Tell the reviewers that a procurement correction was submitted.
pub async fn correction_submitted(
    pr_number: &str,
    procurement_title: &str,
    corrected_by: &str,
    reason: &str,
    changed_fields: Vec<String>,
    correction_txid: Option<String>,
) -> laravel::Result<()> {
    let users = User::query()
        .filter(
            User::role.eq(Some("admin".to_owned()))
                | User::role.eq(Some("bac_chairman".to_owned()))
                | User::role.eq(Some("hope".to_owned())),
        )
        .order_by(User::id)
        .get()
        .await?;
    let timestamp = laravel::now().format("%Y-%m-%dT%H:%M:%SZ");

    for user in &users {
        create!(Notification {
            user_id: user.id,
            kind: "info",
            data: json!({
                "title": format!("Correction Submitted: {pr_number}"),
                "message": format!("{corrected_by} corrected \"{procurement_title}\": {reason}"),
                "pr_number": pr_number,
                "procurement_title": procurement_title,
                "corrected_by": corrected_by,
                "reason": reason,
                "changed_fields": changed_fields,
                "timestamp": timestamp,
                "correction_txid": correction_txid,
                "url": procurement_url(user, pr_number),
            }),
            ..
        })
        .await?;
    }

    deliver(
        ProcurementCorrectionSubmitted {
            pr_number: pr_number.to_owned(),
            procurement_title: procurement_title.to_owned(),
            corrected_by: corrected_by.to_owned(),
            reason: reason.to_owned(),
            changed_fields,
            timestamp,
            correction_txid,
        },
        &users,
    )
    .await;

    Ok(())
}

/// Tell the administrators that a critical audit event happened.
pub async fn audit_event(
    action: &str,
    actor_name: &str,
    subject_type: Option<&str>,
    subject_id: Option<&str>,
    details: &str,
) -> laravel::Result<()> {
    let users = User::query()
        .filter(User::role.eq(Some("admin".to_owned())))
        .order_by(User::id)
        .get()
        .await?;
    let timestamp = laravel::now().format("%Y-%m-%dT%H:%M:%SZ");

    for user in &users {
        create!(Notification {
            user_id: user.id,
            kind: "warning",
            data: json!({
                "title": format!("Audit Event: {}", crate::services::audit_logs::action_label(action)),
                "message": format!("{actor_name} performed {action}. {details}"),
                "action": action,
                "actor_name": actor_name,
                "subject_type": subject_type,
                "subject_id": subject_id,
                "details": details,
                "timestamp": timestamp,
                "url": "/admin/audit-log",
            }),
            ..
        })
        .await?;
    }

    deliver(
        AuditEventOccurred {
            action: action.to_owned(),
            actor_name: actor_name.to_owned(),
            subject_type: subject_type.map(str::to_owned),
            subject_id: subject_id.map(str::to_owned),
            details: details.to_owned(),
            timestamp,
        },
        &users,
    )
    .await;

    Ok(())
}

/// Tell the user who submitted a blockchain write that it failed for good.
pub async fn blockchain_job_failed(
    user_id: Option<i64>,
    operation: &str,
    pr_number: &str,
    job_id: &str,
    error_message: &str,
) -> laravel::Result<()> {
    let Some(user_id) = user_id else {
        return Ok(());
    };
    let Some(user) = User::query().filter(User::id.eq(user_id)).first().await? else {
        return Ok(());
    };

    create!(Notification {
        user_id: user.id,
        kind: "error",
        data: json!({
            "title": format!("Blockchain Write Failed: {pr_number}"),
            "message": format!("The {} failed permanently. Please re-submit the action.", operation_label(operation)),
            "pr_number": pr_number,
            "operation": operation,
            "job_id": job_id,
            "error_message": error_message,
            "timestamp": laravel::now().format("%Y-%m-%dT%H:%M:%SZ"),
            "url": procurement_url(&user, pr_number),
        }),
        ..
    })
    .await?;

    deliver(
        BlockchainJobFailed {
            operation: operation.to_owned(),
            pr_number: pr_number.to_owned(),
            job_id: job_id.to_owned(),
            error_message: error_message.to_owned(),
        },
        std::slice::from_ref(&user),
    )
    .await;

    Ok(())
}

fn display_name(value: &str) -> String {
    value
        .split(['_', '-'])
        .map(|word| {
            let mut characters = word.chars();
            characters.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + characters.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn operation_label(operation: &str) -> &'static str {
    crate::notifications::operation_label(operation)
}

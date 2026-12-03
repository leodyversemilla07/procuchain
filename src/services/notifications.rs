use laravel::model::create;
use laravel::time::Dates;
use serde_json::json;

use crate::models::{Notification, Procurement, User};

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

    for user in users {
        let url = procurement_url(&user, &procurement.pr_number);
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

fn procurement_url(user: &User, pr_number: &str) -> String {
    match user.role.as_deref() {
        Some("bac_secretariat") => format!("/bac-secretariat/procurements-list/{pr_number}"),
        Some("bac_chairman") => format!("/bac-chairman/procurements-list/{pr_number}"),
        Some("hope") => format!("/hope/procurements-list/{pr_number}"),
        Some("admin") => format!("/admin/procurements-list/{pr_number}"),
        _ => format!("/procurements-list/{pr_number}"),
    }
}

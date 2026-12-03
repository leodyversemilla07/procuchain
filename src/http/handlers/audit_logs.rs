use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::{Timestamp, civil::Date};
use serde::Serialize;
use serde_json::json;
use std::collections::{HashMap, HashSet};

use crate::models::{AuditLog, AuditLogPolicy, User};
use crate::services::audit_logs::action_label;

#[laravel::query]
pub struct AuditLogFilters {
    #[validate(max_length(100))]
    action: Option<String>,
    #[validate(min_value(1))]
    user_id: Option<i64>,
    #[validate(date_format("%Y-%m-%d"))]
    date_from: Option<String>,
    #[validate(date_format("%Y-%m-%d"))]
    date_to: Option<String>,
}

#[derive(Serialize)]
struct AuditEntry {
    id: i64,
    action: String,
    action_label: String,
    critical: bool,
    subject_type: Option<String>,
    subject_id: Option<String>,
    old_values: Option<serde_json::Value>,
    new_values: Option<serde_json::Value>,
    ip_address: Option<String>,
    user_agent: Option<String>,
    created_at: Timestamp,
    actor: Option<serde_json::Value>,
}

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<AuditLogFilters>,
) -> laravel::Result<Page> {
    actor.authorize(AuditLogPolicy::view, ()).await?;

    let from = date_start(filters.date_from.as_deref())?;
    let until = date_after(filters.date_to.as_deref())?;
    let logs: Paginator<AuditLog> = AuditLog::query()
        .filter(filters.action.as_ref().map(|action| AuditLog::action.eq(action)))
        .filter(filters.user_id.map(|user_id| AuditLog::user_id.eq(Some(user_id))))
        .filter(from.map(|date| AuditLog::created_at.ge(date)))
        .filter(until.map(|date| AuditLog::created_at.lt(date)))
        .order_by(AuditLog::created_at.desc())
        .order_by(AuditLog::id.desc())
        .paginate(50)
        .await?
        .with_query_string();

    let user_ids: Vec<i64> = logs
        .items()
        .iter()
        .filter_map(|log| log.user_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let users = if user_ids.is_empty() {
        Vec::new()
    } else {
        User::query().filter(User::id.is_in(&user_ids)).get().await?
    };
    let users: HashMap<i64, User> = users.into_iter().map(|user| (user.id, user)).collect();
    let logs = logs.map(|log| {
        let user = log.user_id.and_then(|id| users.get(&id));
        AuditEntry {
            id: log.id,
            action_label: action_label(&log.action),
            critical: crate::services::audit_logs::is_critical(&log.action),
            action: log.action,
            subject_type: log.subject_type,
            subject_id: log.subject_id,
            old_values: log.old_values,
            new_values: log.new_values,
            ip_address: log.ip_address,
            user_agent: log.user_agent,
            created_at: log.created_at,
            actor: user.map(|user| json!({"id": user.id, "name": user.name, "email": user.email})),
        }
    });
    let distinct_actions = AuditLog::query()
        .distinct()
        .order_by(AuditLog::action)
        .pluck::<_, String>(AuditLog::action)
        .await?;

    Ok(inertia::render(
        "admin/audit-log",
        props! {
            logs,
            distinctActions => distinct_actions,
            filters => json!({
                "action": filters.action,
                "user_id": filters.user_id.map(|id| id.to_string()),
                "date_from": filters.date_from,
                "date_to": filters.date_to,
            }),
        },
    ))
}

fn date_start(value: Option<&str>) -> laravel::Result<Option<Timestamp>> {
    value
        .map(|value| -> laravel::Result<Timestamp> {
            let date: Date = value.parse().map_err(|_| laravel::abort(422))?;
            Ok(date.at(0, 0, 0, 0).in_tz("UTC")?.timestamp())
        })
        .transpose()
}

fn date_after(value: Option<&str>) -> laravel::Result<Option<Timestamp>> {
    value
        .map(|value| -> laravel::Result<Timestamp> {
            let date: Date = value.parse().map_err(|_| laravel::abort(422))?;
            Ok(date.at(0, 0, 0, 0).in_tz("UTC")?.plus(1.days()).timestamp())
        })
        .transpose()
}

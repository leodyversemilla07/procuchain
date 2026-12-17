use laravel::auth::Authenticated;
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Notification, User};
use crate::services::audit_logs;

#[laravel::query]
pub struct NotificationFilters {
    #[validate(one_of(["all", "read", "unread"]))]
    filter: Option<String>,
    cursor: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<NotificationFilters>,
) -> laravel::Result<Response> {
    if user.has_role_name("bac_secretariat").await? {
        return Ok(Redirect::to(user.dashboard_path().await?).into_response());
    }

    let filter = filters.filter.as_deref().unwrap_or("all");
    let paginator = match filter {
        "unread" => {
            Notification::query()
                .filter(Notification::user_id.eq(user.id) & Notification::read_at.is_null())
                .order_by(Notification::created_at.desc())
                .order_by(Notification::id.desc())
                .cursor_paginate(15)
                .await?
        }
        "read" => {
            Notification::query()
                .filter(Notification::user_id.eq(user.id) & Notification::read_at.is_not_null())
                .order_by(Notification::created_at.desc())
                .order_by(Notification::id.desc())
                .cursor_paginate(15)
                .await?
        }
        _ => {
            Notification::query()
                .filter(Notification::user_id.eq(user.id))
                .order_by(Notification::created_at.desc())
                .order_by(Notification::id.desc())
                .cursor_paginate(15)
                .await?
        }
    }
    .with_query_string();
    let next_cursor = paginator.next_cursor();
    let has_more = paginator.has_more_pages();
    let notifications = paginator.items().iter().map(notification_payload).collect::<Vec<_>>();
    let unread_count = Notification::query()
        .filter(Notification::user_id.eq(user.id) & Notification::read_at.is_null())
        .count()
        .await?;
    let page = if filters.cursor.is_some() {
        inertia::render(
            "notifications",
            props! {
                notifications => inertia::merge(notifications),
                next_cursor,
                has_more,
                unread_count,
                filter,
            },
        )
    } else {
        inertia::render(
            "notifications",
            props! {
                notifications,
                next_cursor,
                has_more,
                unread_count,
                filter,
            },
        )
    };

    Ok(page.into_response())
}

pub async fn mark_as_read(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    let mut notification = Notification::query()
        .filter(Notification::id.eq(id) & Notification::user_id.eq(user.id))
        .first()
        .await?
        .or_abort(404)?;

    if notification.read_at.is_none() {
        update!(notification {
            read_at: laravel::now()
        })
        .await?;
    }

    audit_logs::record(
        "security.notification_read",
        Some("notification"),
        Some(&id.to_string()),
        None,
        None,
    )
    .await;

    Ok(Redirect::back().with("status", "Notification marked as read."))
}

pub async fn mark_all_as_read(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(Notification::query().filter(
        Notification::user_id.eq(user.id) & Notification::read_at.is_null()
    ) {
        read_at: laravel::now(),
    })
    .await?;

    audit_logs::record(
        "security.notifications_all_read",
        Some("notification"),
        Some("all"),
        None,
        None,
    )
    .await;

    Ok(Redirect::back().with("status", "All notifications marked as read."))
}

fn notification_payload(notification: &Notification) -> Value {
    json!({
        "id": notification.id,
        "type": notification.kind,
        "data": notification.data,
        "read_at": notification.read_at,
        "created_at": notification.created_at,
        "updated_at": notification.updated_at,
    })
}

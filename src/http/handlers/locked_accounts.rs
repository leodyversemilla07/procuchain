use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AccountLockPolicy, User};
use crate::services::{account_lockout_notifications, audit_logs};

#[laravel::input]
#[validate(authenticated)]
pub struct LockAccount {
    #[validate(required, max_length(255))]
    reason: String,
    #[validate(min_value(1), max_value(168))]
    duration_hours: Option<i32>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkAccountAction {
    #[validate(required, min_items(1), distinct)]
    account_ids: Vec<i64>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(AccountLockPolicy::manage, ()).await?;
    let accounts = User::query()
        .filter(User::account_locked.eq(true))
        .filter(User::locked_at.is_not_null())
        .order_by(User::locked_at.desc())
        .get()
        .await?;
    let locked_accounts: Vec<_> = accounts
        .iter()
        .map(|user| {
            serde_json::json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "role": user.role,
                "account_locked": user.account_locked,
                "is_currently_locked": user.is_currently_locked(),
                "two_factor_enabled": user.has_two_factor(),
                "two_factor_enabled_at": user.two_factor.as_ref().map(|credentials| credentials.enabled_at().format("%Y-%m-%d %H:%M:%S")),
                "locked_at": user.locked_at.map(|date| date.format("%Y-%m-%d %H:%M:%S")),
                "lock_expires_at": user.lock_expires_at.map(|date| date.format("%Y-%m-%d %H:%M:%S")),
                "failed_login_attempts": user.failed_login_attempts,
                "last_failed_login_at": user.last_failed_login_at.map(|date| date.format("%Y-%m-%d %H:%M:%S")),
                "locked_reason": user.locked_reason,
                "lock_time_remaining": user.lock_time_remaining(),
            })
        })
        .collect();

    Ok(inertia::render(
        "admin/locked-accounts",
        props! { "lockedAccounts" => locked_accounts },
    ))
}

pub async fn lock(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<LockAccount>,
) -> laravel::Result<Redirect> {
    actor.authorize(AccountLockPolicy::manage, ()).await?;
    if actor.id == id {
        return Ok(Redirect::back().with("error", "You cannot lock your own account."));
    }

    let mut user = User::query().find_or_fail(id).await?;
    let duration = form.duration_hours.unwrap_or(24);
    update!(user {
        account_locked: true,
        locked_at: Some(laravel::now()),
        lock_expires_at: Some(laravel::now().plus(duration.hours())),
        locked_reason: Some(form.reason.clone()),
    })
    .await?;
    account_lockout_notifications::send_locked(&user, &form.reason, &format!("{duration} hours")).await;
    audit_logs::record(
        "account.locked",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        Some(json!({"email": user.email, "reason": form.reason, "duration_hours": duration})),
    )
    .await;
    tracing::warn!(
        user_id = id,
        actor_id = actor.id,
        duration_hours = duration,
        "Admin locked a user account"
    );

    Ok(Redirect::back().with("status", "Account locked successfully."))
}

pub async fn unlock(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    actor.authorize(AccountLockPolicy::manage, ()).await?;
    let mut user = User::query().find_or_fail(id).await?;
    let was_locked = user.account_locked;
    let reason = "Manually unlocked by admin";
    clear_lock(&mut user).await?;
    if was_locked {
        account_lockout_notifications::send_unlocked(&user, reason, false, &actor.name).await;
        audit_logs::record(
            "account.unlocked",
            Some("user"),
            Some(&user.id.to_string()),
            None,
            Some(json!({"email": user.email, "reason": reason})),
        )
        .await;
    }
    tracing::info!(user_id = id, actor_id = actor.id, "Admin unlocked a user account");

    Ok(Redirect::back().with("status", "Account unlocked and failed login attempts reset."))
}

pub async fn reset_attempts(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    actor.authorize(AccountLockPolicy::manage, ()).await?;
    let mut user = User::query().find_or_fail(id).await?;
    let previous_attempts = user.failed_login_attempts;
    update!(user {
        failed_login_attempts: 0,
        last_failed_login_at: None,
    })
    .await?;
    audit_logs::record(
        "account.attempts_reset",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        Some(json!({"email": user.email, "previous_attempts": previous_attempts})),
    )
    .await;

    Ok(Redirect::back().with("status", "Failed login attempts reset."))
}

pub async fn bulk_unlock(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<BulkAccountAction>,
) -> laravel::Result<Redirect> {
    actor.authorize(AccountLockPolicy::manage, ()).await?;
    let selected_ids = existing_account_ids(&form.account_ids).await?;
    let selected_ids: Vec<_> = selected_ids.into_iter().filter(|id| *id != actor.id).collect();
    let locked_users = if selected_ids.is_empty() {
        Vec::new()
    } else {
        User::query()
            .filter(User::id.is_in(&selected_ids))
            .filter(User::account_locked.eq(true))
            .get()
            .await?
    };

    db::transaction(async |_| {
        for id in &selected_ids {
            update!(User::query().filter(User::id.eq(*id)) {
                account_locked: false,
                locked_at: None,
                lock_expires_at: None,
                failed_login_attempts: 0,
                last_failed_login_at: None,
                locked_reason: None,
            })
            .await?;
        }
        Ok(())
    })
    .await?;
    for user in &locked_users {
        account_lockout_notifications::send_unlocked(user, "Bulk unlocked by administrator", false, &actor.name).await;
    }
    if !locked_users.is_empty() {
        let ids: Vec<_> = locked_users.iter().map(|user| user.id).collect();
        audit_logs::record(
            "account.bulk_unlocked",
            Some("user"),
            None,
            None,
            Some(json!({"account_ids": ids, "success_count": locked_users.len()})),
        )
        .await;
    }

    Ok(Redirect::back().with("status", format!("{} accounts unlocked.", selected_ids.len())))
}

pub async fn bulk_reset_attempts(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<BulkAccountAction>,
) -> laravel::Result<Redirect> {
    actor.authorize(AccountLockPolicy::manage, ()).await?;
    let selected_ids = existing_account_ids(&form.account_ids).await?;

    db::transaction(async |_| {
        for id in &selected_ids {
            update!(User::query().filter(User::id.eq(*id)) {
                failed_login_attempts: 0,
                last_failed_login_at: None,
            })
            .await?;
        }
        Ok(())
    })
    .await?;
    audit_logs::record(
        "account.bulk_attempts_reset",
        Some("user"),
        None,
        None,
        Some(json!({"account_ids": selected_ids.clone(), "success_count": selected_ids.len()})),
    )
    .await;

    Ok(Redirect::back().with(
        "status",
        format!("Failed login attempts reset for {} accounts.", selected_ids.len()),
    ))
}

async fn clear_lock(user: &mut User) -> laravel::Result<()> {
    update!(user {
        account_locked: false,
        locked_at: None,
        lock_expires_at: None,
        failed_login_attempts: 0,
        last_failed_login_at: None,
        locked_reason: None,
    })
    .await
}

async fn existing_account_ids(ids: &[i64]) -> laravel::Result<Vec<i64>> {
    let users = User::query().get().await?;
    let selected: Vec<_> = users
        .iter()
        .filter(|user| ids.contains(&user.id))
        .map(|user| user.id)
        .collect();
    if selected.len() != ids.len() {
        laravel::validation::invalid!(account_ids => "One or more selected accounts do not exist.");
    }
    Ok(selected)
}

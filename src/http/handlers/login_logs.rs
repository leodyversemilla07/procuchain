use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{LoginLogPolicy, User, UserLoginLog};

#[laravel::query]
pub struct RecentLogins {
    limit: Option<i64>,
}

/// The admin login history page.
pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(LoginLogPolicy::view, ()).await?;

    Ok(inertia::render(
        "admin/login-logs",
        props! {
            "recentLogins" => recent_logins(50).await?,
            "statistics" => login_statistics().await?,
            "suspiciousActivities" => suspicious_activities().await?,
        },
    ))
}

/// The most recent login attempts, newest first.
pub async fn recent(
    Authenticated(actor): Authenticated<User>,
    Query(filter): Query<RecentLogins>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(LoginLogPolicy::view, ()).await?;
    let limit = filter.limit.unwrap_or(50).clamp(1, 200) as u64;

    Ok(Json(json!({
        "success": true,
        "data": recent_logins(limit).await?,
    })))
}

/// Aggregated login counts for the admin dashboard.
pub async fn statistics(Authenticated(actor): Authenticated<User>) -> laravel::Result<Json<Value>> {
    actor.authorize(LoginLogPolicy::view, ()).await?;

    Ok(Json(json!({
        "success": true,
        "data": login_statistics().await?,
    })))
}

/// Failed attempts and addresses with repeated failures in the last day.
pub async fn suspicious(Authenticated(actor): Authenticated<User>) -> laravel::Result<Json<Value>> {
    actor.authorize(LoginLogPolicy::view, ()).await?;

    Ok(Json(json!({
        "success": true,
        "data": suspicious_activities().await?,
    })))
}

async fn recent_logins(limit: u64) -> laravel::Result<Vec<Value>> {
    let logs = UserLoginLog::query()
        .order_by(UserLoginLog::login_at.desc())
        .limit(limit)
        .get()
        .await?;

    login_log_payloads(logs).await
}

async fn suspicious_activities() -> laravel::Result<Vec<Value>> {
    let since = laravel::now().minus(24.hours()).timestamp();

    let failures = UserLoginLog::query()
        .filter(UserLoginLog::login_at.ge(since))
        .filter(UserLoginLog::successful.eq(false))
        .get()
        .await?;

    let mut attempts_per_ip: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for failure in &failures {
        *attempts_per_ip.entry(failure.ip_address.clone()).or_default() += 1;
    }

    let repeated: Vec<String> = attempts_per_ip
        .iter()
        .filter(|(_, attempts)| **attempts >= 3)
        .map(|(ip, _)| ip.clone())
        .collect();

    let logs = UserLoginLog::query()
        .filter(UserLoginLog::login_at.ge(since))
        .filter(UserLoginLog::successful.eq(false) | UserLoginLog::ip_address.is_in(&repeated))
        .order_by(UserLoginLog::login_at.desc())
        .limit(50)
        .get()
        .await?;

    login_log_payloads(logs).await
}

async fn login_statistics() -> laravel::Result<Value> {
    let now = laravel::now();
    let today = now.start_of_day()?.timestamp();
    let week_start = start_of_week(&now)?.timestamp();
    let month_start = now.first_of_month()?.timestamp();

    let total_logins = UserLoginLog::query().count().await?;
    let successful_logins = UserLoginLog::query()
        .filter(UserLoginLog::successful.eq(true))
        .count()
        .await?;
    let failed_logins = UserLoginLog::query()
        .filter(UserLoginLog::successful.eq(false))
        .count()
        .await?;
    let unique_users: Option<i64> = laravel::db::table("user_login_logs")
        .filter(laravel::db::col("user_id").is_not_null())
        .select((laravel::db::col("user_id").count_distinct().alias("unique_users"),))
        .value("unique_users")
        .await?;
    let unique_users = unique_users.unwrap_or(0);
    let today_logins = UserLoginLog::query()
        .filter(UserLoginLog::login_at.ge(today))
        .count()
        .await?;
    let this_week_logins = UserLoginLog::query()
        .filter(UserLoginLog::login_at.ge(week_start))
        .count()
        .await?;
    let this_month_logins = UserLoginLog::query()
        .filter(UserLoginLog::login_at.ge(month_start))
        .count()
        .await?;
    let failed_today = UserLoginLog::query()
        .filter(UserLoginLog::login_at.ge(today))
        .filter(UserLoginLog::successful.eq(false))
        .count()
        .await?;

    Ok(json!({
        "total_logins": total_logins,
        "successful_logins": successful_logins,
        "failed_logins": failed_logins,
        "unique_users": unique_users,
        "today_logins": today_logins,
        "this_week_logins": this_week_logins,
        "this_month_logins": this_month_logins,
        "failed_today": failed_today,
    }))
}

async fn login_log_payloads(logs: Vec<UserLoginLog>) -> laravel::Result<Vec<Value>> {
    let user_ids: Vec<i64> = logs
        .iter()
        .filter_map(|log| log.user_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();

    let users = if user_ids.is_empty() {
        Vec::new()
    } else {
        User::query().filter(User::id.is_in(&user_ids)).get().await?
    };

    let users: std::collections::HashMap<i64, &User> = users.iter().map(|user| (user.id, user)).collect();

    Ok(logs
        .into_iter()
        .map(|log| {
            let user = log.user_id.and_then(|id| users.get(&id));

            json!({
                "id": log.id,
                "user_id": log.user_id,
                "user": user.map(|user| json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "role": user.role,
                    "primary_role": user.role,
                    "two_factor_enabled": user.has_two_factor(),
                    "two_factor_enabled_at": user.two_factor.as_ref().map(|credentials| credentials.enabled_at().format("%Y-%m-%d %H:%M:%S")),
                })),
                "ip_address": log.ip_address,
                "user_agent": log.user_agent,
                "device_type": log.device_type,
                "browser": log.browser,
                "platform": log.platform,
                "location": log.location,
                "successful": log.successful,
                "login_at": log.login_at,
                "logout_at": log.logout_at,
            })
        })
        .collect())
}

fn start_of_week(now: &laravel::time::ZonedDateTime) -> laravel::Result<laravel::time::ZonedDateTime> {
    let weekday: i32 = now.format("%u").parse().unwrap_or(1);

    Ok(now.start_of_day()?.minus((weekday - 1).days()))
}

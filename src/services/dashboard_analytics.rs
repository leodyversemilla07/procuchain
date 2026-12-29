use std::collections::BTreeMap;

use laravel::db::{self, Driver, col};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan, civil::Date};
use serde_json::{Value, json};

use crate::models::User;

pub async fn user_activity() -> laravel::Result<Value> {
    let driver = db::default_connection()?.driver();
    let now = laravel::now();
    let current_start: Timestamp = now.minus(30.days()).into();
    let previous_start: Timestamp = now.minus(60.days()).into();
    let current_active_users = active_users_since(current_start).await?;
    let previous_active_users = active_users_between(previous_start, current_start).await?;

    let logins = db::table("user_login_logs").filter(col("login_at").ge(current_start));
    let total_logins = logins.clone().count().await?;
    let successful_logins = logins.clone().filter(col("successful").eq(true)).count().await?;
    let failed_logins = total_logins.saturating_sub(successful_logins);
    let success_rate = percentage(successful_logins, total_logins);

    let daily_logins: Vec<(Date, u64)> = db::table("user_login_logs")
        .filter(col("login_at").ge(current_start))
        .select((col("login_at").date().alias("date"), col("*").count().alias("logins")))
        .group_by([col("login_at").date()])
        .order_by(col("login_at").date())
        .get()
        .await?;
    let daily_login_trend: BTreeMap<String, u64> = daily_logins
        .into_iter()
        .map(|(date, count)| (date.to_string(), count))
        .collect();

    let hour_expression = match driver {
        Driver::Sqlite => db::raw!("CAST(strftime('%H', login_at) AS INTEGER)"),
        _ => db::raw!("CAST(EXTRACT(HOUR FROM login_at) AS INTEGER)"),
    };
    let peak_hours: Vec<(i32, u64)> = db::table("user_login_logs")
        .filter(col("login_at").ge(current_start))
        .select((hour_expression.clone().alias("hour"), col("*").count().alias("count")))
        .group_by([hour_expression.clone()])
        .order_by(col("count").desc())
        .limit(3)
        .get()
        .await?;
    let peak_hours = peak_hours
        .into_iter()
        .map(|(hour, count)| {
            json!({
                "hour": hour,
                "count": count,
                "formatted_hour": format!("{hour:02}:00 - {hour:02}:59"),
            })
        })
        .collect::<Vec<_>>();

    let roles: Vec<(String, u64)> = db::table("user_login_logs")
        .join("users", col("users.id").eq(col("user_login_logs.user_id")))
        .filter(col("user_login_logs.login_at").ge(current_start))
        .filter(col("users.role").is_not_null())
        .select((col("users.role"), col("user_login_logs.id").count().alias("logins")))
        .group_by(["users.role"])
        .order_by(col("logins").desc())
        .get()
        .await?;
    let role_activity: BTreeMap<String, u64> = roles.into_iter().collect();

    let daily_active_users: Vec<(Date, u64)> = db::table("user_login_logs")
        .filter(col("login_at").ge(current_start))
        .filter(col("successful").eq(true))
        .select((
            col("login_at").date().alias("date"),
            col("user_id").count_distinct().alias("active_users"),
        ))
        .group_by([col("login_at").date()])
        .order_by(col("login_at").date())
        .get()
        .await?;
    let daily_activity = daily_active_users
        .into_iter()
        .map(|(date, active_users)| json!({ "date": date.to_string(), "active_users": active_users }))
        .collect::<Vec<_>>();

    let session_breakdown: Vec<(i32, u64)> = db::table("user_login_logs")
        .filter(col("login_at").ge(current_start))
        .filter(col("successful").eq(true))
        .select((
            hour_expression.clone().alias("hour"),
            col("*").count().alias("sessions"),
        ))
        .group_by([hour_expression])
        .order_by(col("hour"))
        .get()
        .await?;
    let session_breakdown: BTreeMap<String, u64> = session_breakdown
        .into_iter()
        .map(|(hour, count)| (format!("{hour:02}"), count))
        .collect();
    let active_sessions = logins
        .clone()
        .filter(col("successful").eq(true) & col("logout_at").is_null())
        .count()
        .await?;
    let average_session_duration = if driver == Driver::Sqlite {
        db::table("user_login_logs")
            .select((
                db::raw!("COALESCE(AVG((julianday(logout_at) - julianday(login_at)) * 24 * 60), 0)")
                    .alias("average_session_duration"),
            ))
            .filter(col("login_at").ge(current_start))
            .filter(col("successful").eq(true))
            .filter(col("logout_at").is_not_null())
            .filter(db::raw!("julianday(logout_at) > julianday(login_at)"))
            .filter(db::raw!("julianday(logout_at) <= julianday(login_at) + 8.0 / 24.0"))
            .value::<f64>("average_session_duration")
            .await?
            .unwrap_or_default()
    } else {
        db::table("user_login_logs")
            .select((
                db::raw!("COALESCE(AVG(EXTRACT(EPOCH FROM (logout_at - login_at)) / 60), 0)::DOUBLE PRECISION")
                    .alias("average_session_duration"),
            ))
            .filter(col("login_at").ge(current_start))
            .filter(col("successful").eq(true))
            .filter(col("logout_at").is_not_null())
            .filter(db::raw!("logout_at > login_at"))
            .filter(db::raw!("logout_at <= login_at + INTERVAL '8 hours'"))
            .value::<f64>("average_session_duration")
            .await?
            .unwrap_or_default()
    };

    let suspicious_ip_count = db::table("user_login_logs")
        .filter(col("login_at").ge(current_start))
        .filter(col("successful").eq(false))
        .select((col("ip_address"), col("*").count().alias("failed_attempts")))
        .group_by(["ip_address"])
        .having(col("*").count().ge(5))
        .get::<(String, u64)>()
        .await?
        .len();

    let user_count = User::query().count().await?;
    let two_factor_count = User::query().filter(User::two_factor.is_not_null()).count().await?;
    let failed_login_rate = percentage(failed_logins, total_logins);

    Ok(json!({
        "overview": {
            "total_active_users": current_active_users,
            "growth_rate": growth_rate(current_active_users, previous_active_users),
        },
        "login_patterns": {
            "total_logins": total_logins,
            "successful_logins": successful_logins,
            "failed_logins": failed_logins,
            "success_rate": success_rate,
            "peak_hours": peak_hours,
            "daily_login_trend": daily_login_trend,
        },
        "role_activity": role_activity,
        "session_analytics": {
            "average_session_duration": average_session_duration,
            "total_sessions": successful_logins,
            "active_sessions": active_sessions,
            "session_breakdown_by_hour": session_breakdown,
        },
        "security_metrics": {
            "security_score": percentage(successful_logins, total_logins),
            "failed_login_rate": failed_login_rate,
            "suspicious_ip_count": suspicious_ip_count,
            "two_factor_adoption_rate": percentage(two_factor_count, user_count),
        },
        "daily_activity": daily_activity,
        "generated_at": now.format("%Y-%m-%dT%H:%M:%SZ"),
    }))
}

async fn active_users_since(since: Timestamp) -> laravel::Result<u64> {
    let active_users = db::table("user_login_logs")
        .filter(col("login_at").ge(since))
        .filter(col("successful").eq(true))
        .select((col("user_id").count_distinct().alias("active_users"),))
        .value::<u64>("active_users")
        .await?;

    Ok(active_users.unwrap_or_default())
}

async fn active_users_between(start: Timestamp, end: Timestamp) -> laravel::Result<u64> {
    let active_users = db::table("user_login_logs")
        .filter(col("login_at").ge(start) & col("login_at").lt(end))
        .filter(col("successful").eq(true))
        .select((col("user_id").count_distinct().alias("active_users"),))
        .value::<u64>("active_users")
        .await?;

    Ok(active_users.unwrap_or_default())
}

fn percentage(value: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (value as f64 / total as f64 * 10_000.0).round() / 100.0
    }
}

fn growth_rate(current: u64, previous: u64) -> f64 {
    if previous == 0 {
        0.0
    } else {
        ((current as f64 - previous as f64) / previous as f64 * 10_000.0).round() / 100.0
    }
}

use laravel::model::create;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde_json::{Value, json};

use crate::config::services::IntegrityConfig;
use crate::mail::{DigestViolation, EmailFieldDifference, IntegrityBreachEmail, IntegrityDigestEmail};
use crate::models::{IntegrityViolationLog, Notification, User};
use crate::services::notification_preferences;

pub fn display_name(kind: &str) -> String {
    match kind {
        "hash_mismatch" => "Hash Mismatch",
        "content_mismatch" => "Content Mismatch",
        "user_address_tampered" => "User Address Tampered",
        "unauthorized_publisher" => "Unauthorized Publisher",
        "row_deleted" => "Row Deleted",
        "unauthorized_record" => "Unauthorized Record",
        "digest_summary" => "Daily Digest",
        _ => kind,
    }
    .split('_')
    .map(|word| {
        let mut characters = word.chars();
        characters.next().map_or_else(String::new, |first| {
            first.to_uppercase().collect::<String>() + characters.as_str()
        })
    })
    .collect::<Vec<_>>()
    .join(" ")
}

fn severity_rank(severity: &str) -> u8 {
    match severity {
        "critical" => 4,
        "high" => 3,
        "medium" => 2,
        "low" => 1,
        _ => 0,
    }
}

fn severity_label(severity: &str) -> String {
    let mut characters = severity.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + characters.as_str()
    })
}

fn action_url() -> String {
    format!(
        "{}/admin/integrity-breaches",
        laravel::config().app.url.trim_end_matches('/')
    )
}

async fn recipients() -> laravel::Result<Vec<User>> {
    User::query()
        .filter(
            User::role.eq(Some("admin".to_owned()))
                | User::role.eq(Some("bac_chairman".to_owned()))
                | User::role.eq(Some("hope".to_owned())),
        )
        .order_by(User::id)
        .get()
        .await
}

fn field_differences(value: Option<&Value>) -> Vec<EmailFieldDifference> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|difference| EmailFieldDifference {
            field: difference["field"].as_str().unwrap_or("unknown").to_owned(),
            old_value: display_value(&difference["old_value"]),
            new_value: display_value(&difference["new_value"]),
        })
        .collect()
}

fn display_value(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(value) => value.clone(),
        value => serde_json::to_string(value).unwrap_or_default(),
    }
}

fn detected_at(violation: &IntegrityViolationLog) -> String {
    violation.created_at.format("%B %-d, %Y at %-I:%M %p")
}

fn run_id(violation: &IntegrityViolationLog) -> String {
    violation
        .verification_run_id
        .clone()
        .unwrap_or_else(|| "unknown".to_owned())
}

fn txid(violation: &IntegrityViolationLog) -> String {
    violation.txid.clone().unwrap_or_else(|| "N/A".to_owned())
}

pub async fn notify_breach(violation: &IntegrityViolationLog) -> laravel::Result<()> {
    let users = recipients().await?;
    if users.is_empty() {
        return Ok(());
    }

    let app_config = laravel::config();
    let config = app_config.section::<IntegrityConfig>();
    let email_allowed =
        config.breach_email_enabled && severity_rank(&violation.severity) >= severity_rank(&config.breach_min_severity);
    let recently_notified = if email_allowed && config.breach_cooldown_hours > 0 {
        let cutoff: Timestamp = laravel::now().minus(config.breach_cooldown_hours.hours()).into();
        let minimum_rank = severity_rank(&config.breach_min_severity);
        let notifiable_severities = ["critical", "high", "medium", "low"]
            .into_iter()
            .filter(|severity| severity_rank(severity) >= minimum_rank)
            .map(str::to_owned)
            .collect::<Vec<_>>();
        IntegrityViolationLog::query()
            .filter(IntegrityViolationLog::stream.eq(violation.stream.as_str()))
            .filter(IntegrityViolationLog::stream_key.eq(violation.stream_key.as_str()))
            .filter(IntegrityViolationLog::violation_type.eq(violation.violation_type.as_str()))
            .filter(IntegrityViolationLog::severity.is_in(&notifiable_severities))
            .filter(IntegrityViolationLog::id.lt(violation.id))
            .filter(IntegrityViolationLog::created_at.ge(cutoff))
            .exists()
            .await?
    } else {
        false
    };

    let display = display_name(&violation.violation_type);
    let label = severity_label(&violation.severity);
    let url = action_url();
    let field_differences = field_differences(violation.field_differences.as_ref());

    for user in users {
        let kind = if severity_rank(&violation.severity) >= 3 {
            "warning"
        } else {
            "info"
        };
        create!(Notification {
            user_id: user.id,
            kind,
            data: json!({
                "title": format!("Integrity Breach: {display}"),
                "message": format!(
                    "Breach detected in {} for PR {}. Severity: {}.",
                    violation.stream, violation.stream_key, label
                ),
                "breach_type": violation.violation_type,
                "stream": violation.stream,
                "stream_key": violation.stream_key,
                "txid": violation.txid,
                "severity": violation.severity,
                "record_id": violation.record_id,
                "verification_run_id": violation.verification_run_id,
                "is_digest": false,
                "action_type": "integrity_breach",
                "url": url,
            }),
            ..
        })
        .await?;

        if email_allowed
            && !recently_notified
            && notification_preferences::is_enabled(&user, "integrity_breach", "email")
        {
            let email = IntegrityBreachEmail {
                recipient_name: user.name.clone(),
                display_name: display.clone(),
                severity: violation.severity.clone(),
                severity_label: label.clone(),
                stream: violation.stream.clone(),
                stream_key: violation.stream_key.clone(),
                txid: txid(violation),
                run_id: run_id(violation),
                detected_at: detected_at(violation),
                field_differences: field_differences.clone(),
                action_url: url.clone(),
                repair_command: format!(
                    "./procuchain blockchain:audit --pr={} --repair --source=manual",
                    violation.stream_key
                ),
            };
            if let Err(error) = laravel::mail::to(&user.email).send(email).await {
                tracing::error!(user_id = user.id, %error, "Failed to send integrity breach notification");
            }
        }
    }

    Ok(())
}

pub async fn send_daily_digest(lookback_days: i64) -> laravel::Result<()> {
    let app_config = laravel::config();
    let config = app_config.section::<IntegrityConfig>();
    if !config.breach_digest_enabled {
        tracing::info!("Integrity breach digest is disabled; skipping");
        return Ok(());
    }

    let day = laravel::now().minus(lookback_days.days());
    let start: Timestamp = day.start_of_day()?.into();
    let end: Timestamp = day.plus(1.days()).start_of_day()?.into();
    let violations = IntegrityViolationLog::query()
        .filter(IntegrityViolationLog::created_at.ge(start))
        .filter(IntegrityViolationLog::created_at.lt(end))
        .order_by(IntegrityViolationLog::severity.desc())
        .order_by(IntegrityViolationLog::created_at.desc())
        .order_by(IntegrityViolationLog::id.desc())
        .get()
        .await?;

    if violations.is_empty() {
        tracing::info!(date = %day.format("%Y-%m-%d"), "No integrity violations for digest period");
        return Ok(());
    }

    let total = violations.len();
    let critical = violations
        .iter()
        .filter(|violation| violation.severity == "critical")
        .count();
    let high = violations
        .iter()
        .filter(|violation| violation.severity == "high")
        .count();
    let medium = violations
        .iter()
        .filter(|violation| violation.severity == "medium")
        .count();
    let low = violations
        .iter()
        .filter(|violation| violation.severity == "low")
        .count();
    let date = day.format("%B %-d, %Y").to_string();
    let url = action_url();
    let details = violations
        .iter()
        .map(|violation| DigestViolation {
            display_name: display_name(&violation.violation_type),
            severity: violation.severity.clone(),
            stream: violation.stream.clone(),
            stream_key: violation.stream_key.clone(),
            txid: txid(violation),
            run_id: run_id(violation),
            recovery_status: violation.recovery_status.clone(),
            detected_at: detected_at(violation),
        })
        .collect::<Vec<_>>();
    let users = recipients()
        .await?
        .into_iter()
        .filter(|user| notification_preferences::is_enabled(user, "integrity_breach", "email"))
        .collect::<Vec<_>>();

    if users.is_empty() {
        tracing::info!(date = %day.format("%Y-%m-%d"), "No eligible integrity digest recipients");
        return Ok(());
    }

    let recipient_count = users.len();
    for user in users {
        create!(Notification {
            user_id: user.id,
            kind: "warning",
            data: json!({
                "title": "Daily Integrity Digest",
                "message": format!(
                    "{total} breach(es) detected for {date} ({critical} critical, {high} high)."
                ),
                "total": total,
                "critical": critical,
                "high": high,
                "medium": medium,
                "low": low,
                "is_digest": true,
                "action_type": "integrity_breach",
                "url": url,
            }),
            ..
        })
        .await?;

        if config.breach_email_enabled {
            let email = IntegrityDigestEmail {
                recipient_name: user.name.clone(),
                date: date.clone(),
                total,
                critical,
                high,
                medium,
                low,
                violations: details.clone(),
                action_url: url.clone(),
            };
            if let Err(error) = laravel::mail::to(&user.email).send(email).await {
                tracing::error!(user_id = user.id, %error, "Failed to send integrity breach digest");
            }
        }
    }

    tracing::info!(
        date = %day.format("%Y-%m-%d"),
        total,
        recipients = recipient_count,
        "Integrity breach digest completed"
    );

    Ok(())
}

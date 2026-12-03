use laravel::prelude::Dates;

use crate::mail::{AccountLockedEmail, AccountUnlockedEmail};
use crate::models::User;
use crate::services::notification_preferences;

pub async fn send_locked(user: &User, reason: &str, duration: &str) {
    if !notification_preferences::is_enabled(user, "account_security", "email") {
        return;
    }

    let email = AccountLockedEmail {
        name: user.name.clone(),
        email: user.email.clone(),
        reason: reason.to_owned(),
        duration: duration.to_owned(),
        unlock_time: user.lock_expires_at.map(|time| time.format("%B %-d, %Y at %-I:%M %p")),
        support_email: support_email(),
    };
    if let Err(error) = laravel::mail::to(&user.email).send(email).await {
        tracing::error!(user_id = user.id, %error, "Failed to send account-locked notification");
    }
}

pub async fn send_unlocked(user: &User, reason: &str, was_auto_unlocked: bool, unlocked_by: &str) {
    if !notification_preferences::is_enabled(user, "account_security", "email") {
        return;
    }

    let email = AccountUnlockedEmail {
        name: user.name.clone(),
        email: user.email.clone(),
        reason: reason.to_owned(),
        was_auto_unlocked,
        unlocked_by: unlocked_by.to_owned(),
        login_url: format!("{}/login", laravel::config().app.url.trim_end_matches('/')),
        support_email: support_email(),
    };
    if let Err(error) = laravel::mail::to(&user.email).send(email).await {
        tracing::error!(user_id = user.id, %error, "Failed to send account-unlocked notification");
    }
}

fn support_email() -> String {
    std::env::var("MAIL_SUPPORT_EMAIL").unwrap_or_else(|_| "support@procuchain.local".to_owned())
}

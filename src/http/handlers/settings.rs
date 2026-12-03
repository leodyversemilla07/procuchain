use laravel::auth::{Auth, EmailVerification, MustVerifyEmail};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::services::audit_logs;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn edit_profile(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "settings/profile-settings",
        props! {
            "mustVerifyEmail" => true,
            "emailVerified" => user.has_verified_email(),
        },
    )
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_changed = user.email != form.email;
    let old_values = json!({"name": user.name, "email": user.email});
    let new_values = json!({"name": form.name, "email": form.email});
    if !email_changed {
        update!(user {
            name: form.name,
            email: form.email,
        })
        .await?;
    } else {
        update!(user {
            name: form.name,
            email: form.email,
            email_verified_at: None,
        })
        .await?;
    }
    if email_changed {
        verification.send_link(&user).await?;
    }
    audit_logs::record(
        "settings.profile_updated",
        Some("user"),
        Some(&user.id.to_string()),
        Some(old_values),
        Some(new_values),
    )
    .await;

    Ok(Redirect::back().with("status", "profile-updated"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn destroy_profile(auth: Auth<User>, Valid(_form): Valid<DeleteAccount>) -> laravel::Result<Redirect> {
    let user = auth.user().await?.or_abort(401)?;
    audit_logs::record(
        "settings.account_deleted",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        None,
    )
    .await;
    auth.logout().await?;
    User::query().filter(User::id.eq(user.id)).delete().await?;

    Ok(Redirect::to("/"))
}

pub async fn edit_password() -> Page {
    inertia::render("settings/password-settings", ())
}

pub async fn edit_email_notifications(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "settings/email-notification",
        props! { emailNotificationsEnabled => user.email_notifications_enabled },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateEmailNotifications {
    email_notifications_enabled: bool,
}

pub async fn update_email_notifications(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateEmailNotifications>,
) -> laravel::Result<Redirect> {
    update!(user {
        email_notifications_enabled: form.email_notifications_enabled,
    })
    .await?;

    Ok(Redirect::back().with("success", "Email notification settings updated successfully."))
}

pub async fn edit_notification_preferences(Authenticated(user): Authenticated<User>) -> Page {
    let categories = crate::services::notification_preferences::categories();
    let notification_preferences =
        crate::services::notification_preferences::merged(user.notification_preferences.as_ref());

    inertia::render(
        "settings/notification-preferences-settings",
        props! {
            emailNotificationsEnabled => user.email_notifications_enabled,
            notificationPreferences => notification_preferences,
            categories,
            eventTypes => crate::services::notification_preferences::EVENT_TYPES,
            channels => ["email", "push"],
        },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateNotificationPreferences {
    email_notifications_enabled: bool,
    #[validate(required)]
    notification_preferences: std::collections::HashMap<String, NotificationChannels>,
}

#[laravel::input]
#[derive(serde::Serialize)]
pub struct NotificationChannels {
    email: bool,
    push: bool,
}

pub async fn update_notification_preferences(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateNotificationPreferences>,
) -> laravel::Result<Redirect> {
    let old_values = json!({
        "email_notifications_enabled": user.email_notifications_enabled,
        "notification_preferences": crate::services::notification_preferences::merged(user.notification_preferences.as_ref()),
    });
    let submitted_preferences = json!(form.notification_preferences);
    let preferences = crate::services::notification_preferences::filtered_preferences(&submitted_preferences);
    let new_values = json!({
        "email_notifications_enabled": form.email_notifications_enabled,
        "notification_preferences": preferences.clone(),
    });

    update!(user {
        email_notifications_enabled: form.email_notifications_enabled,
        notification_preferences: Some(preferences),
    })
    .await?;

    audit_logs::record(
        "settings.notification_preferences_updated",
        Some("user"),
        Some(&user.id.to_string()),
        Some(old_values),
        Some(new_values),
    )
    .await;

    Ok(Redirect::back().with("success", "Notification preferences updated successfully."))
}

pub async fn update_password(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    if let Some(user) = auth.user().await? {
        audit_logs::record(
            "settings.password_changed",
            Some("user"),
            Some(&user.id.to_string()),
            None,
            None,
        )
        .await;
    }

    Ok(Redirect::back().with("status", "password-updated"))
}

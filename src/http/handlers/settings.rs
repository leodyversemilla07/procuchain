use laravel::auth::Auth;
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

pub async fn edit_profile() -> Page {
    inertia::render("settings/profile-settings", ())
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let old_values = json!({"name": user.name, "email": user.email});
    let new_values = json!({"name": form.name, "email": form.email});
    if user.email == form.email {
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

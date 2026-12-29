use app::models::User;
use laravel::auth::{TwoFactorCredentials, VerificationEmail};
use laravel::model::create;
use laravel::{mail, testing::prelude::*};
use serde_json::json;

#[laravel::test]
async fn guests_are_redirected_from_settings(app: Application) -> laravel::Result<()> {
    app.get("/settings/profile").await.assert_redirect_to("/login");
    app.get("/settings/password").await.assert_redirect_to("/login");
    app.get("/settings/email-notification")
        .await
        .assert_redirect_to("/login");
    app.get("/settings/two-factor").await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn signed_in_users_can_open_profile_and_password_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/profile-settings");
    app.get("/settings/password")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/password-settings");
    app.get("/settings/email-notification")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/email-notification")
        .equals("emailNotificationsEnabled", true);
    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/appearance-settings");

    Ok(())
}

#[laravel::test]
async fn two_factor_settings_require_password_confirmation_and_report_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    app.get("/settings/two-factor")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/two-factor")
        .equals("twoFactorEnabled", false)
        .equals("requiresConfirmation", true);

    let credentials = TwoFactorCredentials::generate()?;
    let enabled = create!(User::factory() {
        password: "password",
        two_factor: &credentials,
    })
    .await?;

    app.get("/settings/two-factor")
        .acting_as(&enabled)
        .password_confirmed()
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/two-factor")
        .equals("twoFactorEnabled", true)
        .equals("requiresConfirmation", true);

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_profile_and_email_changes_clear_verification(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let sent = mail::fake();

    app.patch("/settings/profile")
        .acting_as(&user)
        .json(json!({
            "name": "Updated Name",
            "email": "UPDATED@example.com",
        }))
        .await
        .assert_redirect();

    let updated = User::find_or_fail(user.id).await?;
    assert_eq!(updated.name, "Updated Name");
    assert_eq!(updated.email, "updated@example.com");
    assert!(updated.email_verified_at.is_none());
    sent.assert_queued_where::<VerificationEmail>(|email| email.has_to("updated@example.com"));

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_email_notification_preference(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/email-notification")
        .acting_as(&user)
        .json(json!({"email_notifications_enabled": false}))
        .await
        .assert_redirect();

    assert!(!User::find_or_fail(user.id).await?.email_notifications_enabled);
    Ok(())
}

#[laravel::test]
async fn profile_email_must_be_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", other.email.as_str())])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_change_password_after_confirming_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "New-password-123!"),
            ("password_confirmation", "New-password-123!"),
        ])
        .await
        .assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "New-password-123!")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn changing_password_rejects_an_incorrect_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "incorrect-password"),
            ("password", "New-password-123!"),
            ("password_confirmation", "New-password-123!"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    Ok(())
}

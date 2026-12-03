use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn guests_are_redirected_from_notification_preferences(app: Application) {
    app.get("/settings/notification-preferences")
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_view_notification_preferences_with_defaults(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/notification-preferences")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/notification-preferences-settings")
        .equals("emailNotificationsEnabled", true)
        .equals(
            "notificationPreferences",
            json!({
                "procurement_stage_updates": { "email": true, "push": true },
                "procurement_corrections": { "email": true, "push": true },
                "document_uploads": { "email": false, "push": true },
                "account_security": { "email": true, "push": true },
                "user_invitations": { "email": true, "push": false },
                "system_announcements": { "email": true, "push": true },
                "integrity_breach": { "email": true, "push": true },
            }),
        );

    Ok(())
}

#[laravel::test]
async fn users_can_update_preferences_and_unknown_event_types_are_ignored(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/notification-preferences")
        .acting_as(&user)
        .json(json!({
            "email_notifications_enabled": false,
            "notification_preferences": {
                "procurement_stage_updates": { "email": false, "push": true },
                "unknown_event": { "email": true, "push": true }
            }
        }))
        .await
        .assert_redirect();

    let updated = User::find_or_fail(user.id).await?;
    assert!(!updated.email_notifications_enabled);
    assert_eq!(
        updated.notification_preferences,
        Some(json!({ "procurement_stage_updates": { "email": false, "push": true } }))
    );

    app.assert_database_has(
        "audit_logs",
        json!({
            "user_id": user.id,
            "action": "settings.notification_preferences_updated",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn notification_preferences_reject_invalid_channel_values(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/notification-preferences")
        .acting_as(&user)
        .json(json!({
            "email_notifications_enabled": true,
            "notification_preferences": {
                "account_security": { "email": "sometimes", "push": true }
            }
        }))
        .await
        .assert_invalid(&["notification_preferences.account_security.email"]);

    Ok(())
}

use app::mail::{AccountLockedEmail, AccountUnlockedEmail};
use app::models::{AuditLog, User};
use laravel::{mail, model::update, testing::prelude::*};
use serde_json::json;

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned())
    })
    .await?;
    Ok(user)
}

#[laravel::test]
async fn only_admins_can_view_audit_logs(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/admin/audit-log").acting_as(&user).await.assert_status(403);
    Ok(())
}

#[laravel::test]
async fn lock_actions_are_audited_and_notify_the_affected_account(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let user = User::factory().create().await?;
    let sent = mail::fake();

    app.post(format!("/admin/accounts/{}/lock", user.id))
        .acting_as(&admin)
        .json(json!({"reason":"Security review","duration_hours":2}))
        .await
        .assert_redirect();

    sent.assert_sent_where::<AccountLockedEmail>(|mail| {
        mail.has_to(&user.email) && mail.mailable().reason == "Security review"
    });

    let entry = AuditLog::query()
        .filter(AuditLog::action.eq("account.locked"))
        .filter(AuditLog::subject_id.eq(Some(user.id.to_string())))
        .first_or_fail()
        .await?;
    assert_eq!(entry.user_id, Some(admin.id));
    assert_eq!(entry.ip_address.as_deref(), Some("127.0.0.1"));
    assert_eq!(entry.new_values.as_ref().unwrap()["reason"], "Security review");

    app.get("/admin/audit-log")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/audit-log")
        .equals("logs.data.0.action", "account.locked")
        .equals("logs.data.0.action_label", "Account locked")
        .equals("logs.data.0.critical", true)
        .equals("logs.data.0.actor.email", &admin.email);

    let today = laravel::now().format("%Y-%m-%d");
    app.get(format!(
        "/admin/audit-log?action=account.locked&user_id={}&date_from={today}",
        admin.id
    ))
    .acting_as(&admin)
    .await
    .assert_inertia()
    .component("admin/audit-log")
    .equals("logs.total", 1)
    .equals("filters.action", "account.locked");

    Ok(())
}

#[laravel::test]
async fn unlock_actions_notify_users_and_can_be_suppressed_by_preference(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let mut user = User::factory().create().await?;
    update!(user {
        account_locked: true,
        locked_at: Some(laravel::now()),
        lock_expires_at: Some(laravel::now().plus(2.hours())),
        locked_reason: Some("Manual lock".to_owned()),
    })
    .await?;
    let sent = mail::fake();

    app.post(format!("/admin/accounts/{}/unlock", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    sent.assert_sent_where::<AccountUnlockedEmail>(|mail| {
        mail.has_to(&user.email) && mail.mailable().unlocked_by == admin.name
    });

    let mut opted_out = User::factory().create().await?;
    update!(opted_out {
        account_locked: true,
        locked_at: Some(laravel::now()),
        lock_expires_at: Some(laravel::now().plus(2.hours())),
        email_notifications_enabled: false,
    })
    .await?;

    app.post(format!("/admin/accounts/{}/unlock", opted_out.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let mut event_opted_out = User::factory().create().await?;
    update!(event_opted_out {
        account_locked: true,
        locked_at: Some(laravel::now()),
        lock_expires_at: Some(laravel::now().plus(2.hours())),
        notification_preferences: Some(json!({
            "account_security": { "email": false, "push": true }
        })),
    })
    .await?;

    app.post(format!("/admin/accounts/{}/unlock", event_opted_out.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    sent.assert_sent_times::<AccountUnlockedEmail>(1);

    Ok(())
}

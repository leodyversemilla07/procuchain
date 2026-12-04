use app::mail::IntegrityBreachEmail;
use app::models::{IntegrityViolationLog, Notification, User};
use app::services::integrity_notifications;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::json;

async fn user(role: Option<&str>) -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: role.map(str::to_owned),
    })
    .await?;
    Ok(user)
}

async fn violation(severity: &str) -> laravel::Result<IntegrityViolationLog> {
    create!(IntegrityViolationLog {
        stream: "procurement.metadata",
        stream_key: "PR-2026-100",
        txid: Some("tx-100".to_owned()),
        record_id: Some(100),
        violation_type: "content_mismatch",
        severity,
        recovery_status: "pending",
        verification_run_id: Some("run-100".to_owned()),
        source: "manual",
        field_differences: Some(json!([{
            "field": "title",
            "old_value": "Source title",
            "new_value": "Tampered title"
        }])),
        ..
    })
    .await
}

#[laravel::test]
async fn breaches_notify_security_roles_and_email_the_breach_details(_app: Application) -> laravel::Result<()> {
    let admin = user(Some("admin")).await?;
    let chairman = user(Some("bac_chairman")).await?;
    let hope = user(Some("hope")).await?;
    let regular = user(None).await?;
    let sent = mail::fake();

    let violation = violation("high").await?;
    integrity_notifications::notify_breach(&violation).await?;

    assert_eq!(Notification::query().count().await?, 3);
    for recipient in [&admin, &chairman, &hope] {
        assert_eq!(
            Notification::query()
                .filter(Notification::user_id.eq(recipient.id))
                .count()
                .await?,
            1
        );
    }
    assert_eq!(
        Notification::query()
            .filter(Notification::user_id.eq(regular.id))
            .count()
            .await?,
        0
    );

    sent.assert_sent_times::<IntegrityBreachEmail>(3);
    sent.assert_sent_where::<IntegrityBreachEmail>(|mail| {
        mail.has_to(&admin.email)
            && mail.mailable().stream_key == "PR-2026-100"
            && mail.mailable().severity_label == "High"
            && mail.mailable().field_differences[0].field == "title"
    });

    let notification = Notification::query()
        .filter(Notification::user_id.eq(admin.id))
        .first_or_fail()
        .await?;
    let expected_url = format!(
        "{}/admin/integrity-breaches",
        laravel::config().app.url.trim_end_matches('/')
    );
    assert_eq!(notification.data["action_type"], "integrity_breach");
    assert_eq!(notification.data["url"], expected_url);

    Ok(())
}

#[laravel::test]
async fn breach_email_threshold_and_preferences_are_respected(_app: Application) -> laravel::Result<()> {
    let admin = user(Some("admin")).await?;
    let mut opted_out = user(Some("admin")).await?;
    update!(opted_out {
        notification_preferences: Some(json!({
            "integrity_breach": { "email": false, "push": true }
        })),
    })
    .await?;
    let sent = mail::fake();

    let low = violation("low").await?;
    integrity_notifications::notify_breach(&low).await?;
    sent.assert_sent_times::<IntegrityBreachEmail>(0);
    assert_eq!(Notification::query().count().await?, 2);

    let high = violation("high").await?;
    integrity_notifications::notify_breach(&high).await?;
    sent.assert_sent_times::<IntegrityBreachEmail>(1);
    sent.assert_sent_where::<IntegrityBreachEmail>(|mail| mail.has_to(&admin.email));

    Ok(())
}

#[laravel::test]
async fn daily_digest_summarizes_the_previous_day_for_eligible_recipients(_app: Application) -> laravel::Result<()> {
    let admin = user(Some("admin")).await?;
    let _regular = user(None).await?;
    let sent = mail::fake();

    create!(IntegrityViolationLog {
        stream: "procurement.metadata",
        stream_key: "PR-2026-100",
        txid: Some("tx-100".to_owned()),
        violation_type: "content_mismatch",
        severity: "critical",
        recovery_status: "pending",
        created_at: laravel::now().minus(1.days()).timestamp(),
        ..
    })
    .await?;
    create!(IntegrityViolationLog {
        stream: "procurement.metadata",
        stream_key: "PR-2026-101",
        txid: Some("tx-101".to_owned()),
        violation_type: "content_mismatch",
        severity: "medium",
        recovery_status: "pending",
        ..
    })
    .await?;

    integrity_notifications::send_daily_digest(1).await?;

    let notification = Notification::query()
        .filter(Notification::user_id.eq(admin.id))
        .first_or_fail()
        .await?;
    assert_eq!(notification.data["is_digest"], true);
    assert_eq!(notification.data["total"], 1);
    assert_eq!(notification.data["critical"], 1);

    sent.assert_sent_times::<app::mail::IntegrityDigestEmail>(1);
    sent.assert_sent_where::<app::mail::IntegrityDigestEmail>(|mail| {
        mail.has_to(&admin.email)
            && mail.mailable().total == 1
            && mail.mailable().violations[0].stream_key == "PR-2026-100"
    });

    Ok(())
}

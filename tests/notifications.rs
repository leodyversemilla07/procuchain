use app::models::{Notification, Procurement, User};
use app::notifications::{AuditEventOccurred, BlockchainJobFailed, ProcurementStageUpdated, web_push::WebPush};
use app::services::{audit_logs, notifications};
use laravel::model::{create, update};
use laravel::notification;
use laravel::testing::prelude::*;
use serde_json::json;

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned())
    })
    .await?;
    Ok(user)
}

async fn procurement() -> laravel::Result<Procurement> {
    create!(Procurement {
        pr_number: "PR-2026-001".to_owned(),
        title: "Office supplies".to_owned(),
        category: "goods".to_owned(),
        procurement_mode: "competitive_bidding".to_owned(),
        abc_amount: laravel::numeric::Decimal::from(125_000),
        current_stage: Some("procurement_initiation".to_owned()),
        current_status: Some("procurement_initiated".to_owned()),
        ..
    })
    .await
}

#[laravel::test]
async fn a_stage_update_notifies_the_stakeholders(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let user = admin().await?;
    let procurement = procurement().await?;

    notifications::stage_updated(&procurement, "procurement_initiation", "procurement_initiated", 2, None).await?;

    notifications.assert_sent_to::<ProcurementStageUpdated>(&user);

    let stored = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(stored.kind, "info");
    assert_eq!(stored.data["pr_number"], json!("PR-2026-001"));
    assert!(stored.data["title"].as_str().is_some());
    assert!(stored.data["message"].as_str().is_some());

    Ok(())
}

#[laravel::test]
async fn a_stage_update_builds_a_web_push_message_the_service_worker_can_read(
    _app: Application,
) -> laravel::Result<()> {
    let notifications = notification::fake();
    let user = admin().await?;
    let procurement = procurement().await?;

    notifications::stage_updated(&procurement, "procurement_initiation", "procurement_initiated", 2, None).await?;

    notifications.assert_sent_to_where::<ProcurementStageUpdated>(&user, |sent| {
        sent.message::<WebPush>()
            .is_some_and(|message| message.title.contains("Procurement Initiation") && message.data["url"].is_string())
    });

    Ok(())
}

#[laravel::test]
async fn a_correction_notifies_the_reviewers(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let user = admin().await?;

    notifications::correction_submitted(
        "PR-2026-001",
        "Office supplies",
        "Secretariat",
        "Wrong amount",
        vec!["abc_amount".to_owned()],
        None,
    )
    .await?;

    notifications.assert_sent_to::<app::notifications::ProcurementCorrectionSubmitted>(&user);

    let stored = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(stored.data["pr_number"], json!("PR-2026-001"));

    Ok(())
}

#[laravel::test]
async fn a_failed_blockchain_write_notifies_the_user_who_submitted_it(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let user = User::factory().create().await?;

    notifications::blockchain_job_failed(
        Some(user.id),
        "upload_document",
        "PR-2026-001",
        "job-123",
        "the node refused the write",
    )
    .await?;

    notifications.assert_sent_to::<BlockchainJobFailed>(&user);

    let stored = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(stored.kind, "error");
    assert_eq!(stored.data["job_id"], json!("job-123"));

    Ok(())
}

#[laravel::test]
async fn a_failed_blockchain_write_without_a_user_is_ignored(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();

    notifications::blockchain_job_failed(None, "upload_document", "PR-2026-001", "job-123", "failed").await?;

    notifications.assert_nothing_sent();
    assert_eq!(Notification::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_critical_audit_event_notifies_the_administrators(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let user = admin().await?;

    audit_logs::record("user.deleted", Some("user"), Some("42"), None, None).await;

    notifications.assert_sent_to::<AuditEventOccurred>(&user);

    let stored = Notification::query()
        .filter(Notification::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(stored.kind, "warning");
    assert_eq!(stored.data["action"], json!("user.deleted"));

    Ok(())
}

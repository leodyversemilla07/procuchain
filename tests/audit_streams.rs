use app::jobs::publish_audit_stream::{PublishAuditStream, StreamTarget};
use app::models::{DocumentViewLog, ProcurementWorkflowConfig, StageDocumentConfig, User, UserLoginLog};
use app::services::audit_streams;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::{queue, testing::prelude::*};
use serde_json::json;

fn app_that_publishes_to_the_blockchain() -> Application {
    app::testing::configure()
        .with_env("MULTICHAIN_AUDIT_STREAMS_ENABLED", "true")
        .create()
}

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned())
    })
    .await?;
    Ok(user)
}

#[laravel::test(app = app_that_publishes_to_the_blockchain)]
async fn logins_are_queued_for_the_user_login_sessions_stream(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    queue.assert_pushed_where::<PublishAuditStream>(|job| {
        job.stream == audit_streams::USER_LOGIN_SESSIONS
            && job.key.starts_with(&format!("{}-", user.id))
            && job.payload["user_id"] == json!(user.id)
            && job.payload["successful"] == json!(true)
    });

    Ok(())
}

#[laravel::test(app = app_that_publishes_to_the_blockchain)]
async fn workflow_configuration_changes_are_queued_for_the_config_workflows_stream(
    app: Application,
) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = admin().await?;

    app.put("/admin/workflow-config/competitive_bidding")
        .acting_as(&user)
        .json(json!({
            "stages": ["procurement_initiation", "pre_procurement_conference"],
            "optional_stages": ["pre_procurement_conference"],
        }))
        .await
        .assert_redirect();

    let config = ProcurementWorkflowConfig::query()
        .filter(ProcurementWorkflowConfig::procurement_mode.eq("competitive_bidding"))
        .first_or_fail()
        .await?;

    queue.assert_pushed_where::<PublishAuditStream>(|job| {
        job.stream == audit_streams::CONFIG_WORKFLOWS
            && job.key.starts_with("competitive_bidding-v")
            && job.payload["id"] == json!(config.id)
            && job.payload["stages"][0] == json!("procurement_initiation")
    });

    Ok(())
}

#[laravel::test(app = app_that_publishes_to_the_blockchain)]
async fn stage_document_configuration_changes_are_queued_for_the_config_stage_docs_stream(
    app: Application,
) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = admin().await?;

    app.put("/admin/stage-documents/competitive_bidding/procurement_initiation")
        .acting_as(&user)
        .json(json!({
            "required_documents": ["procurement_initiation_document"],
            "optional_documents": [],
        }))
        .await
        .assert_redirect();

    let config = StageDocumentConfig::query()
        .filter(StageDocumentConfig::procurement_mode.eq("competitive_bidding"))
        .filter(StageDocumentConfig::stage.eq("procurement_initiation"))
        .first_or_fail()
        .await?;

    queue.assert_pushed_where::<PublishAuditStream>(|job| {
        job.stream == audit_streams::CONFIG_STAGE_DOCS
            && job.key.starts_with("procurement_initiation-competitive_bidding-v")
            && job.payload["id"] == json!(config.id)
            && job.payload["required_documents"][0] == json!("procurement_initiation_document")
    });

    Ok(())
}

#[laravel::test]
async fn audit_streams_stay_silent_in_the_testing_environment(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    queue.assert_not_pushed::<PublishAuditStream>();

    Ok(())
}

#[laravel::test]
async fn document_access_entries_use_the_file_user_and_timestamp_key(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let view = create!(DocumentViewLog {
        user_id: user.id,
        file_key: "PR-2026-001-0199/procurement_plan.pdf",
        pr_number: "PR-2026-001-0199",
        ip_address: "127.0.0.1",
        viewed_at: laravel::now().timestamp(),
        ..
    })
    .await?;

    let entry = audit_streams::document_access_entry(&view);

    assert_eq!(
        entry.key,
        format!(
            "PR-2026-001-0199/procurement_plan.pdf-{}-{}",
            user.id,
            view.viewed_at.as_second()
        )
    );
    assert_eq!(
        entry.payload["file_key"],
        json!("PR-2026-001-0199/procurement_plan.pdf")
    );
    assert_eq!(entry.payload["pr_number"], json!("PR-2026-001-0199"));
    assert_eq!(entry.payload["user_id"], json!(user.id));

    Ok(())
}

#[laravel::test]
async fn publishing_an_audit_stream_entry_records_its_transaction(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let log = create!(UserLoginLog {
        user_id: Some(user.id),
        ip_address: "127.0.0.1",
        successful: true,
        login_at: laravel::now().timestamp(),
        ..
    })
    .await?;
    let entry = audit_streams::login_session_entry(&log);

    let http = client::fake().with(
        "127.0.0.1:4786/",
        json!({ "result": "login-session-txid", "error": null }),
    );

    app.job(PublishAuditStream {
        stream: audit_streams::USER_LOGIN_SESSIONS.to_owned(),
        key: entry.key,
        payload: entry.payload,
        data_hash: "data-hash".to_owned(),
        target: StreamTarget::LoginSession(log.id),
    })
    .await
    .assert_succeeded();

    http.assert_sent(|request| {
        request.data()["method"] == "publish"
            && request.data()["params"][0] == audit_streams::USER_LOGIN_SESSIONS
            && request.data()["params"][1] == format!("{}-{}", user.id, log.login_at.as_second())
    });

    let published = UserLoginLog::query().find_or_fail(log.id).await?;
    assert_eq!(published.txid.as_deref(), Some("login-session-txid"));
    assert_eq!(published.data_hash.as_deref(), Some("data-hash"));
    assert!(published.blockchain_synced_at.is_some());

    Ok(())
}

use app::jobs::run_integrity_verification::RunIntegrityVerification;
use app::models::{IntegrityViolationLog, User};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;
use serde_json::json;

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned()),
    })
    .await?;
    Ok(user)
}

async fn violation(stream_key: &str, recovery_status: &str, severity: &str) -> laravel::Result<IntegrityViolationLog> {
    create!(IntegrityViolationLog {
        stream: "procurement.metadata",
        stream_key,
        txid: Some(format!("tx-{stream_key}")),
        violation_type: "hash_mismatch",
        severity,
        recovery_status,
        mirror_snapshot: Some(json!({ "title": "Tampered title" })),
        chain_snapshot: Some(json!({ "title": "Original title" })),
        created_at: laravel::now().timestamp(),
        ..
    })
    .await
}

#[laravel::test]
async fn integrity_breaches_are_admin_only(app: Application) -> laravel::Result<()> {
    app.get("/admin/integrity-breaches").await.assert_redirect_to("/login");
    app.get("/admin/integrity-breaches/mirror-status")
        .await
        .assert_redirect_to("/login");
    app.post("/admin/integrity-breaches/verify-and-repair")
        .await
        .assert_redirect_to("/login");
    app.get("/admin/integrity-breaches/verify-status")
        .await
        .assert_redirect_to("/login");

    let user = User::factory().create().await?;
    app.get("/admin/integrity-breaches")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/admin/integrity-breaches/mirror-status")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.post("/admin/integrity-breaches/verify-and-repair")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/admin/integrity-breaches/verify-status")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/admin/integrity-breaches/detail/1")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/admin/integrity-audit-logs/report/run-2026-001")
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_start_and_poll_integrity_verification(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let queue = queue::fake();

    app.post("/admin/integrity-breaches/verify-and-repair")
        .acting_as(&user)
        .await
        .assert_redirect();

    queue.assert_pushed_where::<RunIntegrityVerification>(|job| {
        job.auto_repair && job.actor_name == user.name && job.run_id.len() == 36
    });

    app.get("/admin/integrity-breaches/verify-status")
        .acting_as(&user)
        .await
        .assert_json_path("status", "queued");

    Ok(())
}

#[laravel::test]
async fn admins_can_view_mirror_status_counts(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    violation("PR-2026-010", "pending", "critical").await?;
    violation("PR-2026-011", "pending", "high").await?;
    violation("PR-2026-012", "restored", "critical").await?;

    app.get("/admin/integrity-breaches/mirror-status")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("total_records", 0)
        .assert_json_path("unresolved_breaches", 2)
        .assert_json_path("pending_repairs", 2)
        .assert_json_path(
            "stream_counts",
            json!({
                "procurement.metadata": 0,
                "procurement.status": 0,
                "procurement.documents": 0,
                "procurement.events": 0,
                "procurement.corrections": 0,
                "procurement.archive": 0,
                "procurement.metadata.corrections": 0,
                "file.metadata": 0,
            }),
        )
        .assert_json_path("breach_counts.hash_mismatch", 2);

    Ok(())
}

#[laravel::test]
async fn admins_can_review_pending_integrity_breaches_with_php_page_props(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    violation("PR-2026-001", "pending", "critical").await?;
    let newest_breach = violation("PR-2026-002", "pending", "high").await?;
    violation("PR-2026-003", "restored", "critical").await?;

    app.get("/admin/integrity-breaches")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/integrity-breaches")
        .equals("breaches.total", 2)
        .equals("breaches.data.0.id", newest_breach.id)
        .equals("breaches.data.0.stream_key", "PR-2026-002")
        .equals("stats.total", 2)
        .equals("stats.unresolved", 2)
        .equals("stats.critical", 1)
        .equals("stats.high", 1)
        .equals("verificationStatus.status", "idle");

    app.get("/admin/integrity-breaches?status=restored")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/integrity-breaches")
        .equals("breaches.total", 1)
        .equals("breaches.data.0.stream_key", "PR-2026-003");

    app.get("/admin/integrity-breaches?status=all&stream=procurement.metadata")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/integrity-breaches")
        .equals("filters.status", "all")
        .equals("breaches.total", 3)
        .equals("stats.unresolved", 2);

    app.get("/admin/integrity-breaches?pr_number=PR-2026-002&stream=procurement.metadata")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/integrity-breaches")
        .equals("breaches.total", 1)
        .equals("breaches.data.0.stream_key", "PR-2026-002");

    Ok(())
}

#[laravel::test]
async fn admins_can_filter_and_open_integrity_audit_records(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let log = create!(IntegrityViolationLog {
        stream: "procurement.metadata",
        stream_key: "PR-2026-004",
        txid: Some("chain-txid-004".to_owned()),
        violation_type: "content_mismatch",
        severity: "critical",
        field_differences: Some(json!([{
            "field": "title",
            "old_value": "changed",
            "new_value": "on-chain",
        }])),
        verification_run_id: Some("run-2026-001".to_owned()),
        source: "manual",
        created_at: laravel::now().timestamp(),
        ..
    })
    .await?;
    let restored_log = create!(IntegrityViolationLog {
        stream: "procurement.status",
        stream_key: "PR-2026-006",
        txid: Some("chain-txid-006".to_owned()),
        violation_type: "row_deleted",
        severity: "low",
        recovery_status: "restored",
        verification_run_id: Some("run-2026-001".to_owned()),
        source: "scheduled",
        created_at: laravel::now().timestamp(),
        ..
    })
    .await?;
    create!(IntegrityViolationLog {
        stream: "procurement.status",
        stream_key: "PR-2026-007",
        txid: Some("chain-txid-007".to_owned()),
        violation_type: "row_deleted",
        severity: "critical",
        verification_run_id: Some("run-2026-other".to_owned()),
        created_at: laravel::now().timestamp(),
        ..
    })
    .await?;

    app.get("/admin/integrity-audit-logs?verification_run_id=run-2026-001&source=manual&severity=critical")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/integrity-audit-logs")
        .equals("logs.total", 1)
        .equals("logs.data.0.id", log.id)
        .equals("logs.data.0.stream_key", "PR-2026-004");

    app.get(format!("/admin/integrity-audit-logs/detail/{}", log.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/integrity-audit-log-detail")
        .equals("log.id", log.id)
        .equals("log.recovery_status", "pending")
        .equals("canRepair", true)
        .has("revisionHistory");

    app.get("/admin/integrity-audit-logs/report/run-2026-001")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/verification-report")
        .equals("runId", "run-2026-001")
        .equals("report.summary.total_violations", 2)
        .equals("report.summary.critical", 1)
        .equals("report.summary.low", 1)
        .equals("report.summary.restored", 1)
        .equals("report.summary.pending", 1)
        .equals("report.summary.by_type.content_mismatch", 1)
        .equals("report.summary.by_type.row_deleted", 1)
        .equals("report.violations.0.id", restored_log.id);

    Ok(())
}

#[laravel::test]
async fn admins_can_open_breach_details_with_blockchain_data(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let breach = create!(IntegrityViolationLog {
        stream: "procurement.metadata",
        stream_key: "PR-2026-005",
        txid: Some("matching-txid".to_owned()),
        violation_type: "hash_mismatch",
        severity: "high",
        mirror_snapshot: Some(json!({ "title": "Database title" })),
        chain_snapshot: Some(json!({ "title": "Detected chain title" })),
        created_at: laravel::now().timestamp(),
        ..
    })
    .await?;
    let http = client::fake().with(
        "127.0.0.1:4786",
        json!({
            "result": [
                { "txid": "other-txid", "data": { "json": { "title": "Other record" } } },
                { "txid": "matching-txid", "data": { "json": { "title": "Current chain title" } } }
            ],
            "error": null
        }),
    );

    app.get(format!("/admin/integrity-breaches/detail/{}", breach.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/breach-detail")
        .equals("breach.id", breach.id)
        .equals("breach.database_snapshot.title", "Database title")
        .equals("breach.blockchain_snapshot.title", "Detected chain title")
        .equals("breach.blockchain_data.title", "Current chain title")
        .equals("canRepair", false);

    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn missing_breach_details_render_a_not_found_state(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.get("/admin/integrity-breaches/detail/999999")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/breach-detail")
        .equals("breachId", 999999)
        .equals("error", "Breach not found.");

    Ok(())
}

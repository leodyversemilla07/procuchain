use app::models::{IntegrityViolationLog, Procurement, User};
use app::services::{integrity_repairs, record_hash::RecordHash};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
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

async fn violation(
    stream_key: &str,
    txid: &str,
    violation_type: &str,
    field_differences: Option<serde_json::Value>,
    record_id: Option<i64>,
) -> laravel::Result<IntegrityViolationLog> {
    create!(IntegrityViolationLog {
        stream: "procurement.metadata",
        stream_key,
        txid: Some(txid.to_owned()),
        violation_type,
        severity: "high",
        field_differences,
        record_id,
        verification_run_id: Some("repair-run-001".to_owned()),
        source: "manual",
        created_at: laravel::now().timestamp(),
        ..
    })
    .await
}

fn metadata_item(pr_number: &str, title: &str) -> serde_json::Value {
    json!({
        "txid": "metadata-txid",
        "blocktime": 1,
        "data": { "json": {
            "pr_number": pr_number,
            "title": title,
            "description": "Municipal office supplies",
            "abc_amount": "125000.00",
            "funding_source": "General Fund",
            "category": "goods",
            "procurement_mode": "competitive_bidding",
            "office": "Municipal Hall",
            "prepared_by": "BAC Secretariat",
            "status": "draft",
            "user_id": 15,
            "user_address": "secretariat-address",
            "created_at": "2026-12-03T08:00:00Z"
        } }
    })
}

#[laravel::test]
async fn only_admins_can_repair_integrity_violations(app: Application) -> laravel::Result<()> {
    app.post("/admin/integrity-breaches/1/repair")
        .await
        .assert_redirect_to("/login");

    let user = User::factory().create().await?;
    app.post("/admin/integrity-audit-logs/1/repair")
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn repairing_a_missing_procurement_restores_it_from_multichain(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let violation = violation("PR-2026-009-0001", "metadata-txid", "row_deleted", None, None).await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": [metadata_item("PR-2026-009-0001", "Restored procurement")], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": "recovery-txid", "error": null })),
    );

    app.post(format!("/admin/integrity-breaches/{}/repair", violation.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let violation = IntegrityViolationLog::find_or_fail(violation.id).await?;
    assert_eq!(violation.recovery_status, "restored");
    assert_eq!(violation.recovery_result.as_ref().unwrap()["restored_by"], user.name);
    assert_eq!(
        violation.recovery_result.as_ref().unwrap()["sync_counts"]["procurements"],
        1
    );
    assert_eq!(
        Procurement::query()
            .filter(Procurement::pr_number.eq("PR-2026-009-0001"))
            .first_or_fail()
            .await?
            .title,
        "Restored procurement"
    );
    http.assert_sent_count(9);

    Ok(())
}

#[laravel::test]
async fn repairing_a_content_mismatch_requires_the_chain_values_to_match(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let procurement = create!(Procurement {
        pr_number: "PR-2026-009-0003",
        title: "Tampered title",
        category: "goods",
        procurement_mode: "competitive_bidding",
        abc_amount: Decimal::from(125_000),
        created_at: laravel::now().timestamp(),
        updated_at: laravel::now().timestamp(),
        ..
    })
    .await?;
    let violation = violation(
        &procurement.pr_number,
        "metadata-txid",
        "content_mismatch",
        Some(json!([{
            "field": "title",
            "old_value": "Restored title",
            "new_value": "Tampered title",
        }])),
        Some(procurement.id),
    )
    .await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": [metadata_item(&procurement.pr_number, "Restored title")], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": "recovery-txid", "error": null })),
    );

    app.post(format!("/admin/integrity-audit-logs/{}/repair", violation.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    let violation = IntegrityViolationLog::find_or_fail(violation.id).await?;
    let procurement = Procurement::find_or_fail(procurement.id).await?;
    assert_eq!(violation.recovery_status, "restored");
    assert_eq!(procurement.title, "Restored title");
    http.assert_sent_count(9);

    Ok(())
}

#[laravel::test]
async fn pr_repair_requires_a_valid_pr_number(app: Application) -> laravel::Result<()> {
    let user = admin().await?;

    app.post("/admin/integrity-breaches/repair-pr")
        .acting_as(&user)
        .form([("pr_number", "not-a-pr")])
        .await
        .assert_invalid(&["pr_number"]);

    Ok(())
}

#[laravel::test]
async fn admins_can_repair_all_supported_pending_violations_for_a_pr(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let violation = violation("PR-2026-009-0004", "metadata-txid", "row_deleted", None, None).await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": [metadata_item("PR-2026-009-0004", "Restored procurement"), metadata_item("PR-2026-009-0005", "Unrelated procurement")], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": "recovery-txid", "error": null })),
    );

    app.post("/admin/integrity-breaches/repair-pr")
        .acting_as(&user)
        .form([("pr_number", "PR-2026-009-0004")])
        .await
        .assert_redirect();

    assert_eq!(
        IntegrityViolationLog::find_or_fail(violation.id).await?.recovery_status,
        "restored"
    );
    assert_eq!(
        Procurement::query()
            .filter(Procurement::pr_number.eq("PR-2026-009-0005"))
            .count()
            .await?,
        0
    );
    http.assert_sent_count(9);

    Ok(())
}

#[laravel::test]
async fn non_file_hash_mismatches_require_a_refreshed_record_hash(_app: Application) -> laravel::Result<()> {
    let mut procurement = create!(Procurement {
        pr_number: "PR-2026-009-0006",
        title: "Restored title",
        category: "goods",
        procurement_mode: "competitive_bidding",
        abc_amount: Decimal::from(125_000),
        data_hash: Some("stale-hash".to_owned()),
        blockchain_hash: Some("stale-hash".to_owned()),
        ..
    })
    .await?;
    let violation = violation(
        &procurement.pr_number,
        "metadata-txid",
        "hash_mismatch",
        Some(json!([{
            "field": "title",
            "old_value": "Restored title",
            "new_value": "Tampered title",
        }])),
        Some(procurement.id),
    )
    .await?;

    assert!(!integrity_repairs::is_resolved(&violation).await?);

    let current_hash = procurement.record_hash();
    update!(procurement {
        data_hash: Some(current_hash.clone()),
        blockchain_hash: Some(current_hash),
    })
    .await?;

    assert!(integrity_repairs::is_resolved(&IntegrityViolationLog::find_or_fail(violation.id).await?).await?);

    Ok(())
}

#[laravel::test]
async fn unsupported_tampering_repairs_require_manual_review(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let violation = violation(
        "PR-2026-009-0002",
        "unauthorized-txid",
        "unauthorized_record",
        None,
        None,
    )
    .await?;
    let http = client::fake();

    app.post(format!("/admin/integrity-breaches/{}/repair", violation.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert_eq!(
        IntegrityViolationLog::find_or_fail(violation.id).await?.recovery_status,
        "pending"
    );
    http.assert_sent_count(0);

    Ok(())
}

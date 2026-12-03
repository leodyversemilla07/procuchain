use app::jobs::run_integrity_verification::RunIntegrityVerification;
use app::models::{IntegrityViolationLog, Procurement};
use app::services::{integrity_repairs, integrity_verification, multichain::MultiChain};
use laravel::cache;
use laravel::http::client;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

fn multichain_test_app() -> Application {
    app::testing::configure()
        .with_env("MULTICHAIN_RPC_HOST", "127.0.0.1")
        .with_env("MULTICHAIN_RPC_PORT", "4786")
        .with_env("MULTICHAIN_RPC_USERNAME", "test-user")
        .with_env("MULTICHAIN_RPC_PASSWORD", "test-password")
        .with_env("MULTICHAIN_CHAIN_NAME", "testchain")
        .create()
}

#[laravel::test(app = multichain_test_app)]
async fn auto_repair_syncs_and_restores_a_verified_procurement_mismatch(app: Application) -> laravel::Result<()> {
    let procurement = create!(Procurement {
        pr_number: "PR-2026-011",
        title: "Tampered title",
        category: "goods",
        procurement_mode: "competitive_bidding",
        abc_amount: Decimal::from(125_000),
        metadata_txid: Some("metadata-tx-11".to_owned()),
        ..
    })
    .await?;
    let mut chain_record = procurement.blockchain_metadata();
    chain_record["title"] = json!("Source title");
    let metadata_items = json!([
        {
            "txid": "metadata-tx-11",
            "keys": ["PR-2026-011"],
            "data": { "json": chain_record }
        }
    ]);
    let empty = json!({ "result": [], "error": null });
    let mut responses = client::sequence().push(json!({ "result": metadata_items.clone(), "error": null }));
    for _ in 0..7 {
        responses = responses.push(empty.clone());
    }
    responses = responses.push(json!({ "result": metadata_items, "error": null }));
    for _ in 0..7 {
        responses = responses.push(empty.clone());
    }
    responses = responses.push(json!({
        "result": [{
            "txid": "metadata-tx-11",
            "keys": ["PR-2026-011"],
            "data": { "json": {
                "pr_number": "PR-2026-011",
                "title": "Source title",
                "category": "goods",
                "procurement_mode": "competitive_bidding",
                "abc_amount": "125000"
            }}
        }],
        "error": null
    }));
    for _ in 0..7 {
        responses = responses.push(empty.clone());
    }
    responses = responses.push(json!({ "result": "recovery-txid", "error": null }));
    let http = client::fake().with("127.0.0.1:4786/", responses);
    let multichain = app.resolve::<MultiChain>().await;

    let findings = integrity_verification::verify_all(&multichain, "repair-run", "manual").await?;
    assert_eq!(findings.violations["content_mismatch"], 1);
    let repairs = integrity_repairs::restore_run("repair-run", "Integrity admin", &multichain).await?;

    assert_eq!(repairs.restored, 1);
    assert_eq!(repairs.failed, 0);
    assert_eq!(Procurement::find_or_fail(procurement.id).await?.title, "Source title");
    assert_eq!(
        IntegrityViolationLog::query().first_or_fail().await?.recovery_status,
        "restored"
    );
    http.assert_sent_count(25);

    Ok(())
}

#[laravel::test(app = multichain_test_app)]
async fn auto_repair_removes_an_unauthorized_procurement_after_a_complete_chain_read(
    app: Application,
) -> laravel::Result<()> {
    let unauthorized = create!(Procurement {
        pr_number: "PR-2026-099",
        title: "Injected procurement",
        category: "goods",
        procurement_mode: "competitive_bidding",
        abc_amount: Decimal::from(125_000),
        ..
    })
    .await?;
    let chain_item = json!({
        "txid": "metadata-tx-100",
        "keys": ["PR-2026-100"],
        "data": { "json": {
            "pr_number": "PR-2026-100",
            "title": "On-chain procurement",
            "category": "goods",
            "procurement_mode": "competitive_bidding",
            "abc_amount": "250000",
            "status": "draft"
        }}
    });
    let metadata_response = json!({ "result": [chain_item.clone()], "error": null });
    let empty = json!({ "result": [], "error": null });
    let mut responses = client::sequence().push(metadata_response.clone());
    for _ in 0..7 {
        responses = responses.push(empty.clone());
    }
    responses = responses.push(metadata_response.clone());
    for _ in 0..7 {
        responses = responses.push(empty.clone());
    }
    responses = responses.push(metadata_response);
    for _ in 0..7 {
        responses = responses.push(empty.clone());
    }
    responses = responses
        .push(json!({ "result": "unauthorized-recovery-tx", "error": null }))
        .push(json!({ "result": "deleted-row-recovery-tx", "error": null }));
    let http = client::fake().with("127.0.0.1:4786/", responses);
    let multichain = app.resolve::<MultiChain>().await;

    let findings = integrity_verification::verify_all(&multichain, "unauthorized-run", "manual").await?;
    assert_eq!(findings.violations["unauthorized_record"], 1);
    assert_eq!(findings.violations["row_deleted"], 1);
    let repairs = integrity_repairs::restore_run("unauthorized-run", "Integrity admin", &multichain).await?;

    assert_eq!(repairs.restored, 2);
    assert_eq!(repairs.failed, 0);
    assert!(Procurement::find(unauthorized.id).await?.is_none());
    assert_eq!(
        Procurement::query()
            .filter(Procurement::pr_number.eq("PR-2026-100"))
            .count()
            .await?,
        1
    );
    assert_eq!(
        IntegrityViolationLog::query()
            .filter(IntegrityViolationLog::verification_run_id.eq(Some("unauthorized-run".to_owned())))
            .filter(IntegrityViolationLog::recovery_status.eq("restored"))
            .count()
            .await?,
        2
    );
    http.assert_sent_count(26);

    Ok(())
}

#[laravel::test(app = multichain_test_app)]
async fn verification_job_stores_completed_result_when_no_breaches_are_found(app: Application) -> laravel::Result<()> {
    let mut responses = client::sequence();
    for _ in 0..8 {
        responses = responses.push(json!({ "result": [], "error": null }));
    }
    let http = client::fake().with("127.0.0.1:4786/", responses);
    let cache_key = "integrity:verification:test-run".to_owned();
    let active_key = format!("{cache_key}:active");

    app.job(RunIntegrityVerification {
        cache_key: cache_key.clone(),
        active_key,
        run_id: "test-run".to_owned(),
        actor_name: "Integrity admin".to_owned(),
        auto_repair: true,
    })
    .await
    .assert_succeeded();

    let status: Option<serde_json::Value> = cache::get(&cache_key).await?;
    let status = status.expect("verification status should be cached");
    assert_eq!(status["status"], "completed");
    assert_eq!(status["result"]["run_id"], "test-run");
    assert_eq!(status["result"]["verified"], 0);
    assert_eq!(status["result"]["restored"], 0);
    assert_eq!(status["result"]["failed"], 0);
    assert_eq!(status["result"]["violations"], json!({}));
    http.assert_sent_count(8);

    Ok(())
}

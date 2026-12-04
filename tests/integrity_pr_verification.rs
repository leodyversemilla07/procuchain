use app::models::{IntegrityViolationLog, Procurement};
use app::services::{integrity_verification, multichain::MultiChain};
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

async fn procurement(pr_number: &str, txid: &str) -> laravel::Result<Procurement> {
    create!(Procurement {
        pr_number: pr_number,
        title: "Tampered title",
        category: "goods",
        procurement_mode: "competitive_bidding",
        abc_amount: Decimal::from(125_000),
        metadata_txid: Some(txid.to_owned()),
        ..
    })
    .await
}

#[laravel::test(app = multichain_test_app)]
async fn pr_scoped_verification_only_reports_the_requested_procurement(app: Application) -> laravel::Result<()> {
    let target = procurement("PR-2026-201", "target-tx").await?;
    let other = procurement("PR-2026-202", "other-tx").await?;
    let mut target_chain = target.blockchain_metadata();
    target_chain["title"] = json!("Source title");
    let mut other_chain = other.blockchain_metadata();
    other_chain["title"] = json!("Other source title");

    let http = client::fake().with("127.0.0.1:4786/", move |request: &client::Request| {
        let result =
            if request.data()["method"] == "liststreamitems" && request.data()["params"][0] == "procurement.metadata" {
                json!([
                    {
                        "txid": "target-tx",
                        "keys": ["PR-2026-201"],
                        "data": { "json": target_chain }
                    },
                    {
                        "txid": "other-tx",
                        "keys": ["PR-2026-202"],
                        "data": { "json": other_chain }
                    }
                ])
            } else {
                json!([])
            };
        json!({ "result": result, "error": null })
    });
    let multichain = app.resolve::<MultiChain>().await;

    let counts = integrity_verification::verify_pr(&multichain, "pr-run-1", "manual", "PR-2026-201").await?;

    assert_eq!(counts.verified, 1);
    assert_eq!(counts.violations["content_mismatch"], 1);

    let violations = IntegrityViolationLog::query().get().await?;
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].stream_key, "PR-2026-201");
    assert_eq!(violations[0].verification_run_id.as_deref(), Some("pr-run-1"));

    let report = integrity_verification::generate_report("pr-run-1").await?;
    assert_eq!(report.total_violations, 1);
    assert_eq!(report.critical, 1);
    assert_eq!(report.pending, 1);
    assert_eq!(report.by_type["content_mismatch"], 1);

    let missing = integrity_verification::generate_report("pr-run-2").await?;
    assert_eq!(missing.total_violations, 0);

    http.assert_sent(|request| request.data()["params"][0] == "procurement.metadata");
    Ok(())
}

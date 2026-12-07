use app::models::{BlockchainFile, IntegrityViolationLog, Procurement, ProcurementStage};
use app::services::{
    integrity_verification, integrity_verification::BlockchainVerificationIndex, multichain::MultiChain,
};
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

#[test]
fn record_comparison_ignores_operational_fields_and_equivalent_values() {
    let differences = integrity_verification::compare_records(
        &json!({
            "title": "Tampered",
            "count": 12,
            "empty": "",
            "status": "ready",
            "occurred_at": "2026-12-03T10:00:00+00:00",
            "created_at": "different",
        }),
        &json!({
            "title": "Original",
            "count": "12",
            "empty": null,
            "status": "ready",
            "occurred_at": "2026-12-03T10:00:00Z",
            "created_at": "source timestamp",
        }),
    );

    assert_eq!(
        differences,
        [json!({
            "field": "title",
            "old_value": "Original",
            "new_value": "Tampered",
        })]
    );
}

#[test]
fn payload_projection_maps_chain_fields_to_the_mirror_schema() {
    let projected = integrity_verification::project_payload(
        "procurement_documents",
        &json!({
            "pr_number": "PR-2026-001",
            "file_name": "request.pdf",
            "timestamp": "2026-12-03T10:00:00Z",
        }),
        Some(42),
    );

    assert_eq!(projected["filename"], "request.pdf");
    assert_eq!(projected["uploaded_at"], "2026-12-03T10:00:00Z");
    assert_eq!(projected["procurement_id"], 42);
}

#[laravel::test(app = multichain_test_app)]
async fn procurement_verification_records_mirror_mismatches_and_missing_rows(app: Application) -> laravel::Result<()> {
    let procurement = create!(Procurement {
        pr_number: "PR-2026-001",
        title: "Tampered title",
        category: "goods",
        procurement_mode: "competitive_bidding",
        abc_amount: Decimal::from(125_000),
        metadata_txid: Some("metadata-tx-1".to_owned()),
        ..
    })
    .await?;
    let mut chain_record = procurement.blockchain_metadata();
    chain_record["title"] = json!("Source title");
    let http = client::fake().with(
        "127.0.0.1:4786/",
        json!({
            "result": [
                {
                    "txid": "metadata-tx-1",
                    "keys": ["PR-2026-001"],
                    "data": { "json": chain_record }
                },
                {
                    "txid": "metadata-tx-2",
                    "keys": ["PR-2026-002"],
                    "data": { "json": {
                        "pr_number": "PR-2026-002",
                        "title": "Missing from mirror",
                        "category": "goods",
                        "procurement_mode": "competitive_bidding"
                    }}
                }
            ],
            "error": null
        }),
    );
    let multichain = app.resolve::<MultiChain>().await;

    let counts = integrity_verification::verify_procurements(&multichain, "manual-run-1", "manual").await?;

    assert_eq!(counts.verified, 1);
    assert_eq!(counts.violations["content_mismatch"], 1);
    assert_eq!(counts.violations["row_deleted"], 1);
    assert!(Procurement::find_or_fail(procurement.id).await?.has_breach);

    let mismatch = IntegrityViolationLog::query()
        .filter(IntegrityViolationLog::violation_type.eq("content_mismatch"))
        .first_or_fail()
        .await?;
    assert_eq!(mismatch.stream_key, "PR-2026-001");
    assert_eq!(mismatch.verification_run_id.as_deref(), Some("manual-run-1"));
    assert_eq!(mismatch.field_differences.as_ref().unwrap()[0]["field"], "title");

    let deleted = IntegrityViolationLog::query()
        .filter(IntegrityViolationLog::violation_type.eq("row_deleted"))
        .first_or_fail()
        .await?;
    assert_eq!(deleted.stream_key, "PR-2026-002");
    assert_eq!(deleted.txid.as_deref(), Some("metadata-tx-2"));
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test(app = multichain_test_app)]
async fn stale_record_hashes_refresh_after_chain_confirmation(app: Application) -> laravel::Result<()> {
    let procurement = create!(Procurement {
        pr_number: "PR-2026-003",
        title: "Office supplies",
        category: "goods",
        procurement_mode: "competitive_bidding",
        abc_amount: Decimal::from(125_000),
        metadata_txid: Some("metadata-tx-3".to_owned()),
        data_hash: Some("stale-hash".to_owned()),
        blockchain_hash: Some("stale-hash".to_owned()),
        ..
    })
    .await?;
    let stale_violation = create!(IntegrityViolationLog {
        stream: "procurement.metadata",
        stream_key: "PR-2026-003",
        txid: Some("metadata-tx-3".to_owned()),
        violation_type: "hash_mismatch",
        severity: "critical",
        field_differences: Some(
            json!([{ "field": "title", "old_value": "Source title", "new_value": "Office supplies" }])
        ),
        record_id: Some(procurement.id),
        verification_run_id: Some("previous-run".to_owned()),
        source: "manual",
        created_at: laravel::now().timestamp(),
        ..
    })
    .await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        json!({
            "result": [{
                "txid": "metadata-tx-3",
                "keys": ["PR-2026-003"],
                "data": { "json": procurement.blockchain_metadata() }
            }],
            "error": null
        }),
    );
    let multichain = app.resolve::<MultiChain>().await;

    let counts = integrity_verification::verify_procurements(&multichain, "manual-run-3", "manual").await?;

    assert!(counts.violations.is_empty());
    let refreshed = Procurement::find_or_fail(procurement.id).await?;
    assert!(refreshed.data_hash.is_some());
    assert_eq!(refreshed.data_hash, refreshed.blockchain_hash);
    assert!(refreshed.last_verified_at.is_some());
    assert!(!refreshed.has_breach);
    let stale_violation = IntegrityViolationLog::find_or_fail(stale_violation.id).await?;
    assert_eq!(stale_violation.recovery_status, "skipped");
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test(app = multichain_test_app)]
async fn record_hash_mismatches_are_reported_with_field_differences(app: Application) -> laravel::Result<()> {
    let procurement = create!(Procurement {
        pr_number: "PR-2026-004",
        title: "Tampered title",
        category: "goods",
        procurement_mode: "competitive_bidding",
        abc_amount: Decimal::from(125_000),
        metadata_txid: Some("metadata-tx-4".to_owned()),
        data_hash: Some("stale-hash".to_owned()),
        blockchain_hash: Some("stale-hash".to_owned()),
        ..
    })
    .await?;
    let mut chain_record = procurement.blockchain_metadata();
    chain_record["title"] = json!("Source title");
    let http = client::fake().with(
        "127.0.0.1:4786/",
        json!({
            "result": [{
                "txid": "metadata-tx-4",
                "keys": ["PR-2026-004"],
                "data": { "json": chain_record }
            }],
            "error": null
        }),
    );
    let multichain = app.resolve::<MultiChain>().await;

    let counts = integrity_verification::verify_procurements(&multichain, "manual-run-4", "manual").await?;

    assert_eq!(counts.violations.len(), 1);
    assert_eq!(counts.violations["hash_mismatch"], 1);
    let hash_violation = IntegrityViolationLog::query()
        .filter(IntegrityViolationLog::violation_type.eq("hash_mismatch"))
        .first_or_fail()
        .await?;
    assert_eq!(hash_violation.record_id, Some(procurement.id));
    assert_eq!(hash_violation.field_differences.as_ref().unwrap()[0]["field"], "title");
    assert!(Procurement::find_or_fail(procurement.id).await?.has_breach);
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test(app = multichain_test_app)]
async fn full_verification_records_mirror_mismatches_across_streams(app: Application) -> laravel::Result<()> {
    let entered_at = laravel::now();
    let procurement = create!(Procurement {
        pr_number: "PR-2026-010",
        title: "Office supplies",
        category: "goods",
        procurement_mode: "competitive_bidding",
        abc_amount: Decimal::from(125_000),
        metadata_txid: Some("metadata-tx-10".to_owned()),
        current_status: Some("procurement_initiated".to_owned()),
        ..
    })
    .await?;
    let stage = create!(ProcurementStage {
        procurement_id: procurement.id,
        stage: "procurement_initiation",
        status: "procurement_initiated",
        entered_at: entered_at.clone(),
        txid: Some("status-tx-10".to_owned()),
        data_hash: Some("stale-hash".to_owned()),
        blockchain_hash: Some("stale-hash".to_owned()),
        is_blockchain_verified: true,
        has_breach: false,
        ..
    })
    .await?;
    let file = create!(BlockchainFile {
        file_key: "PR-2026-010/request.pdf",
        filename: "tampered.pdf",
        mime_type: "application/pdf",
        size: 128,
        hash: "file-content-hash",
        storage_method: "on_chain",
        data_txid: Some("file-data-tx".to_owned()),
        data_key: Some("PR-2026-010_request.pdf".to_owned()),
        pr_number: Some("PR-2026-010".to_owned()),
        stage: Some("procurement_initiation".to_owned()),
        document_type: Some("purchase_request".to_owned()),
        txid: Some("file-metadata-tx".to_owned()),
        data_hash: Some("stale-hash".to_owned()),
        blockchain_hash: Some("stale-hash".to_owned()),
        stored_at: entered_at.clone(),
        ..
    })
    .await?;
    let legacy_violation = create!(IntegrityViolationLog {
        stream: "File.metadata",
        stream_key: &file.file_key,
        txid: file.txid.clone(),
        record_id: Some(file.id),
        violation_type: "hash_mismatch",
        severity: "critical",
        recovery_status: "pending",
        source: "manual",
        ..
    })
    .await?;
    let metadata = procurement.blockchain_metadata();
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({
                "result": [{
                    "txid": "metadata-tx-10",
                    "keys": ["PR-2026-010"],
                    "data": { "json": metadata }
                }],
                "error": null
            }))
            .push(json!({
                "result": [{
                    "txid": "status-tx-10",
                    "keys": ["PR-2026-010"],
                    "data": { "json": {
                        "pr_number": "PR-2026-010",
                        "stage": stage.stage,
                        "current_status": "tampered_status",
                        "previous_status": stage.previous_status,
                        "timestamp": entered_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                        "user_address": stage.user_address,
                        "user_name": stage.user_name,
                        "metadata": stage.metadata,
                    }}
                }],
                "error": null
            }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({ "result": [], "error": null }))
            .push(json!({
                "result": [{
                    "txid": "file-metadata-tx",
                    "keys": ["PR-2026-010_request.pdf"],
                    "data": { "json": {
                        "file_key": "PR-2026-010/request.pdf",
                        "filename": "request.pdf",
                        "mime_type": "application/pdf",
                        "size": 128,
                        "hash": "file-content-hash",
                        "storage_method": "on_chain"
                    }}
                }],
                "error": null
            })),
    );
    let multichain = app.resolve::<MultiChain>().await;

    let counts = integrity_verification::verify_all(&multichain, "manual-run-full", "manual").await?;

    assert_eq!(counts.verified, 3);
    assert_eq!(counts.violations["content_mismatch"], 1);
    assert_eq!(counts.violations["hash_mismatch"], 2);
    let violations = IntegrityViolationLog::query().get().await?;
    assert_eq!(violations.len(), 4);
    assert_eq!(
        IntegrityViolationLog::find_or_fail(legacy_violation.id)
            .await?
            .recovery_status,
        "superseded"
    );
    assert!(violations.iter().any(|violation| {
        violation.stream == "procurement.metadata"
            && violation.violation_type == "content_mismatch"
            && violation
                .field_differences
                .as_ref()
                .is_some_and(|differences| differences[0]["field"] == "current_status")
    }));
    assert!(violations.iter().any(|violation| {
        violation.stream == "file.metadata"
            && violation.violation_type == "hash_mismatch"
            && violation.record_id == Some(file.id)
    }));
    assert!(violations.iter().any(|violation| {
        violation.violation_type == "hash_mismatch"
            && violation.stream == "procurement.status"
            && violation.record_id == Some(stage.id)
    }));
    http.assert_sent_count(8);

    Ok(())
}

#[laravel::test(app = multichain_test_app)]
async fn verification_index_loads_each_stream_once_and_indexes_transactions_and_keys(
    app: Application,
) -> laravel::Result<()> {
    let http = client::fake().with(
        "127.0.0.1:4786/",
        json!({
            "result": [
                {
                    "txid": "metadata-tx-1",
                    "keys": ["PR-2026-001"],
                    "data": { "json": { "pr_number": "PR-2026-001", "title": "First" } }
                },
                {
                    "txid": "metadata-tx-2",
                    "keys": ["PR-2026-001"],
                    "data": { "json": { "pr_number": "PR-2026-001", "title": "Latest" } }
                },
                {
                    "txid": "metadata-tx-3",
                    "keys": ["PR-2026-002"],
                    "data": "{\"title\":\"Second\"}"
                }
            ],
            "error": null
        }),
    );
    let multichain = app.resolve::<MultiChain>().await;
    let mut index = BlockchainVerificationIndex::default();

    index.load_stream(&multichain, "procurement.metadata").await?;
    index.load_stream(&multichain, "procurement.metadata").await?;

    assert!(index.is_loaded("procurement.metadata"));
    assert_eq!(index.items("procurement.metadata").len(), 3);
    assert_eq!(
        index
            .json_by_txid("procurement.metadata", Some("metadata-tx-1"))
            .unwrap()["title"],
        "First"
    );
    assert_eq!(
        index
            .latest_json_by_pr_number("procurement.metadata", "PR-2026-001")
            .unwrap()["title"],
        "Latest"
    );
    assert_eq!(index.items_by_pr_number("procurement.metadata", "PR-2026-001").len(), 2);
    assert!(index.has_txid("procurement.metadata", Some("metadata-tx-3")));
    assert!(!index.has_txid("procurement.metadata", Some("missing")));

    let mut txids = index.txids("procurement.metadata");
    txids.sort_unstable();
    assert_eq!(txids, ["metadata-tx-1", "metadata-tx-2", "metadata-tx-3"]);
    assert_eq!(index.pr_numbers("procurement.metadata"), ["PR-2026-001", "PR-2026-002"]);
    http.assert_sent_count(1);

    Ok(())
}

use app::models::{
    BlockchainFile, Procurement, ProcurementArchive, ProcurementDocument, ProcurementDocumentCorrection,
    ProcurementEvent, ProcurementMetadataCorrection, ProcurementStage, User,
};
use laravel::http::client;
use laravel::model::update;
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

fn item(txid: &str, blocktime: i64, data: serde_json::Value) -> serde_json::Value {
    json!({
        "txid": txid,
        "blocktime": blocktime,
        "data": { "json": data },
    })
}

fn metadata_item() -> serde_json::Value {
    item(
        "metadata-txid",
        1,
        json!({
            "pr_number": "PR-2026-001-0901",
            "app_reference": "AIP-2026-0901",
            "title": "Office supplies",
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
            "created_at": "2026-12-03T08:00:00Z",
        }),
    )
}

fn status_item() -> serde_json::Value {
    item(
        "status-txid",
        2,
        json!({
            "pr_number": "PR-2026-001-0901",
            "procurement_title": "Office supplies",
            "stage": "procurement_initiation",
            "current_status": "procurement_initiated",
            "previous_status": null,
            "user_address": "secretariat-address",
            "timestamp": "2026-12-03T08:01:00Z",
            "metadata": { "initiated_by": "BAC Secretariat" },
        }),
    )
}

fn document_item() -> serde_json::Value {
    item(
        "document-stream-txid",
        3,
        json!({
            "pr_number": "PR-2026-001-0901",
            "stage": "procurement_initiation",
            "document_type": "procurement_initiation_document",
            "file_key": "PR-2026-001-0901/initiation.pdf",
            "file_name": "initiation.pdf",
            "file_size": 1024,
            "mime_type": "application/pdf",
            "hash": "sha256-value",
            "data_txid": "file-data-txid",
            "uploaded_by": "BAC Secretariat",
            "user_address": "secretariat-address",
            "timestamp": "2026-12-03T08:02:00Z",
        }),
    )
}

fn event_item() -> serde_json::Value {
    item(
        "event-txid",
        4,
        json!({
            "pr_number": "PR-2026-001-0901",
            "stage": "procurement_initiation",
            "event_type": "document_upload",
            "category": "document",
            "severity": "info",
            "details": "Initiation document uploaded",
            "document_count": 1,
            "user_address": "secretariat-address",
            "timestamp": "2026-12-03T08:02:00Z",
        }),
    )
}

fn correction_item() -> serde_json::Value {
    item(
        "document-correction-txid",
        5,
        json!({
            "pr_number": "PR-2026-001-0901",
            "original_txid": "file-data-txid",
            "original_document_hash": "original-hash",
            "correction_type": "replacement",
            "action": "replace",
            "reason": "Replace the unreadable file",
            "corrected_by": { "name": "Administrator" },
            "user_address": "admin-address",
            "corrected_metadata": { "data_txid": "replacement-data-txid" },
            "timestamp": "2026-12-03T08:03:00Z",
        }),
    )
}

fn archive_item() -> serde_json::Value {
    item(
        "archive-txid",
        5,
        json!({
            "pr_number": "PR-2026-001-0901",
            "action": "archive",
            "reason": "Completed",
            "user_id": 15,
            "user_address": "admin-address",
            "timestamp": "2026-12-03T08:03:00Z",
        }),
    )
}

fn metadata_correction_item() -> serde_json::Value {
    item(
        "metadata-correction-txid",
        6,
        json!({
            "pr_number": "PR-2026-001-0901",
            "correction_type": "metadata",
            "reason": "Corrected the title",
            "corrected_by": "Administrator",
            "user_address": "admin-address",
            "original_values": { "title": "Office supply" },
            "corrected_values": { "title": "Office supplies" },
            "changed_fields": { "title": { "original": "Office supply", "corrected": "Office supplies" } },
            "timestamp": "2026-12-03T08:04:00Z",
        }),
    )
}

fn blockchain_file_item() -> serde_json::Value {
    item(
        "file-metadata-txid",
        7,
        json!({
            "file_key": "PR-2026-001-0901/initiation.pdf",
            "filename": "initiation.pdf",
            "mime_type": "application/pdf",
            "size": 1024,
            "hash": "sha256-value",
            "storage_method": "on_chain",
            "data_txid": "file-data-txid",
            "data_key": "PR-2026-001-0901_initiation.pdf",
            "chunk_txids": [{ "txid": "file-data-txid" }],
        }),
    )
}

#[laravel::test]
async fn only_admins_can_sync_blockchain_records(app: Application) -> laravel::Result<()> {
    app.post("/admin/sync-blockchain").await.assert_redirect_to("/login");

    let user = User::factory().create().await?;
    app.post("/admin/sync-blockchain")
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_sync_procurement_records_from_multichain_idempotently(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": [metadata_item()], "error": null }))
            .push(json!({ "result": [status_item()], "error": null }))
            .push(json!({ "result": [document_item()], "error": null }))
            .push(json!({ "result": [event_item()], "error": null }))
            .push(json!({ "result": [correction_item()], "error": null }))
            .push(json!({ "result": [archive_item()], "error": null }))
            .push(json!({ "result": [metadata_correction_item()], "error": null }))
            .push(json!({ "result": [blockchain_file_item()], "error": null }))
            .push(json!({ "result": [metadata_item()], "error": null }))
            .push(json!({ "result": [status_item()], "error": null }))
            .push(json!({ "result": [document_item()], "error": null }))
            .push(json!({ "result": [event_item()], "error": null }))
            .push(json!({ "result": [correction_item()], "error": null }))
            .push(json!({ "result": [archive_item()], "error": null }))
            .push(json!({ "result": [metadata_correction_item()], "error": null }))
            .push(json!({ "result": [blockchain_file_item()], "error": null })),
    );

    for _ in 0..2 {
        app.post("/admin/sync-blockchain")
            .acting_as(&admin)
            .await
            .assert_json_path("success", true)
            .assert_json_path("synced.procurements", 1)
            .assert_json_path("synced.stages", 1)
            .assert_json_path("synced.documents", 1)
            .assert_json_path("synced.events", 1)
            .assert_json_path("synced.corrections", 1)
            .assert_json_path("synced.archives", 1)
            .assert_json_path("synced.metadata_corrections", 1)
            .assert_json_path("synced.Files", 1);
    }

    let procurement = Procurement::query()
        .filter(Procurement::pr_number.eq("PR-2026-001-0901"))
        .first_or_fail()
        .await?;
    assert_eq!(procurement.current_status.as_deref(), Some("procurement_initiated"));
    assert_eq!(procurement.documents_count, 1);
    assert!(procurement.is_blockchain_verified);
    assert!(procurement.data_hash.is_some());
    assert_eq!(procurement.data_hash, procurement.blockchain_hash);

    let stage = ProcurementStage::query()
        .filter(ProcurementStage::txid.eq(Some("status-txid".to_owned())))
        .first_or_fail()
        .await?;
    assert_eq!(stage.status, "procurement_initiated");
    assert!(stage.is_blockchain_verified);
    assert!(stage.data_hash.is_some());
    assert_eq!(stage.data_hash, stage.blockchain_hash);

    let document = ProcurementDocument::query()
        .filter(ProcurementDocument::file_key.eq("PR-2026-001-0901/initiation.pdf"))
        .first_or_fail()
        .await?;
    assert_eq!(document.txid.as_deref(), Some("file-data-txid"));
    assert_eq!(document.blockchain_write_status, "done");
    assert!(document.data_hash.is_some());
    assert_eq!(document.data_hash, document.blockchain_hash);

    let event = ProcurementEvent::query()
        .filter(ProcurementEvent::txid.eq(Some("event-txid".to_owned())))
        .first_or_fail()
        .await?;
    assert_eq!(event.event_type, "document_upload");
    assert!(event.data_hash.is_some());
    assert_eq!(event.data_hash, event.blockchain_hash);

    let document_correction = ProcurementDocumentCorrection::query()
        .filter(ProcurementDocumentCorrection::txid.eq(Some("document-correction-txid".to_owned())))
        .first_or_fail()
        .await?;
    assert_eq!(document_correction.original_document_hash, "original-hash");
    assert_eq!(document_correction.corrected_by, "Administrator");
    assert!(document_correction.data_hash.is_some());
    assert_eq!(document_correction.data_hash, document_correction.blockchain_hash);
    assert_eq!(
        ProcurementDocumentCorrection::query()
            .filter(ProcurementDocumentCorrection::txid.eq(Some("document-correction-txid".to_owned())))
            .count()
            .await?,
        1
    );

    let archive = ProcurementArchive::query()
        .filter(ProcurementArchive::txid.eq(Some("archive-txid".to_owned())))
        .first_or_fail()
        .await?;
    assert_eq!(archive.action, "archive");
    assert!(archive.data_hash.is_some());
    assert_eq!(archive.data_hash, archive.blockchain_hash);

    let correction = ProcurementMetadataCorrection::query()
        .filter(ProcurementMetadataCorrection::txid.eq(Some("metadata-correction-txid".to_owned())))
        .first_or_fail()
        .await?;
    assert_eq!(correction.corrected_values["title"], "Office supplies");
    assert!(correction.data_hash.is_some());
    assert_eq!(correction.data_hash, correction.blockchain_hash);

    let file = BlockchainFile::query()
        .filter(BlockchainFile::file_key.eq("PR-2026-001-0901/initiation.pdf"))
        .first_or_fail()
        .await?;
    assert_eq!(file.data_txid.as_deref(), Some("file-data-txid"));
    assert!(file.data_hash.is_some());
    assert_eq!(file.data_hash, file.blockchain_hash);
    assert_eq!(
        file.additional_metadata.as_ref().unwrap()["chunk_txids"][0]["txid"],
        "file-data-txid"
    );
    http.assert_sent_count(16);

    Ok(())
}

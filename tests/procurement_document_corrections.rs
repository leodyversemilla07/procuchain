use app::jobs::publish_procurement_document_correction::PublishProcurementDocumentCorrection;
use app::models::{Procurement, ProcurementDocument, ProcurementDocumentCorrection, User};
use laravel::model::{create, update};
use laravel::{http::client, queue, storage, testing::prelude::*};
use serde_json::json;

async fn secretariat() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned())
    })
    .await?;
    Ok(user)
}

async fn create_procurement(app: &Application, user: &User, pr_number: &str) -> laravel::Result<Procurement> {
    let _queue = queue::fake();
    app.post("/bac-secretariat/initiate-procurement")
        .acting_as(user)
        .json(json!({
            "pr_number": pr_number,
            "app_reference": "AIP-2026-001",
            "title": "Office supplies",
            "description": "Office Supplies and Materials",
            "abc_amount": "100000.00",
            "funding_source": "General Fund",
            "category": "goods",
            "procurement_mode": "competitive_bidding",
            "office": "Municipal Hall",
            "prepared_by": "BAC Secretariat",
        }))
        .await
        .assert_status(202);
    let mut procurement = Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first_or_fail()
        .await?;
    update!(procurement {
        blockchain_write_status: "done".to_owned(),
    })
    .await?;
    Ok(procurement)
}

async fn create_document(procurement: &Procurement, user: &User, txid: &str) -> laravel::Result<ProcurementDocument> {
    create!(ProcurementDocument {
        procurement_id: procurement.id,
        document_type: "procurement_initiation_document",
        stage: "procurement_initiation",
        filename: "initiation.pdf",
        file_key: "PR-2026-001-0801/initiation.pdf",
        storage_path: "documents/initiation.pdf",
        mime_type: Some("application/pdf".to_owned()),
        file_size: 100,
        hash: "original-hash",
        description: None::<String>,
        uploaded_by: &user.name,
        user_address: None::<String>,
        txid: Some(txid),
        blockchain_write_status: "done",
        blockchain_write_error: None::<String>,
        job_id: None::<String>,
        is_blockchain_verified: false,
        has_breach: false,
        is_active: true,
        uploaded_at: laravel::now(),
        ..
    })
    .await
}

fn replacement_pdf() -> laravel::http::client::Attachment {
    laravel::http::client::Attachment::from_data(b"%PDF-1.4\ncorrected\n%%EOF".to_vec(), "corrected.pdf")
}

#[laravel::test]
async fn owner_can_queue_document_invalidation(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0801").await?;
    create_document(&procurement, &user, "document-original-txid").await?;

    app.post("/documents/document-original-txid/correct")
        .acting_as(&user)
        .from("/procurements/PR-2026-001-0801/corrections")
        .form([
            ("correction_type", "invalidate"),
            (
                "correction_reason",
                "This uploaded document contains an incorrect version.",
            ),
        ])
        .await
        .assert_redirect();

    queue.assert_pushed_where::<PublishProcurementDocumentCorrection>(|job| {
        job.procurement.pr_number == "PR-2026-001-0801"
            && job.correction.original_txid == "document-original-txid"
            && job.correction.action == "invalidate"
            && job.corrected_file_path.is_none()
    });
    assert_eq!(ProcurementDocumentCorrection::query().count().await?, 1);

    app.get("/procurements/PR-2026-001-0801/corrections")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("documents.0.blockchain_txid", "document-original-txid");
    app.get("/procurements/PR-2026-001-0801/corrections/history")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("count", 0);

    Ok(())
}

#[laravel::test]
async fn replacement_requires_a_valid_pdf_and_queues_file_publication(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = secretariat().await?;
    let queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0802").await?;
    create_document(&procurement, &user, "document-to-replace-txid").await?;

    app.post("/documents/document-to-replace-txid/correct")
        .acting_as(&user)
        .from("/procurements/PR-2026-001-0802/corrections")
        .attach("corrected_file", replacement_pdf())
        .form([
            ("correction_type", "replace"),
            (
                "correction_reason",
                "Replacing the document with the corrected signed version.",
            ),
        ])
        .await
        .assert_redirect();

    queue.assert_pushed_where::<PublishProcurementDocumentCorrection>(|job| {
        job.correction.action == "replace"
            && job.corrected_filename.as_deref() == Some("corrected.pdf")
            && job.corrected_file_path.is_some()
    });
    assert_eq!(ProcurementDocumentCorrection::query().count().await?, 1);
    drop(disk);

    Ok(())
}

#[laravel::test]
async fn another_secretariat_cannot_correct_the_document(app: Application) -> laravel::Result<()> {
    let owner = secretariat().await?;
    let other = secretariat().await?;
    let queue = queue::fake();
    let procurement = create_procurement(&app, &owner, "PR-2026-001-0803").await?;
    create_document(&procurement, &owner, "document-private-txid").await?;

    app.post("/documents/document-private-txid/correct")
        .acting_as(&other)
        .form([
            ("correction_type", "invalidate"),
            (
                "correction_reason",
                "This correction must be rejected for another owner.",
            ),
        ])
        .await
        .assert_forbidden();

    queue.assert_not_pushed::<PublishProcurementDocumentCorrection>();
    assert_eq!(ProcurementDocumentCorrection::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn document_correction_job_publishes_stream_record_and_replacement_metadata(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = secretariat().await?;
    let procurement = create_procurement(&app, &user, "PR-2026-001-0804").await?;
    let path = "corrections/replacement.pdf";
    storage::put(path, b"%PDF-1.4\ncorrected\n%%EOF").await?;
    let correction = create!(ProcurementDocumentCorrection {
        procurement_id: procurement.id,
        correction_type: "document_correction",
        action: "replace",
        reason: "Replacing the document with the corrected signed version.",
        original_txid: "document-job-txid",
        original_document_hash: "original-hash",
        corrected_by: &user.name,
        user_address: None::<String>,
        txid: None::<String>,
        corrected_metadata: None::<serde_json::Value>,
        blockchain_write_status: "pending",
        blockchain_write_error: None::<String>,
        job_id: None::<String>,
        corrected_at: laravel::now(),
        ..
    })
    .await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": "replacement-batch-txid", "error": null }))
            .push(json!({ "result": "correction-stream-txid", "error": null })),
    );

    app.job(PublishProcurementDocumentCorrection {
        procurement,
        correction,
        corrected_file_path: Some(path.to_owned()),
        corrected_filename: Some("corrected.pdf".to_owned()),
        corrected_mime_type: Some("application/pdf".to_owned()),
        corrected_file_size: Some(24),
        corrected_file_hash: Some("corrected-hash".to_owned()),
        corrected_file_key: Some("PR-2026-001-0804/corrected.pdf".to_owned()),
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let saved = ProcurementDocumentCorrection::query().first_or_fail().await?;
    assert_eq!(saved.txid.as_deref(), Some("correction-stream-txid"));
    assert_eq!(saved.blockchain_write_status, "done");
    assert_eq!(
        saved.corrected_metadata.as_ref().unwrap()["data_txid"],
        "replacement-batch-txid"
    );
    assert!(!disk.exists(path).await?);
    app.get("/procurements/PR-2026-001-0804/corrections/history")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("corrections.0.original_document_hash", "original-hash");
    http.assert_sent(|request| request.data()["params"][0] == "file.data");
    http.assert_sent(|request| request.data()["params"][0] == "procurement.corrections");
    Ok(())
}

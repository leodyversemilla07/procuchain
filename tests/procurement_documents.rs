use app::jobs::{publish_procurement::PublishProcurement, publish_procurement_document::PublishProcurementDocument};
use app::models::{Procurement, ProcurementDocument, User};
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::{queue, storage, testing::prelude::*};
use serde_json::json;

fn initiation_payload(pr_number: &str) -> serde_json::Value {
    json!({
        "pr_number": pr_number,
        "app_reference": "AIP-2026-001",
        "title": "Office supplies",
        "description": "Office Supplies and Materials",
        "other_description": "",
        "abc_amount": "100000.00",
        "funding_source": "General Fund",
        "other_funding_source": "",
        "category": "goods",
        "procurement_mode": "competitive_bidding",
        "negotiated_procurement_type": "",
        "office": "Municipal Hall",
        "end_user": "",
        "other_end_user": "",
        "prepared_by": "BAC Secretariat",
    })
}

async fn secretariat() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned())
    })
    .await?;
    Ok(user)
}

async fn create_procurement(app: &Application, user: &User, pr_number: &str) -> laravel::Result<Procurement> {
    app.post("/bac-secretariat/initiate-procurement")
        .acting_as(user)
        .json(initiation_payload(pr_number))
        .await
        .assert_status(202);
    Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first_or_fail()
        .await
}

#[laravel::test]
async fn procurement_blockchain_status_lists_confirmed_document_transactions(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0199").await?;
    create!(ProcurementDocument {
        procurement_id: procurement.id,
        document_type: "procurement_plan",
        stage: "procurement_initiation",
        filename: "plan.pdf",
        file_key: "PR-2026-001-0199/procurement_plan.pdf",
        storage_path: "procurements/plan.pdf",
        mime_type: Some("application/pdf".to_owned()),
        file_size: 128,
        hash: "document-hash",
        uploaded_by: "BAC Secretariat",
        txid: Some("document-txid".to_owned()),
        uploaded_at: laravel::now().timestamp(),
        ..
    })
    .await?;

    app.get("/procurements/PR-2026-001-0199/blockchain-status")
        .acting_as(&user)
        .await
        .assert_json_path("status", "confirmed")
        .assert_json_path("summary.pending", 0)
        .assert_json_path("summary.confirmed", 1)
        .assert_json_path("summary.total", 1)
        .assert_json_path("documents.0.file_name", "plan.pdf")
        .assert_json_path("documents.0.blockchain_txid", "document-txid");

    let other_user = User::factory().create().await?;
    app.get("/procurements/PR-2026-001-0199/blockchain-status")
        .acting_as(&other_user)
        .await
        .assert_forbidden();

    Ok(())
}

fn pdf_attachment() -> Attachment {
    Attachment::from_data(b"%PDF-1.4\nProcuChain test document\n%%EOF".to_vec(), "initiation.pdf")
}

fn pdf_attachment_of_size(size: usize) -> Attachment {
    let mut bytes = vec![b'x'; size];
    bytes[..8].copy_from_slice(b"%PDF-1.4");
    bytes[size - 5..].copy_from_slice(b"%%EOF");
    Attachment::from_data(bytes, "large-initiation.pdf")
}

#[laravel::test]
async fn secretariat_can_open_a_configured_procurement_stage(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0201").await?;

    app.get("/bac-secretariat/procurement/PR-2026-001-0201/procurement_initiation")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("bac-secretariat/stage-upload")
        .equals(
            "documentGuide.required_documents.0.value",
            "procurement_initiation_document",
        )
        .equals("procurement.stage_value", "procurement_initiation");

    Ok(())
}

#[laravel::test]
async fn php_phase_routes_render_the_matching_procurement_stages(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0210").await?;

    app.get("/bac-secretariat/pre-procurement/PR-2026-001-0210/pre_procurement_conference")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("documentGuide.phase", "pre-procurement");
    app.get("/bac-secretariat/post-procurement/PR-2026-001-0210/notice_to_proceed")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("documentGuide.phase", "post-procurement");

    Ok(())
}

#[laravel::test]
async fn valid_stage_upload_is_saved_and_queued_for_multichain(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = secretariat().await?;
    let queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0202").await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0202/procurement_initiation/upload-document")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0202/procurement_initiation")
        .attach("document_file", pdf_attachment())
        .form([
            ("document_type", "procurement_initiation_document"),
            ("description", "Combined initiation documents"),
        ])
        .await
        .assert_status(202)
        .assert_json_path("status", "pending");

    let document = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .first_or_fail()
        .await?;
    assert_eq!(document.blockchain_write_status, "pending");
    assert_eq!(document.document_type, "procurement_initiation_document");
    assert_eq!(
        document.file_size,
        b"%PDF-1.4\nProcuChain test document\n%%EOF".len() as i64
    );
    assert!(disk.exists(&document.storage_path).await?);
    queue.assert_pushed_where::<PublishProcurementDocument>(|job| {
        job.procurement.pr_number == "PR-2026-001-0202"
            && job.document.document_type == "procurement_initiation_document"
    });

    Ok(())
}

#[laravel::test]
async fn document_job_publishes_file_data_and_document_metadata_to_multichain(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = secretariat().await?;
    let queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0205").await?;
    app.post("/bac-secretariat/procurement/PR-2026-001-0205/procurement_initiation/upload-document")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0205/procurement_initiation")
        .attach("document_file", pdf_attachment())
        .form([("document_type", "procurement_initiation_document")])
        .await
        .assert_status(202)
        .assert_json_path("status", "pending");
    let document = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .first_or_fail()
        .await?;
    let job_id = document.job_id.clone().expect("the upload job id is persisted");
    app.get(format!("/blockchain-job/{job_id}/status"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("status", "pending");
    queue.assert_pushed::<PublishProcurementDocument>();

    let http = laravel::http::client::fake().with(
        "127.0.0.1:4786/",
        laravel::http::client::sequence()
            .push(json!({ "result": "file-data-txid", "error": null }))
            .push(json!({ "result": "document-txid", "error": null }))
            .push(json!({ "result": "status-txid", "error": null }))
            .push(json!({ "result": "event-txid", "error": null })),
    );
    app.job(PublishProcurementDocument {
        procurement: procurement.clone(),
        document: document.clone(),
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let published = ProcurementDocument::query()
        .filter(ProcurementDocument::id.eq(document.id))
        .first_or_fail()
        .await?;
    assert_eq!(published.blockchain_write_status, "done");
    assert_eq!(published.txid.as_deref(), Some("file-data-txid"));
    app.get(format!("/blockchain-job/{job_id}/status"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("status", "done");
    assert!(!disk.exists(&document.storage_path).await?);
    let published_procurement = Procurement::query()
        .filter(Procurement::id.eq(procurement.id))
        .first_or_fail()
        .await?;
    assert_eq!(published_procurement.documents_count, 1);
    http.assert_sent_count(4);
    http.assert_sent(|request| {
        request.data()["method"] == "publishmulti" && request.data()["params"][0] == "File.data"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.documents"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.status"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.events"
    });

    Ok(())
}

#[laravel::test]
async fn large_document_is_chunked_before_multichain_publication(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = secretariat().await?;
    let queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0206").await?;
    app.post("/bac-secretariat/procurement/PR-2026-001-0206/procurement_initiation/upload-document")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0206/procurement_initiation")
        .attach("document_file", pdf_attachment_of_size(1_600_000))
        .form([("document_type", "procurement_initiation_document")])
        .await
        .assert_status(202)
        .assert_json_path("status", "pending");
    let document = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .first_or_fail()
        .await?;
    queue.assert_pushed::<PublishProcurementDocument>();

    let http = laravel::http::client::fake().with(
        "127.0.0.1:4786/",
        laravel::http::client::sequence()
            .push(json!({ "result": "chunk-1-txid", "error": null }))
            .push(json!({ "result": "chunk-2-txid", "error": null }))
            .push(json!({ "result": "file-metadata-txid", "error": null }))
            .push(json!({ "result": "document-txid", "error": null }))
            .push(json!({ "result": "status-txid", "error": null }))
            .push(json!({ "result": "event-txid", "error": null })),
    );
    app.job(PublishProcurementDocument {
        procurement,
        document,
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    http.assert_sent_count(6);
    http.assert_sent(|request| {
        request.data()["method"] == "publishmulti" && request.data()["params"][0] == "File.chunks"
    });
    http.assert_sent(|request| request.data()["method"] == "publish" && request.data()["params"][0] == "File.metadata");
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.documents"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.status"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.events"
    });

    Ok(())
}

#[laravel::test]
async fn only_the_procurement_owner_can_upload_stage_documents(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let other = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0203").await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0203/procurement_initiation/upload-document")
        .acting_as(&other)
        .attach("document_file", pdf_attachment())
        .form([("document_type", "procurement_initiation_document")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn stage_upload_rejects_document_types_outside_the_configured_stage(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0204").await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0204/procurement_initiation/upload-document")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0204/procurement_initiation")
        .attach("document_file", pdf_attachment())
        .form([("document_type", "pre_procurement_agenda")])
        .await
        .assert_redirect_back_with_errors(&["document_type"]);

    queue.assert_pushed_where::<PublishProcurement>(|_| true);
    assert_eq!(
        ProcurementDocument::query().count().await?,
        0,
        "invalid document stage values are not persisted",
    );

    Ok(())
}

#[laravel::test]
async fn stage_document_guide_and_completion_check_follow_active_workflow_configuration(
    app: Application,
) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0211").await?;

    app.get("/bac-secretariat/procurement/PR-2026-001-0211/procurement_initiation/document-guide")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("stage", "procurement_initiation")
        .assert_json_path("required_documents.0.value", "procurement_initiation_document");

    app.get("/bac-secretariat/procurement/PR-2026-001-0211/procurement_initiation/check-completion")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("can_complete", false)
        .assert_json_path("missing_documents.0", "procurement_initiation_document")
        .assert_json_path("completion_percentage", 0.0);

    Ok(())
}

#[laravel::test]
async fn php_procurement_initiation_document_routes_use_the_same_stage_workflow(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0213").await?;

    app.get("/bac-secretariat/procurement-initiation/PR-2026-001-0213")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("bac-secretariat/stage-upload")
        .equals("procurement.stage_value", "procurement_initiation");

    app.get("/bac-secretariat/procurement-initiation/PR-2026-001-0213/document-guide")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("stage", "procurement_initiation");

    app.post("/bac-secretariat/procurement-initiation/PR-2026-001-0213/validate-upload")
        .acting_as(&user)
        .json(json!({ "document_type": "procurement_initiation_document" }))
        .await
        .assert_ok()
        .assert_json_path("valid", true);

    app.post("/bac-secretariat/procurement-initiation/PR-2026-001-0213/upload-document")
        .acting_as(&user)
        .attach("document_file", pdf_attachment())
        .form([("document_type", "procurement_initiation_document")])
        .await
        .assert_status(202)
        .assert_json_path("status", "pending");

    assert_eq!(
        ProcurementDocument::query()
            .filter(ProcurementDocument::procurement_id.eq(procurement.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn stage_upload_validation_matches_php_warnings_and_errors(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0212").await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0212/procurement_initiation/validate-upload")
        .acting_as(&user)
        .json(json!({ "document_type": "pre_procurement_agenda" }))
        .await
        .assert_ok()
        .assert_json_path("valid", true)
        .assert_json_path("warnings.0", "Document type \"Pre-Procurement Conference Agenda\" is typically required for Pre-Procurement Conference stage, not Procurement Initiation. Please verify this is correct.");

    app.post("/bac-secretariat/procurement/PR-2026-001-0212/procurement_initiation/validate-upload")
        .acting_as(&user)
        .json(json!({ "document_type": "not_a_document" }))
        .await
        .assert_status(400)
        .assert_json_path("valid", false)
        .assert_json_path("errors.0", "Invalid document type");

    Ok(())
}

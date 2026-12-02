use app::models::{Procurement, ProcurementDocument, User};
use laravel::model::{create, update};
use laravel::{http::client, queue, testing::prelude::*};
use serde_json::json;
use sha2::{Digest, Sha256};

const PDF: &[u8] = b"%PDF-1.4\ndownloadable file\n%%EOF";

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

async fn create_document(procurement: &Procurement, user: &User) -> laravel::Result<()> {
    let hash = format!("{:x}", Sha256::digest(PDF));
    create!(ProcurementDocument {
        procurement_id: procurement.id,
        document_type: "procurement_initiation_document",
        stage: "procurement_initiation",
        filename: "initiation.pdf",
        file_key: format!("{}/initiation.pdf", procurement.pr_number),
        storage_path: "documents/initiation.pdf",
        mime_type: Some("application/pdf"),
        file_size: PDF.len() as i64,
        hash: &hash,
        uploaded_by: &user.name,
        txid: Some("download-txid"),
        blockchain_write_status: "done",
        is_blockchain_verified: false,
        has_breach: false,
        is_active: true,
        uploaded_at: laravel::now(),
        ..
    })
    .await?;
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[laravel::test]
async fn procurement_owners_can_view_a_verified_multichain_pdf(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0904").await?;
    create_document(&procurement, &user).await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": [{ "data": { "json": { "storage_method": "on_chain" } } }], "error": null }))
            .push(json!({ "result": { "txid": "download-txid", "data": hex(PDF) }, "error": null })),
    );

    app.get("/files/PR-2026-001-0904/initiation.pdf")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header("content-type", "application/pdf")
        .assert_header_contains("content-disposition", "inline")
        .assert_header("cache-control", "private, no-cache, no-store, must-revalidate");

    http.assert_sent_count(2);
    http.assert_sent(|request| request.data()["method"] == "liststreamkeyitems");
    http.assert_sent(|request| request.data()["method"] == "getstreamitem");
    Ok(())
}

#[laravel::test]
async fn another_secretariat_cannot_download_a_procurements_document(app: Application) -> laravel::Result<()> {
    let owner = secretariat().await?;
    let other = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &owner, "PR-2026-001-0905").await?;
    create_document(&procurement, &owner).await?;

    app.get("/files/PR-2026-001-0905/initiation.pdf")
        .acting_as(&other)
        .await
        .assert_forbidden();

    Ok(())
}

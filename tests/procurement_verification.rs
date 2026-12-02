use app::models::{Procurement, ProcurementDocument, User};
use laravel::model::{create, update};
use laravel::{http::client, queue, testing::prelude::*};
use serde_json::json;
use sha2::Digest;

const PDF: &[u8] = b"%PDF-1.4\nverified content\n%%EOF";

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
    let hash = format!("{:x}", sha2::Sha256::digest(PDF));
    create!(ProcurementDocument {
        procurement_id: procurement.id,
        document_type: "procurement_initiation_document",
        stage: "procurement_initiation",
        filename: "initiation.pdf",
        file_key: "PR-2026-001-0901/initiation.pdf",
        storage_path: "documents/initiation.pdf",
        mime_type: Some("application/pdf".to_owned()),
        file_size: PDF.len() as i64,
        hash: &hash,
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[laravel::test]
async fn verification_report_uses_configured_stage_requirements(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0901").await?;

    app.get("/procurement/PR-2026-001-0901/verification")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("procurements/verification")
        .equals("prNumber", "PR-2026-001-0901")
        .equals("report.stage", "procurement_initiation")
        .equals("report.completeness_result.is_complete", false);

    Ok(())
}

#[laravel::test]
async fn document_verification_compares_multichain_bytes_with_the_stored_hash(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0902").await?;
    create_document(&procurement, &user, "verification-txid").await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": [{ "data": { "json": { "storage_method": "on_chain" } } }], "error": null }))
            .push(json!({ "result": { "txid": "verification-txid", "data": hex(PDF) }, "error": null })),
    );

    app.post("/documents/verify/PR-2026-001-0901/initiation.pdf")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("result.hash_match", true);

    http.assert_sent_count(2);
    http.assert_sent(|request| request.data()["method"] == "liststreamkeyitems");
    http.assert_sent(|request| request.data()["method"] == "getstreamitem");
    Ok(())
}

#[laravel::test]
async fn procurement_verification_only_runs_the_requested_check(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0903").await?;

    app.post("/procurement/PR-2026-001-0903/verify")
        .acting_as(&user)
        .json(json!({ "verification_types": ["completeness"] }))
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("verification_types.0", "completeness")
        .assert_json_path("results.completeness.is_complete", false);

    Ok(())
}

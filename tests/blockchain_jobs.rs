use app::jobs::publish_procurement::PublishProcurement;
use app::models::{Procurement, User};
use app::services::blockchain_jobs;
use laravel::model::update;
use laravel::{queue, testing::prelude::*};
use serde_json::json;

async fn secretariat() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned())
    })
    .await?;
    Ok(user)
}

fn initiation_payload(pr_number: &str) -> serde_json::Value {
    json!({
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
    })
}

#[laravel::test]
async fn blockchain_job_status_is_scoped_to_the_requested_job(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    let response = app
        .post("/bac-secretariat/initiate-procurement")
        .acting_as(&user)
        .json(initiation_payload("PR-2026-001-0801"))
        .await;
    response.assert_status(202);
    queue.assert_pushed::<PublishProcurement>();

    let job_id = response.json()["job_id"].as_str().unwrap().to_owned();
    let procurement = Procurement::query()
        .filter(Procurement::pr_number.eq("PR-2026-001-0801"))
        .first_or_fail()
        .await?;

    blockchain_jobs::complete(&job_id, procurement.id, json!({ "txid": "procurement-txid" })).await?;

    app.get(format!("/blockchain-job/{job_id}/status"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("status", "done")
        .assert_json_path("result.txid", "procurement-txid");

    let other_job_id = "00000000-0000-7000-8000-000000000001";
    blockchain_jobs::start(other_job_id, procurement.id).await?;

    app.get(format!("/blockchain-job/{other_job_id}/status"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("status", "pending");

    Ok(())
}

#[laravel::test]
async fn blockchain_job_status_reports_a_failed_write(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    let response = app
        .post("/bac-secretariat/initiate-procurement")
        .acting_as(&user)
        .json(initiation_payload("PR-2026-001-0802"))
        .await;
    response.assert_status(202);
    queue.assert_pushed::<PublishProcurement>();

    let job_id = response.json()["job_id"].as_str().unwrap().to_owned();
    let procurement = Procurement::query()
        .filter(Procurement::pr_number.eq("PR-2026-001-0802"))
        .first_or_fail()
        .await?;

    blockchain_jobs::fail(&job_id, procurement.id, "Blockchain write failed").await?;

    app.get(format!("/blockchain-job/{job_id}/status"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("status", "failed")
        .assert_json_path("error", "Blockchain write failed");

    Ok(())
}

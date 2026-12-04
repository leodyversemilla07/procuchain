use app::jobs::publish_procurement_decision::PublishProcurementDecision;
use app::models::{Procurement, ProcurementStage, User};
use laravel::model::update;
use laravel::{http::client, queue, testing::prelude::*};
use serde_json::json;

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

async fn secretariat() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned())
    })
    .await?;
    Ok(user)
}

async fn create_procurement(
    app: &Application,
    user: &User,
    pr_number: &str,
    stage: &str,
    status: &str,
) -> laravel::Result<Procurement> {
    app.post("/bac-secretariat/initiate-procurement")
        .acting_as(user)
        .json(initiation_payload(pr_number))
        .await
        .assert_status(202);
    let mut procurement = Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first_or_fail()
        .await?;
    update!(procurement {
        current_stage: Some(stage.to_owned()),
        current_status: Some(status.to_owned()),
        blockchain_write_status: "done".to_owned(),
    })
    .await?;
    Ok(procurement)
}

#[laravel::test]
async fn bac_secretariat_can_queue_a_conference_decision(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(
        &app,
        &user,
        "PR-2026-001-0401",
        "pre_procurement_conference",
        "procurement_submitted",
    )
    .await?;

    app.post("/bac-secretariat/publish-pre-procurement-conference-decision")
        .acting_as(&user)
        .form([
            ("pr_number", "PR-2026-001-0401"),
            ("procurement_title", "Office supplies"),
            ("conference_held", "1"),
        ])
        .await
        .assert_status(202)
        .assert_json_path("held", true)
        .assert_json_path("status", "pending");

    queue.assert_pushed_where::<PublishProcurementDecision>(|job| {
        job.decision_type == "pre_procurement_conference" && job.was_held
    });

    Ok(())
}

#[laravel::test]
async fn conference_decision_requires_a_boolean_value(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(
        &app,
        &user,
        "PR-2026-001-0402",
        "pre_bid_conference",
        "bidding_documents_published",
    )
    .await?;

    app.post("/bac-secretariat/publish-pre-bid-conference-decision")
        .acting_as(&user)
        .from("/bac-secretariat/procurements-list")
        .form([
            ("pr_number", "PR-2026-001-0402"),
            ("procurement_title", "Office supplies"),
        ])
        .await
        .assert_redirect_back_with_errors(&["conference_held"]);

    queue.assert_not_pushed::<PublishProcurementDecision>();

    Ok(())
}

#[laravel::test]
async fn only_the_procurement_owner_can_publish_a_stage_decision(app: Application) -> laravel::Result<()> {
    let owner = secretariat().await?;
    let other = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(
        &app,
        &owner,
        "PR-2026-001-0405",
        "pre_procurement_conference",
        "procurement_submitted",
    )
    .await?;

    app.post("/bac-secretariat/publish-pre-procurement-conference-decision")
        .acting_as(&other)
        .form([
            ("pr_number", "PR-2026-001-0405"),
            ("procurement_title", "Office supplies"),
            ("conference_held", "1"),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn held_decision_publishes_its_status_and_event(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(
        &app,
        &user,
        "PR-2026-001-0403",
        "pre_bid_conference",
        "bidding_documents_published",
    )
    .await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": "held-status-txid", "error": null }))
            .push(json!({ "result": "held-event-txid", "error": null })),
    );

    app.job(PublishProcurementDecision {
        procurement: procurement.clone(),
        decision_type: "pre_bid_conference".to_owned(),
        was_held: true,
        user_address: "secretariat-address".to_owned(),
        user_name: user.name,
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let updated = Procurement::find_or_fail(procurement.id).await?;
    assert_eq!(updated.current_stage.as_deref(), Some("pre_bid_conference"));
    assert_eq!(updated.current_status.as_deref(), Some("pre_bid_conference_held"));
    assert_eq!(updated.status_txid.as_deref(), Some("held-status-txid"));
    assert_eq!(ProcurementStage::query().count().await?, 1);
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn skipped_bulletin_decision_publishes_transition_to_bid_opening(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(
        &app,
        &user,
        "PR-2026-001-0404",
        "supplemental_bid_bulletin",
        "pre_bid_conference_completed",
    )
    .await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": "skipped-status-txid", "error": null }))
            .push(json!({ "result": "skipped-event-txid", "error": null }))
            .push(json!({ "result": "transition-status-txid", "error": null }))
            .push(json!({ "result": "transition-event-txid", "error": null })),
    );

    app.job(PublishProcurementDecision {
        procurement: procurement.clone(),
        decision_type: "supplemental_bid_bulletin".to_owned(),
        was_held: false,
        user_address: "secretariat-address".to_owned(),
        user_name: user.name,
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let updated = Procurement::find_or_fail(procurement.id).await?;
    assert_eq!(updated.current_stage.as_deref(), Some("bid_opening"));
    assert_eq!(
        updated.current_status.as_deref(),
        Some("supplemental_bulletins_completed")
    );
    assert_eq!(updated.status_txid.as_deref(), Some("transition-status-txid"));
    assert_eq!(ProcurementStage::query().count().await?, 2);
    http.assert_sent_count(4);
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.events"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.status"
    });

    Ok(())
}

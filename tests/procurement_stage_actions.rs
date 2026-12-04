use app::jobs::transition_procurement_stage::TransitionProcurementStage;
use app::models::{Notification, Procurement, ProcurementDocument, ProcurementStage, User};
use laravel::model::{create, update};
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

async fn create_procurement(app: &Application, user: &User, pr_number: &str) -> laravel::Result<Procurement> {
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
        blockchain_write_status: "done".to_owned(),
        current_status: Some("procurement_initiated".to_owned()),
    })
    .await?;

    Ok(procurement)
}

#[laravel::test]
async fn stage_completion_requires_every_required_document_to_be_published(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0301").await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0301/procurement_initiation/complete")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0301/procurement_initiation")
        .await
        .assert_redirect_back_with_errors(&["stage"]);

    queue.assert_not_pushed::<TransitionProcurementStage>();

    Ok(())
}

#[laravel::test]
async fn only_the_procurement_owner_can_complete_a_stage(app: Application) -> laravel::Result<()> {
    let owner = secretariat().await?;
    let other = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &owner, "PR-2026-001-0306").await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0306/procurement_initiation/complete")
        .acting_as(&other)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn stage_completion_queues_transition_after_required_document_is_published(
    app: Application,
) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0302").await?;
    create!(ProcurementDocument {
        procurement_id: procurement.id,
        document_type: "procurement_initiation_document",
        stage: "procurement_initiation",
        filename: "initiation.pdf",
        file_key: "PR-2026-001-0302/initiation.pdf",
        storage_path: "documents/initiation.pdf",
        mime_type: Some("application/pdf"),
        file_size: 32,
        hash: "abc123",
        uploaded_by: &user.name,
        blockchain_write_status: "done",
        uploaded_at: laravel::now(),
        ..
    })
    .await?;

    app.post("/bac-secretariat/procurement-initiation/PR-2026-001-0302/complete")
        .acting_as(&user)
        .await
        .assert_status(202)
        .assert_json_path("status", "pending")
        .assert_json_path("next_stage", "pre_procurement_conference");

    queue.assert_pushed_where::<TransitionProcurementStage>(|job| {
        job.action == "complete"
            && job.stage == "procurement_initiation"
            && job.next_stage.as_deref() == Some("pre_procurement_conference")
            && job.next_stage_status.as_deref() == Some("procurement_submitted")
            && job.document_count == 1
    });

    Ok(())
}

#[laravel::test]
async fn only_optional_stages_can_be_skipped(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0303").await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0303/procurement_initiation/skip")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0303/procurement_initiation")
        .form([("reason", "Not needed")])
        .await
        .assert_redirect_back_with_errors(&["stage"]);

    queue.assert_not_pushed::<TransitionProcurementStage>();

    Ok(())
}

#[laravel::test]
async fn optional_stage_skip_is_queued_with_reason(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    let mut procurement = create_procurement(&app, &user, "PR-2026-001-0304").await?;
    update!(procurement {
        current_stage: Some("supplemental_bid_bulletin".to_owned())
    })
    .await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0304/supplemental_bid_bulletin/skip")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0304/supplemental_bid_bulletin")
        .form([("reason", "No bulletin was needed")])
        .await
        .assert_status(202)
        .assert_json_path("status", "pending");

    queue.assert_pushed_where::<TransitionProcurementStage>(|job| {
        job.action == "skip"
            && job.stage == "supplemental_bid_bulletin"
            && job.reason.as_deref() == Some("No bulletin was needed")
    });

    Ok(())
}

#[laravel::test]
async fn repeatable_stages_queue_a_repeat_job(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    let mut procurement = create_procurement(&app, &user, "PR-2026-001-0308").await?;
    update!(procurement {
        current_stage: Some("supplemental_bid_bulletin".to_owned())
    })
    .await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0308/supplemental_bid_bulletin/repeat")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0308/supplemental_bid_bulletin")
        .form([("reason", "A clarification is needed")])
        .await
        .assert_status(202)
        .assert_json_path("status", "pending");

    queue.assert_pushed_where::<TransitionProcurementStage>(|job| {
        job.action == "repeat"
            && job.stage == "supplemental_bid_bulletin"
            && job.reason.as_deref() == Some("A clarification is needed")
    });

    Ok(())
}

#[laravel::test]
async fn non_repeatable_stages_are_rejected(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0309").await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0309/procurement_initiation/repeat")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0309/procurement_initiation")
        .form([("reason", "Try repeating initiation")])
        .await
        .assert_redirect_back_with_errors(&["stage"]);

    queue.assert_not_pushed::<TransitionProcurementStage>();

    Ok(())
}

#[laravel::test]
async fn initiation_completion_publishes_stage_completion_and_enters_the_next_stage(
    app: Application,
) -> laravel::Result<()> {
    let user = secretariat().await?;
    let mut admin = User::factory().create().await?;
    update!(admin {
        role: Some("admin".to_owned())
    })
    .await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0305").await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": "next-status-txid", "error": null }))
            .push(json!({ "result": "completion-event-txid", "error": null })),
    );

    app.job(TransitionProcurementStage {
        procurement: procurement.clone(),
        stage: "procurement_initiation".to_owned(),
        action: "complete".to_owned(),
        reason: None,
        completion_status: Some("procurement_initiated".to_owned()),
        next_stage: Some("pre_procurement_conference".to_owned()),
        next_stage_status: Some("procurement_submitted".to_owned()),
        document_count: 1,
        user_address: "secretariat-address".to_owned(),
        user_name: user.name,
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let updated = Procurement::find_or_fail(procurement.id).await?;
    assert_eq!(updated.current_stage.as_deref(), Some("pre_procurement_conference"));
    assert_eq!(updated.current_status.as_deref(), Some("procurement_submitted"));
    assert_eq!(updated.blockchain_write_status, "done");
    let completed_stage = ProcurementStage::query()
        .filter(ProcurementStage::stage.eq("procurement_initiation"))
        .first_or_fail()
        .await?;
    assert_eq!(completed_stage.status, "procurement_initiated");
    assert!(completed_stage.completed_at.is_some());
    let next_stage = ProcurementStage::query()
        .filter(ProcurementStage::stage.eq("pre_procurement_conference"))
        .first_or_fail()
        .await?;
    assert_eq!(next_stage.status, "procurement_submitted");
    assert!(next_stage.completed_at.is_none());
    assert_eq!(ProcurementStage::query().count().await?, 2);
    let notification = Notification::query()
        .filter(Notification::user_id.eq(admin.id) & Notification::kind.eq("info"))
        .first_or_fail()
        .await?;
    assert_eq!(notification.data["pr_number"], "PR-2026-001-0305");
    assert_eq!(notification.data["current_status"], "procurement_initiated");
    assert_eq!(notification.data["next_stage"], "Pre Procurement Conference");
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.status"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.events"
    });

    Ok(())
}

#[laravel::test]
async fn stage_completion_publishes_transition_and_stores_the_next_status_txid(
    app: Application,
) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0307").await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": "completion-status-txid", "error": null }))
            .push(json!({ "result": "completion-event-txid", "error": null }))
            .push(json!({ "result": "next-status-txid", "error": null }))
            .push(json!({ "result": "transition-event-txid", "error": null })),
    );

    app.job(TransitionProcurementStage {
        procurement: procurement.clone(),
        stage: "pre_procurement_conference".to_owned(),
        action: "complete".to_owned(),
        reason: None,
        completion_status: Some("pre_procurement_conference_completed".to_owned()),
        next_stage: Some("bidding_documents".to_owned()),
        next_stage_status: Some("pre_procurement_conference_completed".to_owned()),
        document_count: 2,
        user_address: "secretariat-address".to_owned(),
        user_name: user.name,
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let updated = Procurement::find_or_fail(procurement.id).await?;
    assert_eq!(updated.current_stage.as_deref(), Some("bidding_documents"));
    assert_eq!(updated.status_txid.as_deref(), Some("next-status-txid"));
    let completed_stage = ProcurementStage::query()
        .filter(ProcurementStage::stage.eq("pre_procurement_conference"))
        .first_or_fail()
        .await?;
    assert!(completed_stage.completed_at.is_some());
    let next_stage = ProcurementStage::query()
        .filter(ProcurementStage::stage.eq("bidding_documents"))
        .first_or_fail()
        .await?;
    assert!(next_stage.completed_at.is_none());
    http.assert_sent_count(4);

    Ok(())
}

#[laravel::test]
async fn repeat_publishes_an_event_and_ongoing_status_without_leaving_the_stage(
    app: Application,
) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let mut procurement = create_procurement(&app, &user, "PR-2026-001-0310").await?;
    update!(procurement {
        current_stage: Some("supplemental_bid_bulletin".to_owned())
    })
    .await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({ "result": "repeat-event-txid", "error": null }))
            .push(json!({ "result": "repeat-status-txid", "error": null })),
    );

    app.job(TransitionProcurementStage {
        procurement: procurement.clone(),
        stage: "supplemental_bid_bulletin".to_owned(),
        action: "repeat".to_owned(),
        reason: Some("A clarification is needed".to_owned()),
        completion_status: None,
        next_stage: None,
        next_stage_status: None,
        document_count: 0,
        user_address: "secretariat-address".to_owned(),
        user_name: user.name,
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let updated = Procurement::find_or_fail(procurement.id).await?;
    assert_eq!(updated.current_stage.as_deref(), Some("supplemental_bid_bulletin"));
    assert_eq!(
        updated.current_status.as_deref(),
        Some("supplemental_bulletins_ongoing")
    );
    assert_eq!(updated.status_txid.as_deref(), Some("repeat-status-txid"));
    assert_eq!(ProcurementStage::query().count().await?, 1);
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.events"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.status"
    });

    Ok(())
}

use app::jobs::publish_procurement::PublishProcurement;
use app::models::{Procurement, ProcurementDocument, ProcurementEvent, ProcurementStage, User};
use laravel::model::{create, update};
use laravel::time::Timestamp;
use laravel::{queue, testing::prelude::*};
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

#[laravel::test]
async fn secretariat_can_open_the_php_procurement_initiation_page(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;

    app.get("/bac-secretariat/procurement-initiation")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("bac-secretariat/procurement-initiation")
        .has("categories.0.value")
        .has("procurementModes.0.value")
        .has("negotiatedProcurementTypes.0.value");

    Ok(())
}

#[laravel::test]
async fn initiation_persists_the_request_queues_blockchain_publication_and_exposes_status(
    app: Application,
) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();

    let response = app
        .post("/bac-secretariat/initiate-procurement")
        .acting_as(&user)
        .json(initiation_payload("PR-2026-001-0001"))
        .await;
    response.assert_status(202);

    let procurement = Procurement::query()
        .filter(Procurement::pr_number.eq("PR-2026-001-0001"))
        .first_or_fail()
        .await?;
    assert_eq!(procurement.blockchain_write_status, "pending");
    let user_id = user.id.to_string();
    assert_eq!(procurement.user_id.as_deref(), Some(user_id.as_str()));

    queue.assert_pushed_where::<PublishProcurement>(|job| {
        job.procurement.pr_number == "PR-2026-001-0001" && job.user_name == user.name
    });

    app.get("/bac-secretariat/procurements-list")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("procurements/procurements-list")
        .equals("procurements.0.pr_number", "PR-2026-001-0001")
        .equals("procurements.0.blockchain_write_status", "pending");

    app.get("/bac-secretariat/procurements-list/PR-2026-001-0001")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("procurements/show-procurement")
        .equals("procurement.details.pr_number", "PR-2026-001-0001")
        .equals("procurement.details.title", "Office supplies");

    let job_id = response.json()["job_id"].as_str().unwrap().to_owned();
    app.get(format!("/blockchain-job/{job_id}/status"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({ "status": "pending" }));

    Ok(())
}

#[laravel::test]
async fn procurement_details_expose_the_tab_payload(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = secretariat().await?;
    create_listed_procurement(&app, &user, "PR-2026-001-0005").await?;

    app.get("/bac-secretariat/procurements-list/PR-2026-001-0005")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("procurements/show-procurement")
        .equals("canCorrectProcurement", true)
        .equals("procurement.status.stage", "procurement_initiation")
        .equals("procurement.status.stage_formatted", "Procurement Initiation")
        .equals("procurement.status.status_formatted", "Pending")
        .equals("procurement.status.phase", "pre_procurement")
        .equals("procurement.details.abc_amount_formatted", "₱ 100,000.00")
        .equals("procurement.details.category_label", "Goods")
        .equals("procurement.details.procurement_mode_label", "Competitive Bidding")
        .equals("procurement.has_corrections", false)
        .equals("procurement.documents.count", 0)
        .has_count("procurement.documents.groups", 0)
        .has("procurement.timeline")
        .has("procurement.corrections")
        .has("workflow.stages.0.display_name");

    Ok(())
}

#[laravel::test]
async fn procurement_details_group_distinct_documents_by_workflow_stage(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = secretariat().await?;
    let procurement = create_listed_procurement(&app, &user, "PR-2026-001-0007").await?;
    let old: Timestamp = "2026-12-05T10:00:00Z".parse().unwrap();
    let new: Timestamp = "2026-12-08T10:00:00Z".parse().unwrap();

    for (stage, file_key, uploaded_at, hash) in [
        ("procurement_initiation", "documents/plan #1.pdf", old, "older-hash"),
        ("procurement_initiation", "documents/plan #1.pdf", new, "newest-hash"),
        ("procurement_initiation", "documents/plan 2.pdf", old, "second-hash"),
        (
            "pre_procurement_conference",
            "documents/minutes.pdf",
            new,
            "minutes-hash",
        ),
        ("bidding_documents", "documents/bid.pdf", old, "bid-hash"),
    ] {
        create!(ProcurementDocument {
            procurement_id: procurement.id,
            document_type: "procurement_plan",
            stage,
            filename: "plan.pdf",
            file_key,
            storage_path: file_key,
            file_size: 128,
            hash,
            uploaded_by: "BAC Secretariat",
            uploaded_at,
            ..
        })
        .await?;
    }

    app.get(format!("/bac-secretariat/procurements-list/{}", procurement.pr_number))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("procurement.documents.count", 4)
        .equals("procurement.documents.has_current_stage_documents", true)
        .has_count("procurement.documents.groups", 3)
        .equals("procurement.documents.groups.0.stage_id", "procurement_initiation")
        .equals("procurement.documents.groups.0.is_current", true)
        .has_count("procurement.documents.groups.0.documents", 2)
        .equals("procurement.documents.groups.0.documents.0.hash", "newest-hash")
        .satisfies(
            "procurement.documents.groups.0.documents.0.viewer_url",
            |url: String| url.ends_with("/pdf-viewer/documents/plan%20%231.pdf"),
        )
        .satisfies(
            "procurement.documents.groups.0.documents.0.download_url",
            |url: String| url.ends_with("/files/documents/plan%20%231.pdf"),
        )
        .equals("procurement.documents.groups.1.stage_id", "bidding_documents")
        .equals("procurement.documents.groups.2.stage_id", "pre_procurement_conference")
        .equals("procurement.documents.groups.2.is_current", false);

    Ok(())
}

#[laravel::test]
async fn procurement_details_merge_timeline_entries_by_local_day(app: Application) -> laravel::Result<()> {
    let now: Timestamp = "2026-12-08T12:03:00Z".parse().unwrap();
    app.travel_to(now);
    let _queue = queue::fake();
    let user = secretariat().await?;
    let procurement = create_listed_procurement(&app, &user, "PR-2026-001-0008").await?;
    let previous_day: Timestamp = "2026-12-05T12:00:00Z".parse().unwrap();
    let earlier_today: Timestamp = "2026-12-08T12:02:00Z".parse().unwrap();

    for (stage, status, entered_at) in [
        (
            "pre_procurement_conference",
            "pre_procurement_conference_held",
            previous_day,
        ),
        ("bidding_documents", "bidding_documents_published", earlier_today),
    ] {
        create!(ProcurementStage {
            procurement_id: procurement.id,
            stage,
            status,
            entered_at,
            is_blockchain_verified: false,
            has_breach: false,
            ..
        })
        .await?;
    }
    create!(ProcurementEvent {
        procurement_id: procurement.id,
        event_type: "document_uploaded",
        category: "document_management",
        severity: "info",
        details: "A file was uploaded.",
        stage: "pre_procurement_conference",
        document_count: 1,
        occurred_at: now,
        ..
    })
    .await?;

    app.get(format!("/bac-secretariat/procurements-list/{}", procurement.pr_number))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("procurement.timeline", 2)
        .equals("procurement.timeline.0.is_today", true)
        .has_count("procurement.timeline.0.entries", 2)
        .equals("procurement.timeline.0.entries.0.kind", "document_event")
        .equals("procurement.timeline.0.entries.0.title", "Document Uploaded")
        .equals("procurement.timeline.0.entries.0.document_count", 1)
        .equals("procurement.timeline.0.entries.1.kind", "stage_change")
        .equals("procurement.timeline.1.is_today", false)
        .equals("procurement.timeline.1.entries.0.kind", "stage_change");

    Ok(())
}

#[laravel::test]
async fn hope_can_view_procurement_details_but_cannot_submit_corrections(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let owner = secretariat().await?;
    let procurement = create_listed_procurement(&app, &owner, "PR-2026-001-0006").await?;
    let mut viewer = User::factory().create().await?;
    update!(viewer {
        role: Some("hope".to_owned())
    })
    .await?;

    app.get(format!("/hope/procurements-list/{}", procurement.pr_number))
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("procurements/show-procurement")
        .equals("canCorrectProcurement", false)
        .has("procurement.corrections");

    Ok(())
}

#[laravel::test]
async fn procurement_details_are_scoped_to_the_secretariat_owner(app: Application) -> laravel::Result<()> {
    let owner = secretariat().await?;
    let other_user = secretariat().await?;
    let queue = queue::fake();
    let response = app
        .post("/bac-secretariat/initiate-procurement")
        .acting_as(&owner)
        .json(initiation_payload("PR-2026-001-0004"))
        .await;
    response.assert_status(202);
    queue.assert_pushed::<PublishProcurement>();

    app.get("/bac-secretariat/procurements-list/PR-2026-001-0004")
        .acting_as(&other_user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn only_bac_secretariat_can_initiate_procurements(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/bac-secretariat/initiate-procurement")
        .acting_as(&user)
        .json(initiation_payload("PR-2026-001-0002"))
        .await
        .assert_forbidden();

    Ok(())
}

async fn create_listed_procurement(app: &Application, user: &User, pr_number: &str) -> laravel::Result<Procurement> {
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
async fn procurement_list_filters_by_search_stage_and_status(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = secretariat().await?;
    create_listed_procurement(&app, &user, "PR-2026-001-0101").await?;
    let mut bidding = create_listed_procurement(&app, &user, "PR-2026-001-0102").await?;
    update!(bidding {
        current_stage: Some("bidding_documents".to_owned()),
        current_status: Some("bidding_documents_published".to_owned()),
        procurement_mode: "small_value_procurement".to_owned(),
    })
    .await?;

    app.get("/bac-secretariat/procurements-list?search=pr-2026-001-0102")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("pagination.total", 1)
        .equals("procurements.0.pr_number", "PR-2026-001-0102");

    app.get("/bac-secretariat/procurements-list?stage=bidding_documents")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("pagination.total", 1)
        .equals("procurements.0.pr_number", "PR-2026-001-0102")
        .equals("procurements.0.procurement_mode_label", "Small Value Procurement");

    app.get("/bac-secretariat/procurements-list?status=bidding_documents_published")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("pagination.total", 1)
        .equals("procurements.0.pr_number", "PR-2026-001-0102");

    Ok(())
}

#[laravel::test]
async fn procurement_list_paginates_and_exposes_row_metadata(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = secretariat().await?;
    create_listed_procurement(&app, &user, "PR-2026-001-0201").await?;
    create_listed_procurement(&app, &user, "PR-2026-001-0202").await?;
    create_listed_procurement(&app, &user, "PR-2026-001-0203").await?;

    app.get("/bac-secretariat/procurements-list?page=1&per_page=2")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("pagination.total", 3)
        .equals("pagination.page", 1)
        .equals("pagination.per_page", 2)
        .has_count("procurements", 2)
        .first("procurements", |procurement| {
            procurement
                .equals("pr_number", "PR-2026-001-0203")
                .equals("stage", "procurement_initiation")
                .equals("document_count", 0)
                .has("last_updated")
                .etc()
        })
        .has("stageOptions.procurement_initiation");

    app.get("/bac-secretariat/procurements-list?page=2&per_page=2")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("pagination.total", 3)
        .equals("pagination.page", 2)
        .has_count("procurements", 1)
        .equals("procurements.0.pr_number", "PR-2026-001-0201");

    Ok(())
}

#[laravel::test]
async fn procurement_list_sorts_before_paginating_and_summarizes_all_matches(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = secretariat().await?;
    let mut completed = create_listed_procurement(&app, &user, "PR-2026-001-0251").await?;
    update!(completed {
        current_status: Some("completed".to_owned()),
        documents_count: 7,
    })
    .await?;
    let mut active = create_listed_procurement(&app, &user, "PR-2026-001-0252").await?;
    update!(active { documents_count: 2 }).await?;
    let mut outside_filter = create_listed_procurement(&app, &user, "PR-2026-001-0253").await?;
    update!(outside_filter {
        current_stage: Some("bidding_documents".to_owned()),
        documents_count: 50,
    })
    .await?;

    let url = "/bac-secretariat/procurements-list?stage=procurement_initiation&sort=document_count&per_page=1";
    app.get(url)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("procurements", 1)
        .equals("procurements.0.pr_number", completed.pr_number)
        .equals("filters.sort", "document_count")
        .equals("filters.direction", "desc")
        .equals("pagination.total", 2)
        .equals("summary.completed", 1)
        .equals("summary.in_progress", 1)
        .equals("summary.documents", 9);

    app.get(format!("{url}&page=2"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("procurements.0.pr_number", &active.pr_number)
        .equals("summary.documents", 9);

    app.get(format!("{url}&direction=asc"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.direction", "asc")
        .equals("procurements.0.pr_number", active.pr_number);

    Ok(())
}

#[laravel::test]
async fn procurement_list_exposes_the_current_stage_action(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = secretariat().await?;
    let mut procurement = create_listed_procurement(&app, &user, "PR-2026-001-0301").await?;
    update!(procurement {
        current_stage: Some("bidding_documents".to_owned()),
        current_status: Some("pre_procurement_conference_completed".to_owned()),
        blockchain_write_status: "done".to_owned(),
    })
    .await?;

    app.get("/bac-secretariat/procurements-list")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("procurements.0.workflow_actions.0.type", "upload")
        .equals("procurements.0.workflow_actions.0.label", "Upload Bidding Documents")
        .equals(
            "procurements.0.workflow_actions.0.href",
            "/bac-secretariat/pre-procurement/PR-2026-001-0301/bidding_documents",
        );

    Ok(())
}

#[laravel::test]
async fn publishing_a_procurement_writes_metadata_and_status_to_multichain(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let http = laravel::http::client::fake().with(
        "127.0.0.1:4786/",
        laravel::http::client::sequence()
            .push(json!({ "result": "metadata-txid", "error": null }))
            .push(json!({ "result": "status-txid", "error": null })),
    );
    let user = secretariat().await?;
    let response = app
        .post("/bac-secretariat/initiate-procurement")
        .acting_as(&user)
        .json(initiation_payload("PR-2026-001-0003"))
        .await;
    response.assert_status(202);
    queue.assert_pushed::<PublishProcurement>();
    let job_id = response.json()["job_id"].as_str().unwrap().to_owned();
    let procurement = Procurement::query()
        .filter(Procurement::job_id.eq(&job_id))
        .first_or_fail()
        .await?;

    app.job(PublishProcurement {
        procurement,
        user_name: user.name.clone(),
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let published = Procurement::query()
        .filter(Procurement::job_id.eq(job_id))
        .first_or_fail()
        .await?;
    assert_eq!(published.blockchain_write_status, "done");
    assert_eq!(published.metadata_txid.as_deref(), Some("metadata-txid"));
    assert_eq!(published.status_txid.as_deref(), Some("status-txid"));
    assert_eq!(published.current_status.as_deref(), Some("procurement_initiated"));
    assert_eq!(
        ProcurementStage::query()
            .filter(ProcurementStage::procurement_id.eq(published.id))
            .count()
            .await?,
        1
    );
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.metadata"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "publish" && request.data()["params"][0] == "procurement.status"
    });

    Ok(())
}

use app::jobs::publish_procurement_correction::{CorrectedProcurementFields, PublishProcurementCorrection};
use app::models::{Procurement, ProcurementMetadataCorrection, User};
use laravel::model::update;
use laravel::{http::client, queue, testing::prelude::*};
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

#[laravel::test]
async fn secretariat_can_open_the_procurement_corrections_page(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0701").await?;

    app.get("/procurements/PR-2026-001-0701/corrections")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("procurements/procurement-corrections")
        .equals("procurement.title", "Office supplies")
        .equals("procurement.has_corrections", false);

    Ok(())
}

#[laravel::test]
async fn corrections_require_a_real_field_change(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0702").await?;

    app.post("/procurements/PR-2026-001-0702/corrections")
        .acting_as(&user)
        .from("/procurements/PR-2026-001-0702/corrections")
        .form([
            ("correction_reason", "Correcting a metadata error"),
            ("title", "Office supplies"),
            ("abc_amount", "100000.00"),
        ])
        .await
        .assert_redirect_back_with_errors(&["correction"]);

    queue.assert_not_pushed::<PublishProcurementCorrection>();

    Ok(())
}

#[laravel::test]
async fn secretariat_can_queue_a_procurement_correction(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0703").await?;

    app.post("/procurements/PR-2026-001-0703/corrections")
        .acting_as(&user)
        .form([
            ("correction_reason", "Correcting a metadata error"),
            ("title", "Office and school supplies"),
            ("abc_amount", "100000"),
        ])
        .await
        .assert_redirect();

    queue.assert_pushed_where::<PublishProcurementCorrection>(|job| {
        job.procurement.pr_number == "PR-2026-001-0703"
            && job.corrected_fields.title.as_deref() == Some("Office and school supplies")
    });

    Ok(())
}

#[laravel::test]
async fn paired_correction_fields_and_past_dates_are_required(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0705").await?;

    app.post("/procurements/PR-2026-001-0705/corrections")
        .acting_as(&user)
        .from("/procurements/PR-2026-001-0705/corrections")
        .form([
            ("correction_reason", "Correcting a metadata error"),
            ("bac_resolution_number", "BAC-2026-01"),
            ("bac_resolution_date", "2099-06-15"),
        ])
        .await
        .assert_redirect_back_with_errors(&["bac_resolution_date"]);

    queue.assert_not_pushed::<PublishProcurementCorrection>();

    Ok(())
}

#[laravel::test]
async fn only_the_procurement_owner_can_correct_metadata(app: Application) -> laravel::Result<()> {
    let owner = secretariat().await?;
    let other = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &owner, "PR-2026-001-0706").await?;

    app.post("/procurements/PR-2026-001-0706/corrections")
        .acting_as(&other)
        .form([
            ("correction_reason", "Correcting a metadata error"),
            ("title", "Office and school supplies"),
        ])
        .await
        .assert_forbidden();

    queue.assert_not_pushed::<PublishProcurementCorrection>();

    Ok(())
}

#[laravel::test]
async fn correction_job_publishes_history_and_updates_procurement(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0704").await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence().push(json!({ "result": "correction-txid", "error": null })),
    );

    app.job(PublishProcurementCorrection {
        procurement: procurement.clone(),
        corrected_fields: CorrectedProcurementFields {
            title: Some("Office and school supplies".to_owned()),
            ..Default::default()
        },
        correction_type: "metadata".to_owned(),
        reason: "Correcting a metadata error".to_owned(),
        corrected_by: user.name,
        user_address: "secretariat-address".to_owned(),
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let updated = Procurement::find_or_fail(procurement.id).await?;
    assert_eq!(updated.title, "Office and school supplies");
    assert_eq!(updated.blockchain_write_status, "done");
    let correction = ProcurementMetadataCorrection::query().first_or_fail().await?;
    assert_eq!(correction.txid.as_deref(), Some("correction-txid"));
    assert_eq!(
        correction.changed_fields["title"]["corrected"],
        "Office and school supplies"
    );
    http.assert_sent_count(1);

    Ok(())
}

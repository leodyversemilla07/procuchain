use app::jobs::publish_delivery_details::PublishDeliveryDetails;
use app::models::{Procurement, ProcurementStage, User};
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
        current_stage: Some("notice_to_proceed".to_owned()),
        current_status: Some("performance_bond_contract_and_po_recorded".to_owned()),
        blockchain_write_status: "done".to_owned(),
    })
    .await?;
    Ok(procurement)
}

#[laravel::test]
async fn bac_secretariat_can_queue_delivery_details(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0501").await?;

    app.post("/bac-secretariat/post-procurement/PR-2026-001-0501/delivery-details")
        .acting_as(&user)
        .form([
            ("delivery_location", "Municipal Warehouse"),
            ("delivery_date", "2099-06-15"),
            ("delivery_term_days", "30"),
        ])
        .await
        .assert_status(202)
        .assert_json_path("status", "pending");

    queue.assert_pushed_where::<PublishDeliveryDetails>(|job| {
        job.delivery_location == "Municipal Warehouse" && job.delivery_term_days == 30
    });

    Ok(())
}

#[laravel::test]
async fn delivery_date_must_be_in_the_future(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    create_procurement(&app, &user, "PR-2026-001-0502").await?;

    app.post("/bac-secretariat/post-procurement/PR-2026-001-0502/delivery-details")
        .acting_as(&user)
        .from("/bac-secretariat/procurement/PR-2026-001-0502/notice_to_proceed")
        .form([
            ("delivery_location", "Municipal Warehouse"),
            ("delivery_date", "2020-01-01"),
            ("delivery_term_days", "30"),
        ])
        .await
        .assert_redirect_back_with_errors(&["delivery_date"]);

    queue.assert_not_pushed::<PublishDeliveryDetails>();

    Ok(())
}

#[laravel::test]
async fn only_the_procurement_owner_can_update_delivery_details(app: Application) -> laravel::Result<()> {
    let owner = secretariat().await?;
    let other = secretariat().await?;
    let _queue = queue::fake();
    create_procurement(&app, &owner, "PR-2026-001-0503").await?;

    app.post("/bac-secretariat/post-procurement/PR-2026-001-0503/delivery-details")
        .acting_as(&other)
        .form([
            ("delivery_location", "Municipal Warehouse"),
            ("delivery_date", "2099-06-15"),
            ("delivery_term_days", "30"),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn publishing_delivery_details_updates_procurement_and_multichain(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0504").await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence().push(json!({ "result": "delivery-event-txid", "error": null })),
    );
    let delivery_date = "2099-06-15".parse()?;

    app.job(PublishDeliveryDetails {
        procurement: procurement.clone(),
        delivery_location: "Municipal Warehouse".to_owned(),
        delivery_date,
        delivery_term_days: 30,
        user_address: "secretariat-address".to_owned(),
        user_id: Some(user.id),
    })
    .await
    .assert_succeeded();

    let updated = Procurement::find_or_fail(procurement.id).await?;
    assert_eq!(updated.delivery_location.as_deref(), Some("Municipal Warehouse"));
    assert_eq!(
        updated.delivery_date.map(|date| date.to_string()).as_deref(),
        Some("2099-06-15")
    );
    assert_eq!(updated.delivery_term_days, Some(30));
    assert_eq!(updated.blockchain_write_status, "done");
    assert_eq!(ProcurementStage::query().count().await?, 0);
    http.assert_sent_count(1);

    Ok(())
}

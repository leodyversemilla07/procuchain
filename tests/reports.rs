use app::models::{Procurement, User};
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
        current_status: Some("active".to_owned()),
        current_stage: Some("bidding".to_owned()),
    })
    .await?;

    Ok(procurement)
}

#[laravel::test]
async fn report_pages_are_available_to_procurement_roles(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;

    app.get("/bac-secretariat/reports")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("reports/index")
        .has("now");

    Ok(())
}

#[laravel::test]
async fn report_generation_applies_search_and_status_filters(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();
    let procurement = create_procurement(&app, &user, "PR-2026-001-0901").await?;

    app.post("/bac-secretariat/reports/generate")
        .acting_as(&user)
        .json(json!({
            "filter_type": "date_range",
            "query": "supplise",
            "status": "active",
        }))
        .await
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("summary.total_count", 1)
        .assert_json_path("data.0.id", procurement.pr_number);

    Ok(())
}

#[laravel::test]
async fn report_generation_rejects_users_without_report_access(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/reports/generate")
        .acting_as(&user)
        .json(json!({ "filter_type": "year", "year": 2026 }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn report_search_requires_a_query(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;

    app.post("/bac-secretariat/reports/search")
        .acting_as(&user)
        .json(json!({ "filter_type": "date_range" }))
        .await
        .assert_status(422)
        .assert_json_path("errors.query.0", "Enter a search query.");

    Ok(())
}

#[laravel::test]
async fn report_exports_include_csv_and_pdf_downloads(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;

    app.post("/bac-secretariat/reports/export")
        .acting_as(&user)
        .json(json!({ "filter_type": "year", "year": 2026, "format": "csv" }))
        .await
        .assert_ok()
        .assert_header("content-type", "text/csv");

    app.post("/bac-secretariat/reports/export")
        .acting_as(&user)
        .json(json!({ "filter_type": "year", "year": 2026, "format": "pdf" }))
        .await
        .assert_ok()
        .assert_header("content-type", "application/pdf");

    Ok(())
}

#[test]
fn generated_report_pdf_has_a_valid_header_and_trailer() {
    let pdf = app::services::reports::pdf(&json!({
        "report_generated_at": "2026-12-03T12:00:00Z",
        "summary": {
            "total_count": 1,
            "total_abc_amount": "100000.00",
            "by_status": { "active": 1 },
            "by_stage": { "bidding": 1 },
            "by_mode": { "competitive_bidding": 1 },
        },
        "data": [{
            "id": "PR-2026-001-0901",
            "title": "Office supplies",
            "current_status": "active",
            "stage": "bidding",
            "mode": "competitive_bidding",
            "abc_amount": "100000.00",
        }],
    }));

    assert!(pdf.starts_with(b"%PDF-1.4"));
    assert!(pdf.ends_with(b"%%EOF"));
}

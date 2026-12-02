use app::models::{Procurement, ProcurementArchive, User};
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
    Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first_or_fail()
        .await
}

async fn complete_procurement(procurement: &mut Procurement) -> laravel::Result<()> {
    update!(procurement {
        current_stage: Some("completed".to_owned()),
        current_status: Some("completed".to_owned()),
        blockchain_write_status: "done".to_owned(),
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn only_completed_procurements_can_be_archived(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let procurement = create_procurement(&app, &user, "PR-2026-001-0601").await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0601/archive")
        .acting_as(&user)
        .form([("reason", "Completed procurement")])
        .await
        .assert_status(409);

    assert_eq!(ProcurementArchive::query().count().await?, 0);
    assert_eq!(procurement.current_stage.as_deref(), Some("procurement_initiation"));

    Ok(())
}

#[laravel::test]
async fn completed_procurements_can_be_archived_and_listed(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let mut procurement = create_procurement(&app, &user, "PR-2026-001-0602").await?;
    complete_procurement(&mut procurement).await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0602/archive")
        .acting_as(&user)
        .form([("reason", "Completed procurement")])
        .await
        .assert_redirect();

    let archive = ProcurementArchive::query().first_or_fail().await?;
    assert_eq!(archive.procurement_id, procurement.id);
    assert_eq!(archive.action, "archive");
    assert_eq!(archive.reason.as_deref(), Some("Completed procurement"));

    app.get("/bac-secretariat/procurements-list?archived=1")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("isArchived", true)
        .equals("procurements.0.is_archived", true);

    Ok(())
}

#[laravel::test]
async fn archived_procurements_can_be_restored(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let mut procurement = create_procurement(&app, &user, "PR-2026-001-0603").await?;
    complete_procurement(&mut procurement).await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0603/archive")
        .acting_as(&user)
        .form([("reason", "Completed procurement")])
        .await
        .assert_redirect();
    app.delete("/bac-secretariat/procurement/PR-2026-001-0603/archive")
        .acting_as(&user)
        .await
        .assert_redirect();

    assert_eq!(ProcurementArchive::query().count().await?, 0);
    app.get("/bac-secretariat/procurements-list")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("isArchived", false)
        .equals("procurements.0.is_archived", false);

    Ok(())
}

#[laravel::test]
async fn another_secretariat_cannot_archive_a_procurement(app: Application) -> laravel::Result<()> {
    let owner = secretariat().await?;
    let other = secretariat().await?;
    let mut procurement = create_procurement(&app, &owner, "PR-2026-001-0604").await?;
    complete_procurement(&mut procurement).await?;

    app.post("/bac-secretariat/procurement/PR-2026-001-0604/archive")
        .acting_as(&other)
        .form([("reason", "Completed procurement")])
        .await
        .assert_forbidden();

    Ok(())
}

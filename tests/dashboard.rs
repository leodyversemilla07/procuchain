use app::models::{Procurement, ProcurementStage, User};
use laravel::model::{create, update};
use laravel::{queue, testing::prelude::*};
use serde_json::json;

async fn secretariat() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned()),
    })
    .await?;
    Ok(user)
}

#[laravel::test]
async fn guests_are_redirected_to_login_from_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn authenticated_users_can_view_their_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("dashboard")
        .equals("auth.user.email", &user.email);

    Ok(())
}

#[laravel::test]
async fn each_role_can_open_its_php_dashboard_route(app: Application) -> laravel::Result<()> {
    for (role, path) in [
        ("admin", "/admin/dashboard"),
        ("bac_secretariat", "/bac-secretariat/dashboard"),
        ("bac_chairman", "/bac-chairman/dashboard"),
        ("hope", "/hope/dashboard"),
    ] {
        let mut user = User::factory().create().await?;
        update!(user {
            role: Some(role.to_owned()),
        })
        .await?;

        app.get(path)
            .acting_as(&user)
            .await
            .assert_inertia()
            .component("dashboard")
            .equals("auth.user.role", role);
    }

    Ok(())
}

#[laravel::test]
async fn secretariat_dashboard_shows_owned_procurement_stats_and_recent_activity(
    app: Application,
) -> laravel::Result<()> {
    let user = secretariat().await?;
    let queue = queue::fake();
    app.post("/bac-secretariat/initiate-procurement")
        .acting_as(&user)
        .json(json!({
            "pr_number": "PR-2026-001-0910",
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
        .filter(Procurement::pr_number.eq("PR-2026-001-0910"))
        .first_or_fail()
        .await?;
    update!(procurement {
        current_stage: Some("pre_procurement_conference".to_owned()),
        current_status: Some("pre_procurement_conference_held".to_owned()),
    })
    .await?;
    create!(ProcurementStage {
        procurement_id: procurement.id,
        stage: "pre_procurement_conference",
        status: "pre_procurement_conference_held",
        previous_status: None::<String>,
        entered_at: laravel::now().timestamp(),
        completed_at: None::<laravel::time::Timestamp>,
        user_address: user.blockchain_address.as_deref(),
        user_name: Some(&user.name),
        metadata: None,
        txid: Some("dashboard-stage-txid"),
        is_blockchain_verified: false,
        has_breach: false,
        ..
    })
    .await?;

    app.get("/bac-secretariat/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("dashboard")
        .equals("stats.ongoingProjects", 1)
        .equals("stats.completedBiddings", 0)
        .equals("procurementDistribution.0.title", "Office supplies")
        .equals("procurementDistribution.0.stage", "Pre-Procurement Conference")
        .equals("modeStatistics.type_breakdown.competitive.count", 1)
        .equals("recentActivities.0.user", &user.name)
        .equals("priorityActions.0.id", "PR-2026-001-0910");

    queue.assert_pushed::<app::jobs::publish_procurement::PublishProcurement>();
    Ok(())
}

#[laravel::test]
async fn users_cannot_open_another_roles_dashboard(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned()),
    })
    .await?;

    app.get("/admin/dashboard").acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn role_prefixes_redirect_to_their_dashboards(app: Application) {
    app.get("/admin")
        .await
        .assert_status(301)
        .assert_header("location", "/admin/dashboard");
    app.get("/bac-secretariat")
        .await
        .assert_status(301)
        .assert_header("location", "/bac-secretariat/dashboard");
    app.get("/bac-chairman")
        .await
        .assert_status(301)
        .assert_header("location", "/bac-chairman/dashboard");
    app.get("/hope")
        .await
        .assert_status(301)
        .assert_header("location", "/hope/dashboard");
}

#[laravel::test]
async fn successful_login_redirects_to_the_users_role_dashboard(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned()),
    })
    .await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/admin/dashboard");

    Ok(())
}

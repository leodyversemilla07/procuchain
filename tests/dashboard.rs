use app::models::{Procurement, ProcurementStage, User, UserLoginLog};
use laravel::auth::TwoFactorCredentials;
use laravel::model::{create, update};
use laravel::time::Timestamp;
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
async fn secretariat_pending_actions_count_all_matching_procurements(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    let _queue = queue::fake();

    for number in 1..=4 {
        let pr_number = format!("PR-2026-001-{number:04}");
        app.post("/bac-secretariat/initiate-procurement")
            .acting_as(&user)
            .json(json!({
                "pr_number": pr_number.clone(),
                "app_reference": format!("AIP-2026-{number:03}"),
                "title": format!("Office supplies {number}"),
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
            .filter(Procurement::pr_number.eq(&pr_number))
            .first_or_fail()
            .await?;
        update!(procurement {
            current_stage: Some("procurement_initiation".to_owned()),
            current_status: Some("procurement_submitted".to_owned()),
        })
        .await?;
    }

    app.get("/bac-secretariat/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("dashboard")
        .equals("stats.pendingActions", 4)
        .has_count("priorityActions", 3);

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
async fn admin_dashboard_defers_user_activity_analytics(app: Application) -> laravel::Result<()> {
    let credentials = TwoFactorCredentials::generate()?;
    let admin = create!(User::factory() {
        role: Some("admin".to_owned()),
        two_factor: &credentials,
    })
    .await?;
    let mut hope = User::factory().create().await?;
    update!(hope {
        role: Some("hope".to_owned()),
    })
    .await?;

    let now = laravel::now();
    for (user_id, successful, ip_address) in [
        (admin.id, true, "192.0.2.10"),
        (hope.id, true, "192.0.2.20"),
        (admin.id, false, "203.0.113.5"),
        (admin.id, false, "203.0.113.5"),
        (admin.id, false, "203.0.113.5"),
        (admin.id, false, "203.0.113.5"),
        (admin.id, false, "203.0.113.5"),
    ] {
        let login_at = now.minus(10.minutes());
        let logout_at: Option<Timestamp> = successful.then(|| login_at.plus(5.minutes())).map(Into::into);
        let login_at: Timestamp = login_at.into();
        create!(UserLoginLog {
            user_id: Some(user_id),
            ip_address,
            user_agent: None::<String>,
            device_type: None::<String>,
            browser: None::<String>,
            platform: None::<String>,
            location: None::<String>,
            successful,
            login_at,
            logout_at,
            ..
        })
        .await?;
    }

    let response = app.get("/admin/dashboard").acting_as(&admin).await;
    let page = response.assert_inertia();
    page.component("dashboard");
    page.missing("analytics").deferred("default", &["analytics"]);

    page.load_deferred_props()
        .await
        .equals("analytics.user_activity.overview.total_active_users", 2)
        .equals("analytics.user_activity.login_patterns.total_logins", 7)
        .equals("analytics.user_activity.login_patterns.successful_logins", 2)
        .equals("analytics.user_activity.login_patterns.failed_logins", 5)
        .equals("analytics.user_activity.security_metrics.suspicious_ip_count", 1)
        .equals(
            "analytics.user_activity.security_metrics.two_factor_adoption_rate",
            50.0,
        )
        .equals("analytics.user_activity.role_activity.admin", 6)
        .equals("analytics.user_activity.role_activity.hope", 1);

    Ok(())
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

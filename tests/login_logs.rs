use app::models::{User, UserLoginLog};
use laravel::{model::update, testing::prelude::*};

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned())
    })
    .await?;
    Ok(user)
}

async fn login_logs() -> laravel::Result<Vec<UserLoginLog>> {
    UserLoginLog::query().order_by(UserLoginLog::id.asc()).get().await
}

#[laravel::test]
async fn successful_logins_are_recorded(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    let logs = login_logs().await?;
    assert_eq!(logs.len(), 1);
    assert!(logs[0].successful);
    assert_eq!(logs[0].user_id, Some(user.id));
    assert!(!logs[0].ip_address.is_empty());

    Ok(())
}

#[laravel::test]
async fn failed_logins_are_recorded(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"]);

    let logs = login_logs().await?;
    assert_eq!(logs.len(), 1);
    assert!(!logs[0].successful);
    assert_eq!(logs[0].user_id, Some(user.id));

    Ok(())
}

#[laravel::test]
async fn throttled_logins_do_not_record_another_password_failure(app: Application) -> laravel::Result<()> {
    let credentials = serde_json::json!({"email": "unknown@example.com", "password": "wrong-password"});

    for _ in 0..5 {
        app.post("/login").json(&credentials).await.assert_status(422);
    }

    app.post("/login").json(&credentials).await.assert_status(429);
    assert_eq!(login_logs().await?.len(), 5);

    Ok(())
}

#[laravel::test]
async fn logging_out_closes_the_open_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    let logs = login_logs().await?;
    assert!(logs[0].logout_at.is_none());

    app.post("/logout").acting_as(&user).await.assert_redirect();

    let logs = login_logs().await?;
    assert!(logs[0].logout_at.is_some());

    Ok(())
}

#[laravel::test]
async fn admins_can_review_login_logs(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    app.get("/admin/login-logs")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/login-logs")
        .equals("recentLogins.0.successful", true)
        .equals("recentLogins.0.user_id", user.id)
        .equals("statistics.total_logins", 1)
        .equals("statistics.successful_logins", 1)
        .equals("statistics.failed_logins", 0);

    Ok(())
}

#[laravel::test]
async fn login_log_endpoints_return_json(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"]);

    app.get("/admin/login-logs/recent")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.0.successful", false)
        .assert_json_path("data.0.user_id", user.id);

    app.get("/admin/login-logs/statistics")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.total_logins", 1)
        .assert_json_path("data.failed_logins", 1);

    app.get("/admin/login-logs/suspicious")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.0.successful", false);

    Ok(())
}

#[laravel::test]
async fn repeated_failures_are_flagged_as_suspicious(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let user = User::factory().create().await?;

    for _ in 0..3 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_invalid(&["email"]);
    }

    app.get("/admin/login-logs/suspicious")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_count_at("data", 3);

    Ok(())
}

#[laravel::test]
async fn admins_can_block_and_unblock_ip_addresses(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"]);

    let ip_address = login_logs().await?[0].ip_address.clone();

    app.post("/admin/login-logs/block-ip")
        .acting_as(&admin)
        .json(serde_json::json!({
            "ip_address": ip_address,
            "reason": "Suspicious activity",
            "duration": "permanent",
        }))
        .await
        .assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_forbidden();

    app.get("/admin/login-logs/blocked-ips")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("data.0.ip_address", &ip_address)
        .assert_json_path("data.0.is_active", true);

    app.post("/admin/login-logs/unblock-ip")
        .acting_as(&admin)
        .json(serde_json::json!({ "ip_address": ip_address }))
        .await
        .assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn non_admins_cannot_review_login_logs(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/login-logs").acting_as(&user).await.assert_forbidden();

    app.get("/admin/login-logs/recent")
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

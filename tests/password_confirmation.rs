use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn password_confirmation_page_requires_authentication(app: Application) -> laravel::Result<()> {
    app.get("/user/confirm-password").await.assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn sensitive_two_factor_routes_require_password_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.delete("/user/two-factor-authentication")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.get("/user/two-factor-qr-code")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.get("/user/two-factor-secret-key")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.get("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");
    app.post("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    app.get("/user/two-factor-secret-key")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn users_must_confirm_their_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/confirm-password");

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn password_confirmation_returns_to_the_intended_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/").assert_authenticated_as(&user);

    app.get("/settings/two-factor")
        .with_cookies_from(&login)
        .header("accept", "application/json")
        .await
        .assert_status(423)
        .assert_see("Password confirmation required.")
        .assert_session_missing("url.intended");

    let challenged = app.get("/settings/two-factor").with_cookies_from(&login).await;
    challenged
        .assert_redirect_to("/user/confirm-password")
        .assert_session_has("url.intended", "http://localhost/settings/two-factor");

    app.post("/user/confirm-password")
        .with_cookies_from(&challenged)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    let confirmed = app
        .post("/user/confirm-password")
        .with_cookies_from(&challenged)
        .form([("password", "password")])
        .await;
    confirmed
        .assert_redirect_to("/settings/two-factor")
        .assert_session_present("auth.password_confirmed_at")
        .assert_session_missing("url.intended")
        .assert_authenticated_as(&user);

    app.get("/settings/two-factor")
        .with_cookies_from(&confirmed)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/two-factor");

    Ok(())
}

#[laravel::test]
async fn users_can_log_out_other_devices_after_confirming_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/logout-other-devices")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    app.post("/user/logout-other-devices")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn logging_out_other_devices_rehashes_the_password_and_rotates_the_session(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let password_before = user.password.as_str().to_owned();

    let laptop = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    laptop.assert_redirect_to("/").assert_authenticated_as(&user);
    let phone = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    phone.assert_redirect_to("/").assert_authenticated_as(&user);

    let cookie_name = app.config().session.cookie.clone();
    let laptop_cookie = laptop.cookie(&cookie_name).expect("the laptop's session cookie");

    let wrong = app
        .post("/user/logout-other-devices")
        .with_cookies_from(&laptop)
        .from("/settings/password")
        .form([("password", "wrong-password")])
        .await;
    wrong.assert_redirect_back().assert_invalid(&["password"]);
    assert_eq!(User::find_or_fail(user.id).await?.password.as_str(), password_before);
    app.get("/dashboard").with_cookies_from(&phone).await.assert_ok();

    let response = app
        .post("/user/logout-other-devices")
        .with_cookies_from(&laptop)
        .from("/settings/password")
        .form([("password", "password")])
        .await;
    response
        .assert_redirect_back()
        .assert_session_has("status", "You're logged out on your other devices.")
        .assert_authenticated_as(&user);

    let password_after = User::find_or_fail(user.id).await?.password.as_str().to_owned();
    assert_ne!(password_after, password_before);
    let rotated_cookie = response.cookie(&cookie_name).expect("the rotated session cookie");
    assert_ne!(rotated_cookie, laptop_cookie);

    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();
    app.get("/dashboard")
        .with_cookies_from(&phone)
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn logging_out_other_devices_is_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..6 {
        app.post("/user/logout-other-devices")
            .acting_as(&user)
            .form([("password", "wrong-password")])
            .await
            .assert_invalid(&["password"]);
    }

    app.post("/user/logout-other-devices")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_status(429);

    Ok(())
}

use app::models::User;
use laravel::auth::TwoFactorCredentials;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn enabled_user() -> laravel::Result<(User, TwoFactorCredentials)> {
    let credentials = TwoFactorCredentials::generate()?;
    let user = create!(User::factory() {
        password: "password",
        two_factor: &credentials,
    })
    .await?;

    Ok((user, credentials))
}

#[laravel::test]
async fn users_can_enable_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let setup = app
        .post("/user/two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .from("/settings/two-factor")
        .await;
    setup.assert_redirect_back().assert_session_has(
        "status",
        "Scan the QR code and confirm a code to enable two-factor authentication.",
    );

    let secret = app
        .get("/user/two-factor-secret-key")
        .acting_as(&user)
        .password_confirmed()
        .with_cookies_from(&setup)
        .await;
    secret.assert_ok().assert_header("cache-control", "no-store");
    assert!(
        secret
            .json()
            .get("secretKey")
            .and_then(|value| value.as_str())
            .is_some_and(|key| !key.is_empty())
    );

    let qr_code = app
        .get("/user/two-factor-qr-code")
        .acting_as(&user)
        .password_confirmed()
        .with_cookies_from(&setup)
        .await;
    qr_code.assert_ok().assert_header("cache-control", "no-store");
    assert!(
        qr_code
            .json()
            .get("svg")
            .and_then(|value| value.as_str())
            .is_some_and(|svg| svg.contains("<svg"))
    );

    let code = setup.two_factor_code();
    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .with_cookies_from(&setup)
        .from("/settings/two-factor")
        .form([("code", "invalid-code")])
        .await
        .assert_redirect_back()
        .assert_invalid(&["code"]);

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .with_cookies_from(&setup)
        .from("/settings/two-factor")
        .form([("code", code)])
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Two-factor authentication confirmed.");

    let enabled = User::find_or_fail(user.id).await?;
    assert!(enabled.has_two_factor());
    assert_eq!(enabled.two_factor.as_ref().unwrap().recovery_codes().len(), 8);

    app.get("/user/two-factor-secret-key")
        .acting_as(&enabled)
        .password_confirmed()
        .await
        .assert_not_found();
    app.get("/user/two-factor-qr-code")
        .acting_as(&enabled)
        .password_confirmed()
        .await
        .assert_not_found();

    app.post("/user/two-factor-authentication")
        .acting_as(&enabled)
        .password_confirmed()
        .from("/settings/two-factor")
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Two-factor authentication is already enabled.");

    Ok(())
}

#[laravel::test]
async fn two_factor_endpoints_are_not_found_when_disabled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/two-factor-qr-code")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_not_found();
    app.get("/user/two-factor-secret-key")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_not_found();
    app.get("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_not_found();
    app.post("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn recovery_codes_can_be_read_and_regenerated(app: Application) -> laravel::Result<()> {
    let (user, credentials) = enabled_user().await?;
    let old_codes = credentials.recovery_codes().to_vec();
    let old_code = old_codes[0].clone();

    let response = app
        .get("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .password_confirmed()
        .await;
    response.assert_ok().assert_header("cache-control", "no-store");
    let codes = response.json();
    assert_eq!(codes.as_array().map(Vec::len), Some(8));
    assert_eq!(codes, serde_json::json!(credentials.recovery_codes()));

    app.post("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .password_confirmed()
        .from("/settings/two-factor")
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Recovery codes regenerated.");

    let refreshed = User::find_or_fail(user.id).await?;
    let new_codes = refreshed.two_factor.as_ref().unwrap().recovery_codes();
    assert_eq!(new_codes.len(), 8);
    assert_ne!(new_codes, old_codes.as_slice());
    assert!(!new_codes.contains(&old_code));

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/two-factor-challenge").assert_guest();

    app.get("/two-factor-challenge")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/two-factor-challenge");

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", old_code.as_str())])
        .await
        .assert_invalid(&["code"]);

    let new_code = new_codes[0].clone();
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", new_code.as_str())])
        .await
        .assert_redirect_to(user.dashboard_path().await?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn two_factor_login_consumes_recovery_codes_once(app: Application) -> laravel::Result<()> {
    let (user, credentials) = enabled_user().await?;
    let recovery_codes = credentials.recovery_codes().to_vec();

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/two-factor-challenge").assert_guest();

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", credentials.current_code())])
        .await
        .assert_redirect_to(user.dashboard_path().await?)
        .assert_authenticated_as(&user);

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/two-factor-challenge");
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", recovery_codes[0].as_str())])
        .await
        .assert_redirect_to(user.dashboard_path().await?);

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", recovery_codes[0].as_str())])
        .await
        .assert_invalid(&["code"]);

    let remaining = User::find_or_fail(user.id).await?;
    assert_eq!(remaining.two_factor.as_ref().unwrap().recovery_codes().len(), 7);

    Ok(())
}

#[laravel::test]
async fn users_can_disable_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let (user, _credentials) = enabled_user().await?;

    app.delete("/user/two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .from("/settings/two-factor")
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Two-factor authentication disabled.");

    let disabled = User::find_or_fail(user.id).await?;
    assert!(disabled.two_factor.is_none());

    app.delete("/user/two-factor-authentication")
        .acting_as(&disabled)
        .password_confirmed()
        .from("/settings/two-factor")
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Two-factor authentication is already disabled.");

    Ok(())
}

#[laravel::test]
async fn challenge_routes_handle_guests_locked_and_authenticated_users(app: Application) -> laravel::Result<()> {
    app.get("/two-factor-challenge").await.assert_redirect_to("/login");
    app.post("/two-factor-challenge")
        .form([("code", "123456")])
        .await
        .assert_unauthorized();

    let (challenged_user, credentials) = enabled_user().await?;
    let login = app
        .post("/login")
        .form([("email", challenged_user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/two-factor-challenge").assert_guest();

    let mut locked = User::find_or_fail(challenged_user.id).await?;
    update!(locked {
        account_locked: true,
        lock_expires_at: Some(laravel::now().plus(30.minutes())),
    })
    .await?;

    app.post("/two-factor-challenge")
        .with_cookies_from(&login)
        .form([("code", credentials.current_code())])
        .await
        .assert_forbidden()
        .assert_see("This account is temporarily locked.");

    let user = User::factory().create().await?;
    app.get("/two-factor-challenge")
        .acting_as(&user)
        .await
        .assert_redirect_to("/");
    app.post("/two-factor-challenge")
        .acting_as(&user)
        .form([("code", "123456")])
        .await
        .assert_redirect_to("/");

    Ok(())
}

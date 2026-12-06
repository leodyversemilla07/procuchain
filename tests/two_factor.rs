use app::models::User;
use app::services::two_factor;
use laravel::testing::prelude::*;
use serde_json::json;

fn now_seconds() -> u64 {
    let seconds = laravel::now().format("%s").parse().expect("Unix seconds");
    assert!(seconds > 0);
    seconds
}

async fn enable_two_factor(app: &Application, user: &User) -> laravel::Result<(String, Vec<String>)> {
    app.post("/user/two-factor-authentication")
        .acting_as(user)
        .await
        .assert_redirect();

    let pending = User::find_or_fail(user.id).await?;
    let secret = pending
        .two_factor_secret
        .as_ref()
        .expect("setup secret")
        .as_str()
        .to_owned();
    let code = two_factor::code_at(&secret, now_seconds()).expect("current TOTP code");

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&pending)
        .json(json!({"code": code}))
        .await
        .assert_redirect();

    let enabled = User::find_or_fail(user.id).await?;
    assert!(enabled.has_enabled_two_factor());
    let recovery_codes = enabled
        .two_factor_recovery_codes
        .as_ref()
        .expect("recovery codes")
        .iter()
        .cloned()
        .collect();

    Ok((secret, recovery_codes))
}

#[test]
fn totp_matches_the_rfc_6238_sha1_vector_and_allows_one_time_step_skew() {
    let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    let code = two_factor::code_at(secret, 59).expect("code");
    assert_eq!(code, "287082");
    assert!(two_factor::verify_code_at(secret, &code, 59));
    assert!(two_factor::verify_code_at(secret, &code, 60));
    assert!(!two_factor::verify_code_at(secret, "000000", 59));
}

#[laravel::test]
async fn users_can_enroll_confirm_and_disable_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/two-factor")
        .equals("twoFactorEnabled", false)
        .equals("requiresConfirmation", true);

    app.post("/user/two-factor-authentication")
        .acting_as(&user)
        .await
        .assert_redirect();
    let pending = User::find_or_fail(user.id).await?;
    let secret = pending
        .two_factor_secret
        .as_ref()
        .expect("setup secret")
        .as_str()
        .to_owned();

    app.get("/user/two-factor-qr-code")
        .acting_as(&pending)
        .await
        .assert_json_path(
            "svg",
            two_factor::qr_svg(&two_factor::provisioning_uri(&pending, &secret))?,
        );
    app.get("/user/two-factor-secret-key")
        .acting_as(&pending)
        .await
        .assert_json_path("secretKey", &secret);

    let code = two_factor::code_at(&secret, now_seconds()).expect("current TOTP code");
    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&pending)
        .json(json!({"code": code}))
        .await
        .assert_redirect();

    let enabled = User::find_or_fail(user.id).await?;
    assert!(enabled.has_enabled_two_factor());

    app.delete("/user/two-factor-authentication")
        .acting_as(&enabled)
        .await
        .assert_redirect();
    let disabled = User::find_or_fail(user.id).await?;
    assert!(!disabled.has_enabled_two_factor());
    assert!(disabled.two_factor_secret.is_none());
    assert!(disabled.two_factor_recovery_codes.is_none());

    Ok(())
}

#[laravel::test]
async fn two_factor_login_uses_totp_and_consumes_recovery_codes_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (secret, recovery_codes) = enable_two_factor(&app, &user).await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/two-factor-challenge").assert_guest();

    let code = two_factor::code_at(&secret, now_seconds()).expect("current TOTP code");
    app.post("/two-factor-challenge")
        .form([("code", code.as_str())])
        .with_cookies_from(&login)
        .await
        .assert_redirect_to(user.dashboard_path().await?)
        .assert_authenticated_as(&user);

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/two-factor-challenge");
    app.post("/two-factor-challenge")
        .form([("recovery_code", recovery_codes[0].as_str())])
        .with_cookies_from(&login)
        .await
        .assert_redirect_to(user.dashboard_path().await?);

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    app.post("/two-factor-challenge")
        .form([("recovery_code", recovery_codes[0].as_str())])
        .with_cookies_from(&login)
        .await
        .assert_invalid(&["recovery_code"]);

    let remaining = User::find_or_fail(user.id).await?;
    assert_eq!(remaining.two_factor_recovery_codes.as_ref().unwrap().len(), 7);

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .json(json!({"password": "wrong-password"}))
        .await
        .assert_invalid(&["password"]);
    assert!(User::find(user.id).await?.is_some());

    app.delete("/settings/profile")
        .acting_as(&user)
        .json(json!({"password": "password"}))
        .await
        .assert_redirect_to("/");
    assert!(User::find(user.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_leaves_other_accounts_untouched(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .json(json!({"password": "password"}))
        .await
        .assert_redirect_to("/");

    assert!(User::find(other.id).await?.is_some());
    Ok(())
}

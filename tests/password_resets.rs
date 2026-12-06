use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::{mail, testing::prelude::*};

#[laravel::test]
async fn password_reset_links_reset_password_once_and_log_the_user_out(app: Application) -> laravel::Result<()> {
    let sent = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = sent.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].has_to(&user.email));
    let token = emails[0].mailable().token.clone();

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .component("auth/reset-password")
        .equals("token", &token)
        .equals("email", &user.email);

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "replacement-password-123"),
            ("password_confirmation", "replacement-password-123"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "replacement-password-123")])
        .await
        .assert_redirect_to(user.dashboard_path().await?);

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "another-password-123"),
            ("password_confirmation", "another-password-123"),
        ])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn forgot_password_does_not_disclose_unknown_email_addresses(app: Application) -> laravel::Result<()> {
    let sent = mail::fake();
    app.post("/forgot-password")
        .form([("email", "unknown@example.com")])
        .await
        .assert_redirect();
    sent.assert_nothing_sent();

    Ok(())
}

use app::models::User;
use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::{mail, testing::prelude::*};

#[laravel::test]
async fn unverified_users_can_request_and_follow_signed_verification_links(app: Application) -> laravel::Result<()> {
    let sent = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/verify-email")
        .equals("email", &user.email);

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();

    let emails = sent.queued::<VerificationEmail>();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].has_to(&user.email));
    let link = emails[0].mailable().url.clone();

    app.get(link).acting_as(&user).await.assert_redirect();
    assert!(User::find_or_fail(user.id).await?.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn invalid_verification_links_return_to_the_verification_prompt(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(format!("/email/verify/{}/tampered", user.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/email/verify");

    Ok(())
}

#[laravel::test]
async fn verified_users_are_sent_away_from_the_verification_prompt(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_redirect_to(user.dashboard_path().await?);

    Ok(())
}

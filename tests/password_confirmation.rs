use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn password_confirmation_page_requires_authentication(app: Application) -> laravel::Result<()> {
    app.get("/user/confirm-password").await.assert_redirect_to("/login");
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

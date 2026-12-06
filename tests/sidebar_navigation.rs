use app::models::User;
use laravel::model::update;
use laravel::testing::prelude::*;

/// The sidebar is built on the client from the shared props, so the server
/// contract it depends on is the permission set of every role.
async fn user_with_role(role: &str) -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some(role.to_owned()),
    })
    .await?;

    Ok(user)
}

#[laravel::test]
async fn the_admin_receives_every_permission_the_sidebar_needs(app: Application) -> laravel::Result<()> {
    let user = user_with_role("admin").await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.role", "admin")
        .contains("auth.permissions", "view admin dashboard")
        .contains("auth.permissions", "view procurement")
        .equals("auth.can.manageProcurement", true)
        .equals("auth.can.manageUsers", true)
        .equals("auth.can.accessBlockchain", true);

    Ok(())
}

#[laravel::test]
async fn the_bac_secretariat_receives_every_permission_the_sidebar_needs(app: Application) -> laravel::Result<()> {
    let user = user_with_role("bac_secretariat").await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.role", "bac_secretariat")
        .contains("auth.permissions", "view bac-secretariat dashboard")
        .contains("auth.permissions", "view procurement")
        .equals("auth.can.manageProcurement", true)
        .equals("auth.can.manageUsers", false);

    Ok(())
}

#[laravel::test]
async fn the_bac_chairman_receives_every_permission_the_sidebar_needs(app: Application) -> laravel::Result<()> {
    let user = user_with_role("bac_chairman").await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.role", "bac_chairman")
        .contains("auth.permissions", "view bac-chairman dashboard")
        .contains("auth.permissions", "view procurement")
        .equals("auth.can.manageProcurement", false)
        .equals("auth.can.approveProcurement", true);

    Ok(())
}

#[laravel::test]
async fn the_hope_role_receives_every_permission_the_sidebar_needs(app: Application) -> laravel::Result<()> {
    let user = user_with_role("hope").await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.role", "hope")
        .contains("auth.permissions", "view hope dashboard")
        .contains("auth.permissions", "view procurement")
        .equals("auth.can.manageProcurement", false)
        .equals("auth.can.manageUsers", false);

    Ok(())
}

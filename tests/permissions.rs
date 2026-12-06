use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use spatie_permission::HasRoles;

#[laravel::test]
async fn a_users_primary_role_is_assigned_as_a_persisted_spatie_role(_app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Permission Test",
        email: "permissions@example.test",
        role: Some("bac_secretariat".to_owned()),
        password: "password",
        ..
    })
    .await?;

    assert_eq!(user.get_role_names().await?, ["bac_secretariat"]);
    assert!(user.check_permission_to("manage procurement initiation").await?);
    assert!(!user.check_permission_to("manage users").await?);

    Ok(())
}

#[laravel::test]
async fn custom_roles_and_direct_permissions_authorize_protected_pages(app: Application) -> laravel::Result<()> {
    let role_user = create!(User {
        name: "Custom Role User",
        email: "custom-role@example.test",
        password: "password",
        ..
    })
    .await?;
    let registrar = laravel::resolve::<spatie_permission::PermissionRegistrar>().await?;
    let role = registrar.find_or_create_role("report_viewer", "web", None).await?;
    let permission = registrar.find_or_create_permission("view procurement", "web").await?;
    role.give_permission_to(&permission).await?;
    role_user.assign_role("report_viewer").await?;

    app.get("/admin/reports").acting_as(&role_user).await.assert_ok();

    let direct_user = create!(User {
        name: "Direct Permission User",
        email: "direct-permission@example.test",
        password: "password",
        ..
    })
    .await?;
    direct_user.give_permission_to("view procurement").await?;

    app.get("/admin/reports").acting_as(&direct_user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_user_can_access_dashboards_for_any_assigned_role(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Multiple Dashboard Roles",
        email: "multiple-dashboard-roles@example.test",
        password: "password",
        role: Some("hope".to_owned()),
        ..
    })
    .await?;
    user.assign_role("bac_secretariat").await?;

    app.get("/bac-secretariat/dashboard").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn reseeding_preserves_multiple_roles_and_direct_permissions(_app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Multi Role User",
        email: "multi-role@example.test",
        password: "password",
        role: Some("bac_secretariat".to_owned()),
        ..
    })
    .await?;
    user.assign_role("hope").await?;
    user.give_permission_to("create users").await?;

    app::seeders::permissions().await?;

    let roles = user.get_role_names().await?;
    assert!(roles.contains(&"bac_secretariat".to_owned()));
    assert!(roles.contains(&"hope".to_owned()));
    assert!(user.check_permission_to("create users").await?);

    Ok(())
}

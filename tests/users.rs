use app::jobs::publish_user_registration::PublishUserRegistration;
use app::models::User;
use laravel::{http::client, model::update, queue, testing::prelude::*};
use serde_json::json;
use spatie_permission::HasRoles;

fn user_app() -> Application {
    app::testing::configure()
        .with_env("MULTICHAIN_RPC_HOST", "127.0.0.1")
        .with_env("MULTICHAIN_RPC_PORT", "4786")
        .with_env("MULTICHAIN_RPC_USERNAME", "test-user")
        .with_env("MULTICHAIN_RPC_PASSWORD", "test-password")
        .with_env("MULTICHAIN_CHAIN_NAME", "testchain")
        .create()
}

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned())
    })
    .await?;
    Ok(user)
}

async fn user_with_role(role: &str) -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some(role.to_owned())
    })
    .await?;
    Ok(user)
}

#[laravel::test]
async fn guests_and_non_admins_cannot_manage_users(app: Application) -> laravel::Result<()> {
    app.get("/admin/users").await.assert_redirect_to("/login");
    let user = user_with_role("hope").await?;
    app.get("/admin/users").acting_as(&user).await.assert_status(403);
    Ok(())
}

#[laravel::test]
async fn admins_can_list_users_without_exposing_passwords_or_their_own_record(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let user = user_with_role("hope").await?;

    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/user-management")
        .equals("users.0.id", user.id)
        .equals("users.0.role", "hope")
        .missing("users.0.password")
        .equals("users.0.two_factor_enabled", false)
        .equals("roles.0", "admin");

    Ok(())
}

#[laravel::test(app = user_app)]
async fn admins_can_create_and_update_users_with_a_multichain_address(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence().push(json!({"result": "generated-address", "error": null})),
    );
    let jobs = queue::fake();

    app.post("/admin/users")
        .acting_as(&admin)
        .json(json!({
            "name": "New Operator",
            "email": "NEW.OPERATOR@example.com",
            "role": "bac_secretariat",
            "password": "Strong-pass-123!",
            "password_confirmation": "Strong-pass-123!",
        }))
        .await
        .assert_redirect();

    let mut created = User::query()
        .filter(User::email.eq("new.operator@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(created.blockchain_address.as_deref(), Some("generated-address"));
    jobs.assert_pushed::<PublishUserRegistration>();
    http.assert_sent_count(1);

    app.put(format!("/admin/users/{}", created.id))
        .acting_as(&admin)
        .json(json!({
            "name": "Updated Operator",
            "email": "operator.updated@example.com",
            "role": "hope",
            "password": "",
            "password_confirmation": "",
        }))
        .await
        .assert_redirect();

    created = User::query().find_or_fail(created.id).await?;
    assert_eq!(created.name, "Updated Operator");
    assert_eq!(created.role.as_deref(), Some("hope"));
    assert_eq!(created.blockchain_address.as_deref(), Some("generated-address"));
    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_themselves_or_the_last_admin(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    app.delete(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.put(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .json(json!({
            "name": admin.name,
            "email": admin.email,
            "role": "bac_secretariat",
            "password": "",
            "password_confirmation": "",
        }))
        .await
        .assert_status(403);
    assert!(User::query().find(admin.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn cannot_delete_the_last_admin_when_admin_is_a_secondary_role(app: Application) -> laravel::Result<()> {
    let deleter = User::factory().create().await?;
    deleter.give_permission_to("delete users").await?;
    let target = user_with_role("hope").await?;
    target.assign_role("admin").await?;

    app.delete(format!("/admin/users/{}", target.id))
        .acting_as(&deleter)
        .await
        .assert_status(403);
    assert!(User::query().find(target.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn admins_can_bulk_delete_users_but_cannot_remove_the_last_admin(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let user = user_with_role("hope").await?;
    app.delete("/admin/users")
        .acting_as(&admin)
        .json(json!({"user_ids": [user.id]}))
        .await
        .assert_redirect();
    assert!(User::query().find(user.id).await?.is_none());

    app.delete("/admin/users")
        .acting_as(&admin)
        .json(json!({"user_ids": [admin.id]}))
        .await
        .assert_redirect();
    assert!(User::query().find(admin.id).await?.is_some());
    Ok(())
}

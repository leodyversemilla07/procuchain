use app::models::User;
use laravel::model::update;
use laravel::testing::prelude::*;
use spatie_permission::HasRoles;

async fn user_with_role(role: &str) -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some(role.to_owned()),
    })
    .await?;
    Ok(user)
}

#[laravel::test]
async fn admin_blockchain_tools_are_reserved_for_the_admin_role(app: Application) -> laravel::Result<()> {
    let secretariat = user_with_role("bac_secretariat").await?;

    // The BAC Secretariat holds "view blockchain transactions" and "publish to blockchain",
    // but the admin platform tools stay reserved for the admin role.
    assert!(secretariat.check_permission_to("view blockchain transactions").await?);
    assert!(secretariat.check_permission_to("publish to blockchain").await?);

    app.get("/admin/blockchain-explorer")
        .acting_as(&secretariat)
        .await
        .assert_forbidden();
    app.get("/admin/blockchain-explorer/block?block=12")
        .acting_as(&secretariat)
        .await
        .assert_forbidden();
    app.get("/admin/blockchain-explorer/transaction?id=txid")
        .acting_as(&secretariat)
        .await
        .assert_forbidden();
    app.get("/admin/blockchain-explorer/search?query=txid")
        .acting_as(&secretariat)
        .await
        .assert_forbidden();
    app.get("/admin/blockchain-explorer/stream/procurement.events/items")
        .acting_as(&secretariat)
        .await
        .assert_forbidden();
    app.get("/admin/blockchain-explorer/address/address")
        .acting_as(&secretariat)
        .await
        .assert_forbidden();
    app.get("/admin/network")
        .acting_as(&secretariat)
        .await
        .assert_forbidden();
    app.get("/admin/network/data")
        .acting_as(&secretariat)
        .await
        .assert_forbidden();
    app.post("/admin/sync-blockchain")
        .acting_as(&secretariat)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn other_roles_cannot_reach_the_admin_blockchain_tools(app: Application) -> laravel::Result<()> {
    for role in ["bac_chairman", "hope"] {
        let user = user_with_role(role).await?;

        app.get("/admin/blockchain-explorer")
            .acting_as(&user)
            .await
            .assert_forbidden();
        app.get("/admin/network").acting_as(&user).await.assert_forbidden();
        app.post("/admin/sync-blockchain")
            .acting_as(&user)
            .await
            .assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn a_user_with_the_admin_spatie_role_reaches_the_admin_blockchain_tools(app: Application) -> laravel::Result<()> {
    let user = user_with_role("admin").await?;
    user.assign_role("admin").await?;

    app.get("/admin/blockchain-explorer").acting_as(&user).await.assert_ok();

    Ok(())
}

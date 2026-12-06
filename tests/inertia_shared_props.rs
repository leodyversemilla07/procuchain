use app::models::User;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn inertia_shares_the_quote_flash_and_role_permissions(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned())
    })
    .await?;

    app.get("/")
        .acting_as(&user)
        .with_session(json!({
            "success": "Saved successfully",
            "warning": "Check the uploaded file",
        }))
        .await
        .assert_ok()
        .assert_inertia()
        .component("home")
        .has("quote.message")
        .has("quote.author")
        .equals("flash.success", "Saved successfully")
        .equals("flash.warning", "Check the uploaded file")
        .equals("auth.role", "bac_secretariat")
        .has("auth.roles")
        .contains("auth.permissions", "view bac-secretariat dashboard")
        .contains("auth.permissions", "view procurement")
        .equals("auth.can.manageProcurement", true)
        .equals("auth.can.approveProcurement", false)
        .equals("auth.can.manageDocuments", true)
        .equals("auth.can.viewDocuments", true)
        .equals("auth.can.manageStages", true)
        .equals("auth.can.accessBlockchain", true)
        .equals("auth.can.manageUsers", false);

    Ok(())
}

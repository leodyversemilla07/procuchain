use laravel::db::seeder;
use spatie_permission::{HasRoles, PermissionRegistrar};

use crate::models::User;

#[seeder]
pub async fn permissions() -> laravel::Result<()> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let roles = [
        (
            "admin",
            vec![
                "view admin dashboard",
                "view bac-secretariat dashboard",
                "view bac-chairman dashboard",
                "view hope dashboard",
                "view procurement",
                "edit procurement",
                "delete procurement",
                "publish procurement",
                "manage procurements",
                "upload documents",
                "view documents",
                "download documents",
                "delete documents",
                "manage users",
                "create users",
                "edit users",
                "delete users",
                "assign roles",
                "manage procurement initiation",
                "manage pre-procurement conference",
                "manage bidding documents",
                "manage pre-bid conference",
                "manage supplemental bid bulletin",
                "manage bid opening",
                "manage bid evaluation",
                "manage post-qualification",
                "manage bac resolution",
                "manage notice of award",
                "manage performance bond contract po",
                "manage notice to proceed",
                "manage monitoring",
                "manage completion",
                "approve procurement",
                "reject procurement",
                "approve stage transition",
                "view blockchain transactions",
                "publish to blockchain",
                "manage notifications",
                "send notifications",
                "manage settings",
                "view settings",
            ],
        ),
        (
            "bac_secretariat",
            vec![
                "view bac-secretariat dashboard",
                "create procurement",
                "view procurement",
                "edit procurement",
                "publish procurement",
                "manage procurements",
                "upload documents",
                "view documents",
                "download documents",
                "manage procurement initiation",
                "manage pre-procurement conference",
                "manage bidding documents",
                "manage pre-bid conference",
                "manage supplemental bid bulletin",
                "manage bid opening",
                "manage bid evaluation",
                "manage post-qualification",
                "manage bac resolution",
                "manage notice of award",
                "manage performance bond contract po",
                "manage notice to proceed",
                "manage monitoring",
                "manage completion",
                "publish to blockchain",
                "view blockchain transactions",
                "view settings",
            ],
        ),
        (
            "bac_chairman",
            vec![
                "view bac-chairman dashboard",
                "view procurement",
                "view documents",
                "download documents",
                "approve procurement",
                "reject procurement",
                "approve stage transition",
                "view blockchain transactions",
                "view settings",
            ],
        ),
        (
            "hope",
            vec![
                "view hope dashboard",
                "view procurement",
                "view documents",
                "download documents",
                "approve procurement",
                "view blockchain transactions",
                "view settings",
            ],
        ),
    ];

    for (role_name, permission_names) in roles {
        let role = registrar.find_or_create_role(role_name, "web", None).await?;
        for permission_name in permission_names {
            let permission = registrar.find_or_create_permission(permission_name, "web").await?;
            role.give_permission_to(&permission).await?;
        }
    }

    for user in User::query().get().await? {
        if let Some(role) = user.role.as_deref()
            && user.get_role_names().await?.is_empty()
        {
            user.assign_role(role).await?;
        }
    }

    Ok(())
}

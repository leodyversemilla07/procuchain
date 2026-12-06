use laravel::container::Inject;
use laravel::event::{Event, listener};
use laravel::model::{Created, Updated};
use spatie_permission::PermissionRegistrar;

use crate::models::User;

#[listener(at_dispatch)]
pub async fn sync_user_role_on_create(
    event: Event<Created<User>>,
    registrar: Inject<PermissionRegistrar>,
) -> laravel::Result<()> {
    if let Some(role) = event.model.role.as_deref() {
        registrar.for_model(&event.model)?.sync_roles([role]).await?;
    }

    Ok(())
}

#[listener(at_dispatch)]
pub async fn sync_user_role_on_update(
    event: Event<Updated<User>>,
    registrar: Inject<PermissionRegistrar>,
) -> laravel::Result<()> {
    if event.changes.has(User::role)
        && let Some(role) = event.model.role.as_deref()
    {
        registrar.for_model(&event.model)?.sync_roles([role]).await?;
    }

    Ok(())
}

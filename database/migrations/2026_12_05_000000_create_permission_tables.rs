pub async fn migrate(tx: &mut laravel::db::AnyTransaction<'_>) -> laravel::Result<()> {
    let tables = [
        "permissions",
        "roles",
        "model_has_permissions",
        "model_has_roles",
        "role_has_permissions",
    ];
    let mut existing = 0;

    for table in tables {
        if tx.schema().has_table(table).await? {
            existing += 1;
        }
    }

    match existing {
        0 => spatie_permission::migrate(tx).await,
        count if count == tables.len() => Ok(()),
        _ => Err(laravel::Error::msg(
            "Permission tables are partially present; reconcile the Spatie schema before migrating.",
        )),
    }
}

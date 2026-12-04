use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn cleanup_removes_expired_cache_entries_and_stale_sessions(app: Application) -> laravel::Result<()> {
    let now = laravel::now();

    let expired = now.clone() - 2.hours();
    db::query!("INSERT INTO cache (key, value, expiration) VALUES ('expired-entry', 'value', {expired})")
        .insert()
        .await?;

    let live = now.clone() + 2.hours();
    db::query!("INSERT INTO cache (key, value, expiration) VALUES ('live-entry', 'value', {live})")
        .insert()
        .await?;

    let expired = now.clone() - 2.hours();
    db::query!("INSERT INTO cache_locks (key, owner, expiration) VALUES ('expired-lock', 'owner', {expired})")
        .insert()
        .await?;

    let stale = now.clone() - 48.hours();
    db::query!(
        "INSERT INTO sessions (id, user_id, payload, last_activity) VALUES ('stale-session', NULL, 'payload', {stale})"
    )
    .insert()
    .await?;

    let recent = now.clone() - 1.hours();
    db::query!(
        "INSERT INTO sessions (id, user_id, payload, last_activity) VALUES ('live-session', NULL, 'payload', {recent})"
    )
    .insert()
    .await?;

    app.command("cache:cleanup --hours=24")
        .await
        .assert_successful()
        .assert_output_contains("Deleted 1 expired cache entries")
        .assert_output_contains("Deleted 1 expired cache locks")
        .assert_output_contains("Deleted 1 old sessions")
        .assert_error_output_contains("Database cleanup completed!");

    app.assert_database_missing("cache", json!({ "key": "expired-entry" }))
        .await;
    app.assert_database_has("cache", json!({ "key": "live-entry" })).await;
    app.assert_database_missing("cache_locks", json!({ "key": "expired-lock" }))
        .await;
    app.assert_database_missing("sessions", json!({ "id": "stale-session" }))
        .await;
    app.assert_database_has("sessions", json!({ "id": "live-session" }))
        .await;

    Ok(())
}

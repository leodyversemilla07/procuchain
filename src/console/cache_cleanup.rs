use laravel::console::{Console, command};
use laravel::db;
use laravel::prelude::*;

/// Remove expired cache entries and stale sessions from the database.
#[command("cache:cleanup")]
pub async fn cleanup(
    console: &mut Console,
    /// Remove sessions that have been idle for this many hours.
    #[arg(long, default_value = "24")]
    hours: i64,
) -> laravel::Result<()> {
    let now = laravel::now();
    let cutoff = now.clone() - hours.hours();

    console.info(format!(
        "Cleaning up database cache and session data older than {hours} hours..."
    ));

    let expired_entries = db::table("cache")
        .filter(db::col("expiration").lt(now.clone()))
        .delete()
        .await?;
    let expired_locks = db::table("cache_locks")
        .filter(db::col("expiration").lt(now.clone()))
        .delete()
        .await?;
    let stale_sessions = db::table("sessions")
        .filter(db::col("last_activity").lt(cutoff))
        .delete()
        .await?;

    console.line(format!("Deleted {expired_entries} expired cache entries"));
    console.line(format!("Deleted {expired_locks} expired cache locks"));
    console.line(format!("Deleted {stale_sessions} old sessions"));
    console.success("Database cleanup completed!");

    Ok(())
}

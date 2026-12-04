use std::time::{Duration, SystemTime};

use laravel::console::{Console, command};
use laravel::storage;
use laravel::stream::TryStreamExt;

const UPLOAD_DIRECTORY: &str = "temp/blockchain-uploads";

/// Remove orphaned blockchain upload files left behind by failed publish jobs.
#[command("temp:cleanup")]
pub async fn cleanup(
    console: &mut Console,
    #[arg(long, default_value_t = 1)] hours: u64,
    #[arg(long)] dry_run: bool,
) -> laravel::Result<()> {
    if !storage::directory_exists(UPLOAD_DIRECTORY).await? {
        console.line("No temporary uploads directory found.");
        return Ok(());
    }

    let files: Vec<String> = storage::files(UPLOAD_DIRECTORY)?.try_collect().await?;
    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_secs(hours.saturating_mul(3600)))
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let mut removed = 0;
    let mut freed_bytes = 0u64;

    for file in files {
        let Some(modified) = storage::last_modified(&file).await? else {
            continue;
        };
        if modified >= cutoff {
            continue;
        }

        let size = storage::size(&file).await.unwrap_or_default();
        if !dry_run {
            storage::delete(&file).await?;
        }
        removed += 1;
        freed_bytes += size;
    }

    let action = if dry_run { "Would remove" } else { "Removed" };
    console.success(format!(
        "{action} {removed} orphaned upload(s), freeing {} bytes.",
        freed_bytes
    ));

    Ok(())
}

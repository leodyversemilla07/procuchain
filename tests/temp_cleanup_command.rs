use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn temp_cleanup_removes_stale_uploads_and_supports_dry_runs(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    storage::put("temp/blockchain-uploads/stale-a.pdf", b"stale").await?;
    storage::put("temp/blockchain-uploads/stale-b.pdf", b"stale").await?;

    app.command("temp:cleanup --hours=0 --dry-run")
        .await
        .assert_successful()
        .assert_error_output_contains("Would remove 2 orphaned upload(s)");
    disk.assert_exists("temp/blockchain-uploads/stale-a.pdf").await;
    disk.assert_exists("temp/blockchain-uploads/stale-b.pdf").await;

    app.command("temp:cleanup --hours=0")
        .await
        .assert_successful()
        .assert_error_output_contains("Removed 2 orphaned upload(s)");
    disk.assert_missing("temp/blockchain-uploads/stale-a.pdf").await;
    disk.assert_missing("temp/blockchain-uploads/stale-b.pdf").await;

    Ok(())
}

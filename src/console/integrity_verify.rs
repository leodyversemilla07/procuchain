use laravel::cache;
use laravel::console::{Console, command};
use laravel::container::Inject;
use serde_json::json;

use crate::jobs::run_integrity_verification::RunIntegrityVerification;
use crate::services::multichain::MultiChain;

/// Verify the procurement mirror against the blockchain without repairing it.
///
/// The command runs the same job as the admin verification, with the repair
/// step disabled, so an operator can check the mirror without changing data.
#[command("integrity:verify")]
pub async fn verify(
    console: &mut Console,
    multichain: Inject<MultiChain>,
    /// The name recorded as the actor of the verification run.
    #[arg(long, default_value = "system")]
    actor: String,
) -> laravel::Result<()> {
    let run_id = laravel::str::uuid().to_string();
    let cache_key = format!("integrity:verification:{run_id}");
    let active_key = format!("{cache_key}:active");

    console.info(format!("Starting integrity verification (run {run_id})..."));

    let verification = RunIntegrityVerification {
        cache_key: cache_key.clone(),
        active_key,
        run_id: run_id.clone(),
        actor_name: actor,
        auto_repair: false,
    };
    verification.handle(multichain).await?;

    let status: Option<serde_json::Value> = cache::get(&cache_key).await?;
    let result = status
        .as_ref()
        .and_then(|status| status.get("result"))
        .cloned()
        .unwrap_or_else(|| json!({}));

    console.new_line();
    console.info("Verification Summary");
    console.new_line();
    console.line(format!("  Run ID:   {run_id}"));
    console.line(format!(
        "  Verified: {} records",
        result["verified"].as_i64().unwrap_or_default()
    ));
    console.line(format!(
        "  Violations: {}",
        result["violations"].as_i64().unwrap_or_default()
    ));
    console.new_line();
    console.line("No repairs were performed. Run `blockchain:audit --repair` to restore the mirror.");

    Ok(())
}

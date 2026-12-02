use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::services::multichain::MultiChain;

/// Check the configured MultiChain RPC connection.
#[command("multichain:check")]
async fn check(console: &mut Console, multichain: Inject<MultiChain>) -> laravel::Result<()> {
    let info = multichain.get_info().await?;
    let chain = info
        .get("chainname")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown");
    let version = info
        .get("version")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown");

    console.success(format!("Connected to MultiChain {chain} (node {version})."));

    Ok(())
}

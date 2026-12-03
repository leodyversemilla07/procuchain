use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::services::{blockchain_sync, multichain::MultiChain};

/// Synchronize procurement records from the configured MultiChain node.
#[command("blockchain:sync")]
pub async fn sync(console: &mut Console, multichain: Inject<MultiChain>) -> laravel::Result<()> {
    let counts = blockchain_sync::sync_all(&multichain).await?;
    console.success("Blockchain synchronization completed.");
    console.line(format!("{counts:#?}"));

    Ok(())
}

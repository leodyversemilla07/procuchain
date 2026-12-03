use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{BlockchainSyncPolicy, User};
use crate::services::{blockchain_sync, multichain::MultiChain};

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(BlockchainSyncPolicy::manage, ()).await?;

    let synced = blockchain_sync::sync_all(&multichain).await?;
    Ok(Json(json!({ "success": true, "synced": synced })))
}

use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::MultiChainConfig;
use crate::models::{BlockchainExplorerPolicy, IntegrityViolationLogPolicy, User};
use crate::services::{blockchain_explorer, integrity_mirror, multichain::MultiChain, streams};

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    config: Section<MultiChainConfig>,
) -> laravel::Result<Page> {
    actor.authorize(BlockchainExplorerPolicy::view, ()).await?;
    let can_view_mirror = actor.can(IntegrityViolationLogPolicy::view_any, ()).await?;

    Ok(inertia::render(
        "admin/blockchain-explorer",
        props! {
            snapshot => inertia::lazy(async move || blockchain_explorer::snapshot(&multichain, &config).await),
            streamNames => streams::display_names(),
            canViewMirror => inertia::always(can_view_mirror),
            if can_view_mirror {
                mirrorStatus => inertia::optional(async || match integrity_mirror::status().await {
                    Ok(status) => Some(status),
                    Err(error) => {
                        tracing::warn!(%error, "Failed to load blockchain mirror status");
                        None
                    }
                }),
            }
        },
    ))
}

#[laravel::query]
pub struct BlockLookup {
    block: Option<String>,
}

pub async fn block(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    Query(filter): Query<BlockLookup>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(BlockchainExplorerPolicy::view, ()).await?;
    let Some(block) = filter
        .block
        .filter(|block| !block.trim().is_empty() && block.len() <= 128)
    else {
        return Ok(Json(failure("Block hash or height is required.")));
    };

    let block = block_value(&block);
    match multichain.get_block(block, 4).await {
        Ok(block) => Ok(Json(json!({ "success": true, "block": block }))),
        Err(error) => {
            tracing::warn!(%error, "Blockchain block lookup failed");
            Ok(Json(failure("Failed to retrieve block details. Please try again.")))
        }
    }
}

#[laravel::query]
pub struct TransactionLookup {
    txid: Option<String>,
}

pub async fn transaction(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    Query(filter): Query<TransactionLookup>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(BlockchainExplorerPolicy::view_transactions, ()).await?;
    let Some(txid) = filter.txid.filter(|txid| !txid.trim().is_empty() && txid.len() <= 128) else {
        return Ok(Json(failure("Transaction ID is required.")));
    };

    match multichain.get_raw_transaction(&txid, true).await {
        Ok(transaction) => Ok(Json(json!({ "success": true, "transaction": transaction }))),
        Err(error) => {
            tracing::warn!(%error, "Blockchain transaction lookup failed");
            Ok(Json(failure(
                "Failed to retrieve transaction details. Please try again.",
            )))
        }
    }
}

#[laravel::query]
pub struct StreamItemsFilter {
    count: Option<i64>,
    start: Option<i64>,
}

pub async fn stream_items(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    Params(stream): Params<String>,
    Query(filter): Query<StreamItemsFilter>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(BlockchainExplorerPolicy::view, ()).await?;
    if stream.trim().is_empty() || stream.len() > 128 {
        return Ok(Json(failure("Stream name is invalid.")));
    }

    let count = filter.count.unwrap_or(100).clamp(1, 100) as u64;
    let start = filter.start.unwrap_or(-100).clamp(-100_000, 100_000);
    match multichain.list_stream_items(&stream, true, count, start).await {
        Ok(items) => Ok(Json(json!({ "success": true, "items": items }))),
        Err(error) => {
            tracing::warn!(%error, stream, "Blockchain stream lookup failed");
            Ok(Json(failure("Failed to retrieve stream items. Please try again.")))
        }
    }
}

pub async fn address(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    Params(address): Params<String>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(BlockchainExplorerPolicy::view, ()).await?;
    if address.trim().is_empty() || address.len() > 256 {
        return Ok(Json(failure("Address is invalid.")));
    }

    let validation = match multichain.validate_address_details(&address).await {
        Ok(validation) => validation,
        Err(error) => {
            tracing::warn!(%error, "Blockchain address lookup failed");
            return Ok(Json(failure("Failed to retrieve address details. Please try again.")));
        }
    };
    let details = if validation["isvalid"] == true {
        match multichain.list_address(&address).await {
            Ok(details) => details.into_iter().next().unwrap_or(Value::Null),
            Err(error) => {
                tracing::warn!(%error, "Blockchain address details lookup failed");
                Value::Null
            }
        }
    } else {
        Value::Null
    };

    let mut result = validation.as_object().cloned().unwrap_or_default();
    if let Some(details) = details.as_object() {
        result.extend(details.clone());
    }
    result.entry("address".to_owned()).or_insert(json!(address));

    Ok(Json(json!({ "success": true, "address": result })))
}

#[laravel::query]
pub struct ExplorerSearch {
    query: Option<String>,
}

pub async fn search(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    Query(filter): Query<ExplorerSearch>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(BlockchainExplorerPolicy::view, ()).await?;
    let Some(query) = filter
        .query
        .filter(|query| !query.trim().is_empty() && query.len() <= 256)
    else {
        return Ok(Json(failure("Search query is required.")));
    };

    let mut results = serde_json::Map::new();
    if let Ok(block) = multichain.get_block(block_value(&query), 1).await {
        results.insert("block".to_owned(), block);
    }
    if let Ok(transaction) = multichain.get_raw_transaction(&query, true).await {
        results.insert("transaction".to_owned(), transaction);
    }
    if let Ok(address) = multichain.validate_address_details(&query).await
        && address["isvalid"] == true
    {
        results.insert("address".to_owned(), address);
    }

    Ok(Json(json!({ "success": true, "results": results })))
}

fn block_value(block: &str) -> Value {
    block
        .parse::<u64>()
        .map_or_else(|_| json!(block), |height| json!(height))
}

fn failure(error: &str) -> Value {
    json!({ "success": false, "error": error })
}

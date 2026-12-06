use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{BlockchainExplorerPolicy, User};
use crate::services::blockchain_monitoring::BlockchainMonitoringService;
use crate::services::multichain::MultiChain;

pub async fn index(Authenticated(actor): Authenticated<User>, multichain: Inject<MultiChain>) -> laravel::Result<Page> {
    actor.authorize(BlockchainExplorerPolicy::view, ()).await?;

    let (page, node_reachable) = match explorer_data(&multichain).await {
        Ok((page, reachable)) => (page, Some(reachable)),
        Err(error) => {
            tracing::warn!(%error, "Failed to load blockchain explorer data");
            (ExplorerData::unavailable(), None)
        }
    };
    let health = match BlockchainMonitoringService::health_status_with_probe(&multichain, node_reachable).await {
        Ok(health) => health,
        Err(error) => {
            tracing::warn!(%error, "Failed to load the blockchain health status");
            json!(null)
        }
    };

    Ok(inertia::render(
        "admin/blockchain-explorer",
        props! {
            overview => page.overview,
            latestBlocks => page.latest_blocks,
            streams => page.streams,
            addresses => page.addresses,
            peers => page.peers,
            health => health,
            error => page.error,
        },
    ))
}

/// Clear the blockchain circuit breaker after an administrator confirms.
pub async fn reset_circuit_breaker(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    actor.authorize(BlockchainExplorerPolicy::manage, ()).await?;
    BlockchainMonitoringService::reset_circuit_breaker().await?;

    Ok(Redirect::back().with("status", "Circuit breaker has been reset successfully."))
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

/// The data of the blockchain explorer page, with the result of the node probe.
async fn explorer_data(multichain: &MultiChain) -> laravel::Result<(ExplorerData, bool)> {
    let node_info = multichain.get_info().await?;
    let node_reachable = node_info.get("nodeaddress").is_some();
    let (blockchain_info, network_info, peers, streams, addresses) = tokio::try_join!(
        multichain.get_blockchain_info(),
        multichain.get_network_info(),
        multichain.get_peer_info(),
        multichain.list_streams(),
        multichain.list_addresses(),
    )?;
    let height = blockchain_info["blocks"]
        .as_u64()
        .or_else(|| node_info["blocks"].as_u64())
        .unwrap_or_default();
    let mut latest_blocks = Vec::new();
    for offset in 0..height.saturating_add(1).min(10) {
        let block_height = height - offset;
        match multichain.get_block(json!(block_height), 1).await {
            Ok(block) => latest_blocks.push(block_summary(block)),
            Err(error) => tracing::debug!(%error, block_height, "Could not load a recent blockchain block"),
        }
    }

    let streams = streams
        .into_iter()
        .filter(|stream| stream["name"] != "root")
        .map(stream_summary)
        .collect();
    let addresses = addresses.into_iter().map(address_summary).collect();
    let peers = peers.into_iter().map(peer_summary).collect();

    Ok((
        ExplorerData {
            overview: Some(json!({
                "chain": display_value(&node_info["chainname"], "Unknown"),
                "protocol": display_value(&node_info["protocol"], "Unknown"),
                "blocks": height,
                "difficulty": blockchain_info["difficulty"].as_f64().unwrap_or_default(),
                "connections": network_info["connections"].as_u64().unwrap_or_default(),
                "version": display_value(&node_info["version"], "Unknown"),
                "nodeaddress": display_value(&node_info["nodeaddress"], "Unknown"),
            })),
            latest_blocks,
            streams,
            addresses,
            peers,
            error: None,
        },
        node_reachable,
    ))
}

struct ExplorerData {
    overview: Option<Value>,
    latest_blocks: Vec<Value>,
    streams: Vec<Value>,
    addresses: Vec<Value>,
    peers: Vec<Value>,
    error: Option<String>,
}

impl ExplorerData {
    fn unavailable() -> Self {
        Self {
            overview: None,
            latest_blocks: Vec::new(),
            streams: Vec::new(),
            addresses: Vec::new(),
            peers: Vec::new(),
            error: Some("Blockchain data is unavailable. Check the RPC connection and retry.".to_owned()),
        }
    }
}

fn block_summary(block: Value) -> Value {
    json!({
        "height": block["height"].as_u64().unwrap_or_default(),
        "hash": block["hash"].as_str().unwrap_or("Unknown"),
        "time": block["time"].as_i64().unwrap_or_default(),
        "miner": display_value(&block["miner"], "Unknown"),
        "tx_count": block["tx"].as_array().map_or(0, Vec::len),
        "size": block["size"].as_u64().unwrap_or_default(),
    })
}

fn stream_summary(stream: Value) -> Value {
    json!({
        "name": stream["name"].as_str().unwrap_or("Unknown"),
        "createtxid": stream["createtxid"],
        "streamref": stream["streamref"],
        "items": stream["items"].as_u64().unwrap_or_default(),
        "confirmed": stream["confirmed"].as_u64().unwrap_or_default(),
        "keys": stream["keys"].as_u64().unwrap_or_default(),
        "publishers": stream["publishers"].as_u64().unwrap_or_default(),
        "subscribed": stream["subscribed"].as_bool().unwrap_or(false),
        "synchronized": stream["synchronized"].as_bool().unwrap_or(false),
    })
}

fn address_summary(address: Value) -> Value {
    if let Some(address) = address.as_str() {
        json!({ "address": address, "ismine": true })
    } else {
        json!({
            "address": address["address"].as_str().unwrap_or("Unknown"),
            "ismine": address["ismine"].as_bool().unwrap_or(false),
        })
    }
}

fn peer_summary(peer: Value) -> Value {
    json!({
        "id": peer["id"].as_i64().unwrap_or_default(),
        "addr": peer["addr"].as_str().unwrap_or("Unknown"),
        "addrlocal": peer["addrlocal"],
        "services": peer["services"].as_str().unwrap_or("0000000000000000"),
        "relaytxes": peer["relaytxes"].as_bool().unwrap_or(true),
        "lastsend": peer["lastsend"].as_i64().unwrap_or_default(),
        "lastrecv": peer["lastrecv"].as_i64().unwrap_or_default(),
        "bytessent": peer["bytessent"].as_u64().unwrap_or_default(),
        "bytesrecv": peer["bytesrecv"].as_u64().unwrap_or_default(),
        "conntime": peer["conntime"].as_i64().unwrap_or_default(),
        "timeoffset": peer["timeoffset"].as_i64().unwrap_or_default(),
        "pingtime": peer["pingtime"],
        "minping": peer["minping"],
        "pingwait": peer["pingwait"],
        "version": peer["version"].as_i64().unwrap_or_default(),
        "subver": peer["subver"].as_str().unwrap_or("Unknown"),
        "inbound": peer["inbound"].as_bool().unwrap_or(false),
        "startingheight": peer["startingheight"].as_i64().unwrap_or_default(),
        "banscore": peer["banscore"].as_i64().unwrap_or_default(),
        "synced_headers": peer["synced_headers"].as_i64().unwrap_or_default(),
        "synced_blocks": peer["synced_blocks"].as_i64().unwrap_or_default(),
        "inflight": peer["inflight"].as_array().cloned().unwrap_or_default(),
        "whitelisted": peer["whitelisted"].as_bool().unwrap_or(false),
        "minfeefilter": peer["minfeefilter"].as_f64().unwrap_or_default(),
        "bytesrecv_per_msg": peer["bytesrecv_per_msg"].as_object().cloned().unwrap_or_default(),
        "bytesent_per_msg": peer["bytesent_per_msg"].as_object().cloned().unwrap_or_default(),
    })
}

fn block_value(block: &str) -> Value {
    block
        .parse::<u64>()
        .map_or_else(|_| json!(block), |height| json!(height))
}

fn display_value(value: &Value, fallback: &str) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Number(value) => value.to_string(),
        _ => fallback.to_owned(),
    }
}

fn failure(error: &str) -> Value {
    json!({ "success": false, "error": error })
}

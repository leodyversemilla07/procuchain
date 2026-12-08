use std::collections::BTreeMap;

use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::services::MultiChainConfig;
use crate::services::{
    blockchain_monitoring::{BlockchainMonitoringService, HealthStatus},
    blockchain_network::configured_nodes,
    multichain::MultiChain,
    streams,
};

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplorerSnapshot {
    overview: Option<ChainOverview>,
    latest_blocks: Vec<BlockInfo>,
    streams: Vec<StreamInfo>,
    addresses: Vec<AddressInfo>,
    peers: Vec<PeerInfo>,
    health: Option<HealthStatus>,
    error: Option<&'static str>,
    updated_at: Option<Timestamp>,
}

#[derive(Serialize)]
struct ChainOverview {
    chain: String,
    protocol: String,
    blocks: u64,
    difficulty: f64,
    connections: u64,
    version: String,
    nodeaddress: String,
    nodes: usize,
}

#[derive(Serialize)]
struct BlockInfo {
    height: u64,
    hash: String,
    time: i64,
    miner: String,
    tx_count: usize,
    size: u64,
}

#[derive(Serialize)]
struct StreamInfo {
    name: String,
    createtxid: Option<String>,
    streamref: Option<String>,
    items: u64,
    confirmed: u64,
    keys: u64,
    publishers: u64,
    subscribed: bool,
    synchronized: bool,
}

#[derive(Serialize)]
struct AddressInfo {
    address: String,
    ismine: bool,
}

#[derive(Serialize)]
struct PeerInfo {
    id: i64,
    addr: String,
    addrlocal: Option<String>,
    services: String,
    relaytxes: bool,
    lastsend: i64,
    lastrecv: i64,
    bytessent: u64,
    bytesrecv: u64,
    conntime: i64,
    timeoffset: i64,
    pingtime: Option<f64>,
    minping: Option<f64>,
    pingwait: Option<f64>,
    version: i64,
    subver: String,
    inbound: bool,
    startingheight: i64,
    banscore: i64,
    synced_headers: i64,
    synced_blocks: i64,
    inflight: Vec<i64>,
    whitelisted: bool,
    minfeefilter: f64,
    bytesrecv_per_msg: BTreeMap<String, u64>,
    bytesent_per_msg: BTreeMap<String, u64>,
}

pub async fn snapshot(multichain: &MultiChain, config: &MultiChainConfig) -> ExplorerSnapshot {
    let node_info = multichain.get_info().await;
    let reachable = node_info
        .as_ref()
        .is_ok_and(|info| info["nodeaddress"].as_str().is_some_and(|address| !address.is_empty()));
    let data = match node_info {
        Ok(info) if reachable => chain_snapshot(multichain, config, info).await,
        Ok(_) => Err(laravel::abort(502)),
        Err(error) => Err(error),
    };
    let mut snapshot = match data {
        Ok(snapshot) => snapshot,
        Err(error) => {
            tracing::warn!(%error, "Failed to load blockchain explorer data");
            ExplorerSnapshot {
                error: Some("Blockchain data is unavailable. Check the RPC connection and retry."),
                ..Default::default()
            }
        }
    };

    snapshot.health = match BlockchainMonitoringService::health_status_with_probe(multichain, Some(reachable)).await {
        Ok(health) => Some(health),
        Err(error) => {
            tracing::warn!(%error, "Failed to load the blockchain health status");
            None
        }
    };
    snapshot
}

async fn chain_snapshot(
    multichain: &MultiChain,
    config: &MultiChainConfig,
    node_info: Value,
) -> laravel::Result<ExplorerSnapshot> {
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

    Ok(ExplorerSnapshot {
        overview: Some(ChainOverview {
            chain: display_value(&node_info["chainname"], "Unknown"),
            protocol: display_value(&node_info["protocol"], "Unknown"),
            blocks: height,
            difficulty: blockchain_info["difficulty"].as_f64().unwrap_or_default(),
            connections: network_info["connections"].as_u64().unwrap_or_default(),
            version: display_value(&node_info["version"], "Unknown"),
            nodeaddress: display_value(&node_info["nodeaddress"], "Unknown"),
            nodes: configured_nodes(config).len(),
        }),
        latest_blocks,
        streams,
        addresses,
        peers,
        updated_at: Some(laravel::now().timestamp()),
        ..Default::default()
    })
}

fn block_summary(block: Value) -> BlockInfo {
    BlockInfo {
        height: block["height"].as_u64().unwrap_or_default(),
        hash: block["hash"].as_str().unwrap_or("Unknown").to_owned(),
        time: block["time"].as_i64().unwrap_or_default(),
        miner: display_value(&block["miner"], "Unknown"),
        tx_count: block["tx"].as_array().map_or(0, Vec::len),
        size: block["size"].as_u64().unwrap_or_default(),
    }
}

fn stream_summary(stream: Value) -> StreamInfo {
    StreamInfo {
        name: streams::canonical_name(stream["name"].as_str().unwrap_or("Unknown")).to_owned(),
        createtxid: stream["createtxid"].as_str().map(str::to_owned),
        streamref: stream["streamref"].as_str().map(str::to_owned),
        items: stream["items"].as_u64().unwrap_or_default(),
        confirmed: stream["confirmed"].as_u64().unwrap_or_default(),
        keys: stream["keys"].as_u64().unwrap_or_default(),
        publishers: stream["publishers"].as_u64().unwrap_or_default(),
        subscribed: stream["subscribed"].as_bool().unwrap_or(false),
        synchronized: stream["synchronized"].as_bool().unwrap_or(false),
    }
}

fn address_summary(address: Value) -> AddressInfo {
    if let Some(address) = address.as_str() {
        AddressInfo {
            address: address.to_owned(),
            ismine: true,
        }
    } else {
        AddressInfo {
            address: address["address"].as_str().unwrap_or("Unknown").to_owned(),
            ismine: address["ismine"].as_bool().unwrap_or(false),
        }
    }
}

fn peer_summary(peer: Value) -> PeerInfo {
    PeerInfo {
        id: peer["id"].as_i64().unwrap_or_default(),
        addr: peer["addr"].as_str().unwrap_or("Unknown").to_owned(),
        addrlocal: peer["addrlocal"].as_str().map(str::to_owned),
        services: peer["services"].as_str().unwrap_or("0000000000000000").to_owned(),
        relaytxes: peer["relaytxes"].as_bool().unwrap_or(true),
        lastsend: peer["lastsend"].as_i64().unwrap_or_default(),
        lastrecv: peer["lastrecv"].as_i64().unwrap_or_default(),
        bytessent: peer["bytessent"].as_u64().unwrap_or_default(),
        bytesrecv: peer["bytesrecv"].as_u64().unwrap_or_default(),
        conntime: peer["conntime"].as_i64().unwrap_or_default(),
        timeoffset: peer["timeoffset"].as_i64().unwrap_or_default(),
        pingtime: peer["pingtime"].as_f64(),
        minping: peer["minping"].as_f64(),
        pingwait: peer["pingwait"].as_f64(),
        version: peer["version"].as_i64().unwrap_or_default(),
        subver: peer["subver"].as_str().unwrap_or("Unknown").to_owned(),
        inbound: peer["inbound"].as_bool().unwrap_or(false),
        startingheight: peer["startingheight"].as_i64().unwrap_or_default(),
        banscore: peer["banscore"].as_i64().unwrap_or_default(),
        synced_headers: peer["synced_headers"].as_i64().unwrap_or_default(),
        synced_blocks: peer["synced_blocks"].as_i64().unwrap_or_default(),
        inflight: peer["inflight"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_i64)
            .collect(),
        whitelisted: peer["whitelisted"].as_bool().unwrap_or(false),
        minfeefilter: peer["minfeefilter"].as_f64().unwrap_or_default(),
        bytesrecv_per_msg: serde_json::from_value(peer["bytesrecv_per_msg"].clone()).unwrap_or_default(),
        bytesent_per_msg: serde_json::from_value(peer["bytesent_per_msg"].clone()).unwrap_or_default(),
    }
}

fn display_value(value: &Value, fallback: &str) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Number(value) => value.to_string(),
        _ => fallback.to_owned(),
    }
}

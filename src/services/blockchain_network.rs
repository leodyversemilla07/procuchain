use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::services::MultiChainConfig;
use crate::services::multichain::MultiChain;

#[derive(Deserialize)]
pub struct NetworkNode {
    pub id: String,
    pub name: String,
    pub role: String,
    pub ip: String,
    pub private_ip: String,
    pub p2p_port: u16,
    pub rpc_port: u16,
}

struct Peer {
    id: String,
    bytes_sent: u64,
    bytes_recv: u64,
    ping_time: f64,
    connected_since: i64,
    subver: String,
}

struct NodeStatus {
    blocks: u64,
    connected: bool,
    last_seen: i64,
    subver: String,
    peers: Vec<Peer>,
}

pub async fn network_data(multichain: &MultiChain, config: &MultiChainConfig) -> Value {
    let nodes = configured_nodes(config);
    let ip_map = ip_map(&nodes);
    let mut statuses = HashMap::new();

    for node in &nodes {
        let status = query_node(multichain, node, &ip_map).await;
        statuses.insert(node.id.clone(), status);
    }

    let enriched_nodes = nodes
        .iter()
        .map(|node| {
            let status = &statuses[&node.id];
            json!({
                "id": node.id,
                "name": node.name,
                "role": node.role,
                "ip": mask_ip(&node.ip),
                "p2p_port": node.p2p_port,
                "rpc_port": node.rpc_port,
                "blocks": status.blocks,
                "connected": status.connected,
                "peers": status.peers.len(),
                "lastSeen": status.last_seen,
                "subver": status.subver,
            })
        })
        .collect::<Vec<_>>();
    let connections = build_connections(&nodes, &statuses);
    let connected_nodes = statuses.values().filter(|status| status.connected).count();
    let total_peers = statuses.values().map(|status| status.peers.len()).sum::<usize>();
    let blocks = statuses.values().map(|status| status.blocks).max().unwrap_or_default();
    let version = nodes
        .iter()
        .find_map(|node| statuses.get(&node.id).filter(|status| status.connected))
        .or_else(|| nodes.first().and_then(|node| statuses.get(&node.id)))
        .map_or_else(|| "Unknown".to_owned(), |status| status.subver.clone());

    json!({
        "nodes": enriched_nodes,
        "connections": connections,
        "overview": {
            "blocks": blocks,
            "connected_nodes": connected_nodes,
            "total_nodes": nodes.len(),
            "total_peers": total_peers,
            "chain_name": config.chain_name,
            "version": version,
            "all_connected": connected_nodes == nodes.len(),
        },
    })
}

async fn query_node(multichain: &MultiChain, node: &NetworkNode, ip_map: &HashMap<String, String>) -> NodeStatus {
    let client = multichain.at_node(&node.private_ip, node.rpc_port);
    let (info, peers) = match tokio::try_join!(client.get_info(), client.get_peer_info()) {
        Ok(result) => result,
        Err(error) => {
            tracing::warn!(%error, node = node.id, host = node.private_ip, port = node.rpc_port, "Failed to query MultiChain network node");
            return NodeStatus::offline();
        }
    };
    let subver = display_value(&info["version"], "Unknown");
    let peers = peers
        .iter()
        .filter_map(|peer| {
            let address = peer["addr"].as_str()?;
            let ip = if let Some(address) = address.strip_prefix('[') {
                address.split_once(']')?.0
            } else {
                address.rsplit_once(':').map_or(address, |(ip, _)| ip)
            };
            let id = ip_map.get(ip)?;
            if id == &node.id {
                return None;
            }

            Some(Peer {
                id: id.clone(),
                bytes_sent: peer["bytessent"].as_u64().unwrap_or_default(),
                bytes_recv: peer["bytesrecv"].as_u64().unwrap_or_default(),
                ping_time: peer["pingtime"].as_f64().unwrap_or_default(),
                connected_since: peer["conntime"].as_i64().unwrap_or_default(),
                subver: subver.clone(),
            })
        })
        .collect();

    NodeStatus {
        blocks: info["blocks"].as_u64().unwrap_or_default(),
        connected: true,
        last_seen: laravel::now().timestamp().as_second(),
        subver,
        peers,
    }
}

impl NodeStatus {
    fn offline() -> Self {
        Self {
            blocks: 0,
            connected: false,
            last_seen: 0,
            subver: "Unknown".to_owned(),
            peers: Vec::new(),
        }
    }
}

pub fn configured_nodes(config: &MultiChainConfig) -> Vec<NetworkNode> {
    match config.network_nodes_json.as_deref().map(str::trim) {
        Some(value) if !value.is_empty() && value != "\"\"" && value != "''" => {
            match serde_json::from_str::<Vec<NetworkNode>>(value) {
                Ok(nodes) if !nodes.is_empty() => unique_nodes(nodes),
                Ok(_) => default_nodes(&config.host, config.port),
                Err(error) => {
                    tracing::warn!(%error, "Invalid MULTICHAIN_NETWORK_NODES_JSON; using local node defaults");
                    default_nodes(&config.host, config.port)
                }
            }
        }
        _ => default_nodes(&config.host, config.port),
    }
}

/// Keeps the first node of every id so that a duplicated id cannot shadow a node.
fn unique_nodes(nodes: Vec<NetworkNode>) -> Vec<NetworkNode> {
    let mut seen = HashMap::new();
    let mut unique = Vec::with_capacity(nodes.len());

    for node in nodes {
        if node.id.trim().is_empty() {
            tracing::warn!("Ignoring a network node without an id");
            continue;
        }
        if seen.insert(node.id.clone(), ()).is_some() {
            tracing::warn!(node = node.id, "Ignoring a duplicated network node id");
            continue;
        }
        unique.push(node);
    }

    if unique.is_empty() {
        tracing::warn!("MULTICHAIN_NETWORK_NODES_JSON holds no usable node");
    }

    unique
}

/// Without a configured topology the deployment runs a single node.
fn default_nodes(host: &str, port: u16) -> Vec<NetworkNode> {
    vec![NetworkNode {
        id: "local".to_owned(),
        name: "Local Node".to_owned(),
        role: "Node".to_owned(),
        ip: host.to_owned(),
        private_ip: host.to_owned(),
        p2p_port: 6835,
        rpc_port: port,
    }]
}

fn ip_map(nodes: &[NetworkNode]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for node in nodes {
        map.insert(node.ip.clone(), node.id.clone());
        map.insert(node.private_ip.clone(), node.id.clone());
    }
    map
}

fn build_connections(nodes: &[NetworkNode], statuses: &HashMap<String, NodeStatus>) -> Vec<Value> {
    let mut best = HashMap::new();
    for node in nodes {
        let Some(status) = statuses.get(&node.id) else {
            continue;
        };
        for peer in &status.peers {
            let key = pair_key(&node.id, &peer.id);
            let replace = best
                .get(&key)
                .is_none_or(|current: &Peer| peer.ping_time > current.ping_time);
            if replace {
                best.insert(
                    key,
                    Peer {
                        id: peer.id.clone(),
                        bytes_sent: peer.bytes_sent,
                        bytes_recv: peer.bytes_recv,
                        ping_time: peer.ping_time,
                        connected_since: peer.connected_since,
                        subver: peer.subver.clone(),
                    },
                );
            }
        }
    }

    let mut connections = Vec::new();
    for (index, from) in nodes.iter().enumerate() {
        for to in nodes.iter().skip(index + 1) {
            let key = pair_key(&from.id, &to.id);
            if let Some(peer) = best.get(&key) {
                connections.push(json!({
                    "id": key,
                    "from": from.id,
                    "to": to.id,
                    "status": "active",
                    "bytes_sent": peer.bytes_sent,
                    "bytes_recv": peer.bytes_recv,
                    "ping_time": peer.ping_time,
                    "connected_since": peer.connected_since,
                    "subver": peer.subver,
                }));
            } else {
                connections.push(json!({
                    "id": key,
                    "from": from.id,
                    "to": to.id,
                    "status": "inactive",
                    "bytes_sent": 0,
                    "bytes_recv": 0,
                    "ping_time": 0,
                    "connected_since": 0,
                    "subver": "Unknown",
                }));
            }
        }
    }

    connections
}

fn pair_key(left: &str, right: &str) -> String {
    if left < right {
        format!("{left}-{right}")
    } else {
        format!("{right}-{left}")
    }
}

fn mask_ip(ip: &str) -> String {
    let parts = ip.split('.').collect::<Vec<_>>();
    if parts.len() == 4 {
        format!("{}.xxx.xxx.xxx", parts[0])
    } else {
        "***".to_owned()
    }
}

fn display_value(value: &Value, fallback: &str) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Number(value) => value.to_string(),
        _ => fallback.to_owned(),
    }
}

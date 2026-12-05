use std::collections::{BTreeMap, HashMap, HashSet};

use laravel::time::{Dates, Timestamp, civil::Date};
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::services::MultiChainConfig;
use crate::services::{blockchain_network, multichain::MultiChain};

const STREAMS: &[&str] = &[
    "procurement.metadata",
    "procurement.status",
    "procurement.documents",
    "procurement.corrections",
    "procurement.metadata.corrections",
    "procurement.archive",
    "procurement.events",
    "File.metadata",
];
const ITEMS_PER_STREAM: u64 = 5_000;
const ENTRIES_PER_PAGE: usize = 50;

#[laravel::query]
pub struct LedgerFilters {
    pr_number: Option<String>,
    stream: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    search: Option<String>,
    node: Option<String>,
    page: Option<i64>,
}

#[derive(Clone, Serialize)]
struct LedgerEntry {
    timestamp: String,
    formatted_timestamp: String,
    stream: String,
    stream_display: String,
    key: String,
    pr_number: String,
    action: String,
    summary: String,
    actor_address: String,
    txid: String,
    raw_json: Value,
    procurement_title: Option<String>,
    old_values: Value,
    new_values: Value,
    original_txid: Option<String>,
    sortable_timestamp: i64,
}

pub async fn page(
    multichain: &MultiChain,
    config: &MultiChainConfig,
    filters: LedgerFilters,
    route_node: &str,
) -> Value {
    let mut nodes = blockchain_network::configured_nodes(config.network_nodes_json.as_deref());
    if config
        .network_nodes_json
        .as_deref()
        .is_none_or(|nodes| nodes.trim().is_empty())
    {
        for node in &mut nodes {
            node.ip.clone_from(&config.host);
            node.private_ip.clone_from(&config.host);
            node.rpc_port = config.port;
        }
    }
    let requested_node = filters.node.as_deref().filter(|node| !node.trim().is_empty());
    let selected_node = requested_node.unwrap_or(route_node);
    let selected_node = if selected_node == "all" || nodes.iter().any(|node| node.id == selected_node) {
        selected_node.to_owned()
    } else {
        route_node.to_owned()
    };
    let (mut entries, purge_state, purge_states, mut error) = if selected_node == "all" {
        let (entries, purge_states, error) = fetch_all_nodes(multichain, &nodes).await;
        (entries, None, purge_states, error)
    } else if let Some(node) = nodes.iter().find(|node| node.id == selected_node) {
        let purge_states = load_purge_states(multichain, &nodes).await;
        let purge_state = purge_states.get(&node.id).cloned().unwrap_or_else(default_purge_state);
        let (entries, _, error) = fetch_node(multichain, node, purge_state.clone()).await;
        (entries, Some(purge_state), purge_states, error)
    } else {
        let (entries, missing_streams) = fetch_stream_entries(multichain).await;
        let error = (missing_streams.len() == STREAMS.len())
            .then(|| "Failed to load the shared ledger. The blockchain node may be unavailable.".to_owned());
        (entries, None, HashMap::new(), error)
    };

    if entries.is_empty() && selected_node == "all" {
        let (fallback_entries, missing_streams) = fetch_stream_entries(multichain).await;
        if !fallback_entries.is_empty() {
            entries = fallback_entries;
        } else if error.is_none() && missing_streams.len() == STREAMS.len() {
            error = Some("Failed to load the shared ledger. The blockchain node may be unavailable.".to_owned());
        }
    }

    filter_entries(&mut entries, &filters);
    entries.sort_by(|left, right| {
        right
            .sortable_timestamp
            .cmp(&left.sortable_timestamp)
            .then_with(|| right.txid.cmp(&left.txid))
    });

    let total = entries.len();
    let page = filters.page.unwrap_or(1).clamp(1, 100_000) as usize;
    let start = page.saturating_sub(1).saturating_mul(ENTRIES_PER_PAGE);
    let page_entries = entries
        .iter()
        .skip(start)
        .take(ENTRIES_PER_PAGE)
        .map(|entry| {
            json!({
                "timestamp": entry.timestamp,
                "formatted_timestamp": entry.formatted_timestamp,
                "stream": entry.stream,
                "stream_display": entry.stream_display,
                "key": entry.key,
                "pr_number": entry.pr_number,
                "action": entry.action,
                "summary": entry.summary,
                "actor_address": entry.actor_address,
                "txid": entry.txid,
                "raw_json": entry.raw_json,
                "procurement_title": entry.procurement_title,
                "old_values": entry.old_values,
                "new_values": entry.new_values,
                "original_txid": entry.original_txid,
            })
        })
        .collect::<Vec<_>>();
    let last_page = total.div_ceil(ENTRIES_PER_PAGE).max(1);
    let available_streams = entries
        .iter()
        .map(|entry| (entry.stream.clone(), stream_display_name(&entry.stream)))
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .map(|(value, label)| json!({ "value": value, "label": label }))
        .collect::<Vec<_>>();
    let mut stream_totals = BTreeMap::<String, usize>::new();
    for entry in &entries {
        *stream_totals.entry(entry.stream.clone()).or_default() += 1;
    }
    let available_nodes = nodes
        .iter()
        .map(|node| {
            json!({
                "id": node.id,
                "name": node.name,
                "role": node.role,
                "is_purged": purge_states.get(&node.id).is_some_and(|state| state["is_purged"] == true),
            })
        })
        .collect::<Vec<_>>();
    let filters_prop = json!({
        "pr_number": filters.pr_number,
        "stream": filters.stream,
        "date_from": filters.date_from,
        "date_to": filters.date_to,
        "search": filters.search,
        "node": selected_node,
        "page": page,
    });

    let mut props = json!({
        "entries": page_entries,
        "pagination": {
            "current_page": page,
            "last_page": last_page,
            "per_page": ENTRIES_PER_PAGE,
            "total": total,
        },
        "available_streams": available_streams,
        "available_nodes": available_nodes,
        "stream_totals": stream_totals,
        "selected_node": selected_node,
        "node_purge_state": purge_state,
        "filters": filters_prop,
    });
    if let Some(error) = error {
        props["error"] = json!(error);
    }
    props
}

async fn fetch_all_nodes(
    primary: &MultiChain,
    nodes: &[blockchain_network::NetworkNode],
) -> (Vec<LedgerEntry>, HashMap<String, Value>, Option<String>) {
    let mut entries = Vec::new();
    let mut seen = HashSet::new();
    let purge_states = load_purge_states(primary, nodes).await;
    let mut failed_nodes = 0;

    for node in nodes {
        if purge_states
            .get(&node.id)
            .is_some_and(|state| state["is_purged"] == true)
        {
            continue;
        }

        let client = primary.at_node(&node.private_ip, node.rpc_port);
        if let Err(error) = client.get_info().await {
            tracing::warn!(%error, node = node.id, "Skipping unreachable node in shared ledger");
            failed_nodes += 1;
            continue;
        }

        let (node_entries, _) = fetch_stream_entries(&client).await;
        for entry in node_entries {
            if seen.insert(entry.txid.clone()) {
                entries.push(entry);
            }
        }
    }

    let error = (failed_nodes == nodes.len() && entries.is_empty())
        .then(|| "Failed to load the shared ledger. Blockchain nodes may be unavailable.".to_owned());
    (entries, purge_states, error)
}

async fn load_purge_states(primary: &MultiChain, nodes: &[blockchain_network::NetworkNode]) -> HashMap<String, Value> {
    let mut states = HashMap::new();
    for node in nodes {
        states.insert(node.id.clone(), check_purge_state(primary, &node.id).await);
    }
    states
}

async fn fetch_node(
    primary: &MultiChain,
    node: &blockchain_network::NetworkNode,
    purge_state: Value,
) -> (Vec<LedgerEntry>, Value, Option<String>) {
    if purge_state["is_purged"] == true {
        return (Vec::new(), purge_state, None);
    }

    let client = primary.at_node(&node.private_ip, node.rpc_port);
    if let Err(error) = client.get_info().await {
        tracing::warn!(%error, node = node.id, "Shared ledger node is unreachable");
        let mut state = default_purge_state();
        state["connection_error"] = json!(true);
        state["connection_error_message"] = json!(format!("Node '{}' is unreachable.", node.id));
        return (
            Vec::new(),
            state,
            Some(
                "Failed to load the shared ledger. The blockchain node may be unavailable. Please try again."
                    .to_owned(),
            ),
        );
    }

    let (entries, missing_streams) = fetch_stream_entries(&client).await;
    let mut state = default_purge_state();
    state["unsubscribed_streams"] = json!(missing_streams);
    state["partially_purged"] = json!(!missing_streams.is_empty() && missing_streams.len() < STREAMS.len());
    (entries, state, None)
}

async fn fetch_stream_entries(multichain: &MultiChain) -> (Vec<LedgerEntry>, Vec<String>) {
    let mut entries = Vec::new();
    let mut missing_streams = Vec::new();

    for stream in STREAMS {
        match multichain.list_stream_items(stream, true, ITEMS_PER_STREAM, 0).await {
            Ok(items) => {
                for item in items {
                    if let Some(entry) = build_entry(stream, &item) {
                        entries.push(entry);
                    }
                }
            }
            Err(error) => {
                tracing::debug!(%error, stream, "Could not read stream for shared ledger");
                missing_streams.push((*stream).to_owned());
            }
        }
    }

    (entries, missing_streams)
}

pub async fn is_node_purged(primary: &MultiChain, node_id: &str) -> bool {
    check_purge_state(primary, node_id).await["is_purged"] == true
}

async fn check_purge_state(primary: &MultiChain, node_id: &str) -> Value {
    let purge_key = format!("node_{node_id}_full_purge");
    let resync_key = format!("node_{node_id}_resync");
    let purge_items = primary
        .list_stream_key_items_from("File.metadata", &purge_key, false, 1, -1, false)
        .await
        .unwrap_or_default();
    let Some(purge) = purge_items.first() else {
        return default_purge_state();
    };

    let resync_items = primary
        .list_stream_key_items_from("File.metadata", &resync_key, false, 1, -1, false)
        .await
        .unwrap_or_default();
    let purge_block = blocktime(purge);
    let resync_block = resync_items.first().map_or(0, blocktime);
    if purge_block <= resync_block {
        return default_purge_state();
    }

    let data = item_data(purge).unwrap_or(Value::Null);
    json!({
        "is_purged": true,
        "was_explicitly_purged": true,
        "partially_purged": false,
        "unsubscribed_streams": [],
        "purge_reason": data["reason"].as_str().unwrap_or("Node data physically deleted (SSM purge)"),
        "purge_timestamp": purge_block,
        "connection_error": false,
        "connection_error_message": null,
    })
}

fn default_purge_state() -> Value {
    json!({
        "is_purged": false,
        "was_explicitly_purged": false,
        "partially_purged": false,
        "unsubscribed_streams": [],
        "purge_reason": null,
        "purge_timestamp": null,
        "connection_error": false,
        "connection_error_message": null,
    })
}

fn filter_entries(entries: &mut Vec<LedgerEntry>, filters: &LedgerFilters) {
    if let Some(search) = filters.pr_number.as_deref().filter(|value| !value.is_empty()) {
        let search = search.to_lowercase();
        entries.retain(|entry| entry.pr_number.to_lowercase().contains(&search));
    }
    if let Some(stream) = filters
        .stream
        .as_deref()
        .filter(|value| !value.is_empty() && *value != "all")
    {
        entries.retain(|entry| entry.stream == stream);
    }
    if let Some(start) = filters.date_from.as_deref().and_then(|date| date_boundary(date, false)) {
        entries.retain(|entry| entry.sortable_timestamp >= start);
    }
    if let Some(end) = filters.date_to.as_deref().and_then(|date| date_boundary(date, true)) {
        entries.retain(|entry| entry.sortable_timestamp <= end);
    }
    if let Some(search) = filters.search.as_deref().filter(|value| !value.is_empty()) {
        let search = search.to_lowercase();
        entries.retain(|entry| {
            entry.pr_number.to_lowercase().contains(&search)
                || entry.summary.to_lowercase().contains(&search)
                || entry.action.to_lowercase().contains(&search)
                || entry.txid.to_lowercase().contains(&search)
        });
    }
}

fn build_entry(stream: &str, item: &Value) -> Option<LedgerEntry> {
    let data = item_data(item)?;
    let txid = text(item, "txid").unwrap_or_default();
    let key = item["keys"]
        .as_array()?
        .first()
        .and_then(scalar_text)
        .unwrap_or_default();
    let is_full_purge = key.starts_with("node_") && key.ends_with("_full_purge");
    let is_resync = key.starts_with("node_") && key.ends_with("_resync");
    let is_file_purge = key.ends_with("_node_purge") && !is_full_purge;

    let (pr_number, procurement_title, action, actor_address, old_values, new_values, original_txid, summary) =
        if is_full_purge {
            let name = text(&data, "node_name")
                .or_else(|| text(&data, "node_id"))
                .unwrap_or_else(|| key.clone());
            let reason = text(&data, "reason").unwrap_or_default();
            let items_purged = data["items_purged"].as_u64().unwrap_or_default();
            let summary = format!(
                "Node {name} purged — {items_purged} items removed{}",
                if reason.is_empty() {
                    String::new()
                } else {
                    format!(": {reason}")
                },
            );
            (
                "system".to_owned(),
                None,
                "node_purged".to_owned(),
                text(&data, "performed_by").unwrap_or_default(),
                json!({}),
                json!({
                    "node_id": text(&data, "node_id").unwrap_or_else(|| key.clone()),
                    "node_name": name,
                    "items_purged": items_purged,
                    "method": text(&data, "method").unwrap_or_else(|| "ssm_physical_delete".to_owned()),
                    "reason": reason,
                    "performed_by": text(&data, "performed_by").unwrap_or_default(),
                    "purged_at": text(&data, "purged_at").unwrap_or_default(),
                }),
                None,
                summary,
            )
        } else if is_file_purge {
            let file_key = text(&data, "file_key").unwrap_or_else(|| key.clone());
            let pr_number = file_key.split_once('/').map_or("system", |(pr_number, _)| pr_number);
            let node_name = text(&data, "node_name")
                .or_else(|| text(&data, "node_id"))
                .unwrap_or_else(|| "unknown".to_owned());
            let reason = text(&data, "reason").unwrap_or_default();
            let summary = format!(
                "File {file_key} purged from node {node_name}{}",
                if reason.is_empty() {
                    String::new()
                } else {
                    format!(": {reason}")
                },
            );
            (
                pr_number.to_owned(),
                None,
                "file_node_purged".to_owned(),
                text(&data, "performed_by").unwrap_or_default(),
                json!({}),
                json!({
                    "file_key": file_key,
                    "node_id": text(&data, "node_id").unwrap_or_default(),
                    "node_name": node_name,
                    "items_purged": data["items_purged"].as_u64().unwrap_or_default(),
                    "method": text(&data, "method").unwrap_or_else(|| "ssm_physical_delete".to_owned()),
                    "reason": reason,
                    "performed_by": text(&data, "performed_by").unwrap_or_default(),
                    "purged_at": text(&data, "purged_at").unwrap_or_default(),
                }),
                None,
                summary,
            )
        } else if is_resync {
            let name = text(&data, "node_name")
                .or_else(|| text(&data, "node_id"))
                .unwrap_or_else(|| key.clone());
            let items_resynced = data["items_resynced"].as_u64().unwrap_or_default();
            let reason = text(&data, "reason").unwrap_or_default();
            let summary = format!(
                "Node {name} resynced — {items_resynced} items restored from peers{}",
                if reason.is_empty() {
                    String::new()
                } else {
                    format!(": {reason}")
                },
            );
            (
                "system".to_owned(),
                None,
                "node_resynced".to_owned(),
                text(&data, "performed_by").unwrap_or_default(),
                json!({}),
                json!({
                    "node_id": text(&data, "node_id").unwrap_or_else(|| key.clone()),
                    "node_name": name,
                    "items_resynced": items_resynced,
                    "method": text(&data, "method").unwrap_or_else(|| "ssm_subscribe_all".to_owned()),
                    "reason": reason,
                    "performed_by": text(&data, "performed_by").unwrap_or_default(),
                    "resynced_at": text(&data, "resynced_at").unwrap_or_default(),
                }),
                None,
                summary,
            )
        } else {
            let action = ["event_type", "current_status", "correction_type", "action"]
                .iter()
                .find_map(|field| text(&data, field))
                .unwrap_or_else(|| "published".to_owned());
            let actor = ["user_address", "uploaded_by", "archived_by", "corrected_by"]
                .iter()
                .find_map(|field| text(&data, field))
                .unwrap_or_default();
            let old = data
                .pointer("/metadata/old_values")
                .or_else(|| data.get("old_values"))
                .cloned()
                .unwrap_or_else(|| json!({}));
            let new = data
                .pointer("/metadata/new_values")
                .or_else(|| data.get("new_values"))
                .cloned()
                .unwrap_or_else(|| json!({}));
            let original_txid =
                text(&data, "original_txid").or_else(|| data.pointer("/metadata/original_txid").and_then(scalar_text));
            let summary = build_summary(stream, &data, &key);
            (
                text(&data, "pr_number").unwrap_or_else(|| key.clone()),
                text(&data, "procurement_title").or_else(|| text(&data, "title")),
                action,
                actor,
                old,
                new,
                original_txid,
                summary,
            )
        };
    let timestamp = resolve_timestamp(item, &data).unwrap_or_else(|| laravel::now().timestamp());
    let formatted_timestamp = timestamp
        .in_tz("Asia/Manila")
        .map(|time| time.format("%b %-d, %Y, %-I:%M %p").to_string())
        .unwrap_or_else(|_| timestamp.to_string());
    let timestamp_string = timestamp.to_string();
    let sortable_timestamp = timestamp.as_second();

    Some(LedgerEntry {
        timestamp: timestamp_string,
        formatted_timestamp,
        stream: stream.to_owned(),
        stream_display: stream_display_name(stream),
        key,
        pr_number,
        action,
        summary,
        actor_address,
        txid,
        raw_json: data,
        procurement_title,
        old_values,
        new_values,
        original_txid,
        sortable_timestamp,
    })
}

fn build_summary(stream: &str, data: &Value, key: &str) -> String {
    match stream {
        "procurement.events" => text(data, "details").unwrap_or_else(|| match text(data, "event_type").as_deref() {
            Some("document_upload") => "Document uploaded to procurement".to_owned(),
            Some("phase_transition" | "stage_transition") => "Stage transition occurred".to_owned(),
            Some("stage_completed") => "Stage marked as complete".to_owned(),
            Some("stage_skipped") => "Stage skipped".to_owned(),
            Some("stage_repeated") => "Stage repeated".to_owned(),
            Some("procurement_completed") => "Procurement completed".to_owned(),
            _ => "Event recorded".to_owned(),
        }),
        "procurement.status" => format!(
            "Status: {} -> {}",
            text(data, "previous_status").unwrap_or_else(|| "none".to_owned()),
            text(data, "current_status").unwrap_or_else(|| "unknown".to_owned()),
        ),
        "procurement.metadata" => format!(
            "Procurement {}",
            if text(data, "status").as_deref().unwrap_or("created") == "created" {
                "created"
            } else {
                "updated"
            },
        ),
        "procurement.documents" => format!(
            "Document: {} ({})",
            text(data, "file_name")
                .or_else(|| text(data, "document_type"))
                .unwrap_or_else(|| "unknown".to_owned()),
            text(data, "document_type").unwrap_or_else(|| "unknown".to_owned()),
        ),
        "procurement.corrections" | "procurement.metadata.corrections" => format!(
            "Correction: {} - {}",
            text(data, "correction_type")
                .or_else(|| text(data, "action"))
                .unwrap_or_else(|| "amendment".to_owned()),
            text(data, "reason").unwrap_or_else(|| "No reason provided".to_owned()),
        ),
        "procurement.archive" => format!(
            "Procurement {}",
            if data["archived"] == true {
                "archived"
            } else {
                "restored"
            }
        ),
        "File.metadata" => format!(
            "File stored: {} — {} ({})",
            text(data, "pr_number").unwrap_or_else(|| key.to_owned()),
            text(data, "file_name")
                .or_else(|| text(data, "document_type"))
                .unwrap_or_else(|| "document".to_owned()),
            text(data, "document_type").unwrap_or_else(|| "unknown".to_owned()),
        ),
        _ => text(data, "details").unwrap_or_else(|| data.to_string()),
    }
}

fn stream_display_name(stream: &str) -> String {
    match stream {
        "procurement.metadata" => "Metadata",
        "procurement.status" => "Status",
        "procurement.documents" => "Documents",
        "procurement.corrections" => "Document Corrections",
        "procurement.metadata.corrections" => "Metadata Corrections",
        "procurement.archive" => "Archive",
        "procurement.events" => "Events",
        "File.data" => "File Data",
        "File.metadata" => "File Metadata",
        "File.chunks" => "File Chunks",
        _ => stream,
    }
    .to_owned()
}

fn resolve_timestamp(item: &Value, data: &Value) -> Option<Timestamp> {
    if let Some(seconds) = item["blocktime"]
        .as_i64()
        .or_else(|| item["blocktime"].as_u64().map(|value| value as i64))
    {
        return Timestamp::new(seconds, 0).ok();
    }

    [
        "timestamp",
        "purged_at",
        "resynced_at",
        "stored_at",
        "deleted_at",
        "restored_at",
        "archived_at",
        "created_at",
    ]
    .iter()
    .find_map(|key| text(data, key).and_then(|value| value.parse::<Timestamp>().ok()))
}

fn date_boundary(value: &str, end: bool) -> Option<i64> {
    let date = value.parse::<Date>().ok()?;
    let timestamp = if end {
        date.at(23, 59, 59, 0).in_tz("UTC").ok()?.timestamp()
    } else {
        date.at(0, 0, 0, 0).in_tz("UTC").ok()?.timestamp()
    };
    Some(timestamp.as_second())
}

fn item_data(item: &Value) -> Option<Value> {
    let value = item.pointer("/data/json").or_else(|| item.get("data"))?;
    match value {
        Value::Object(_) => Some(value.clone()),
        Value::String(value) => serde_json::from_str(value).ok(),
        _ => None,
    }
}

fn text(data: &Value, key: &str) -> Option<String> {
    data.get(key).and_then(scalar_text)
}

fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(value) if !value.is_empty() => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

fn blocktime(item: &Value) -> i64 {
    item["blocktime"]
        .as_i64()
        .or_else(|| item["blocktime"].as_u64().map(|value| value as i64))
        .unwrap_or_default()
}

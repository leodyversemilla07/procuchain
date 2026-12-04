use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::config::services::MultiChainConfig;
use crate::services::{blockchain_network, multichain::MultiChain, shared_ledger};

/// The streams every peer node is expected to be subscribed to.
pub const STREAMS: &[&str] = &[
    "procurement.metadata",
    "procurement.status",
    "procurement.documents",
    "procurement.events",
    "procurement.corrections",
    "procurement.archive",
    "procurement.metadata.corrections",
    "File.metadata",
    "File.data",
    "File.chunks",
    "user.registrations",
    "integrity.violations",
    "audit.trail",
    "document.access",
    "config.workflows",
    "config.stage_docs",
    "user.login_sessions",
];

/// Check peer node stream subscriptions and optionally re-subscribe dropped streams.
#[command("multichain:node-health")]
pub async fn health(
    console: &mut Console,
    multichain: Inject<MultiChain>,
    config: Section<MultiChainConfig>,
    #[arg(long)] fix: bool,
    #[arg(long)] notify: bool,
) -> laravel::Result<u8> {
    let nodes = blockchain_network::configured_nodes(config.network_nodes_json.as_deref());
    if nodes.is_empty() {
        console.line("No peer nodes configured");
        return Ok(0);
    }

    let mut healthy = 0;
    let mut repaired = 0;
    let mut unhealthy = 0;
    let mut skipped_purged = 0;

    for node in &nodes {
        let client = multichain.at_node(&node.private_ip, node.rpc_port);
        if client.get_info().await.is_err() {
            unhealthy += 1;
            if notify {
                tracing::warn!(
                    node = %node.name,
                    host = %node.private_ip,
                    "MultichainNodeHealth: node unreachable"
                );
            }
            continue;
        }

        let mut unsubscribed = Vec::new();
        for stream in STREAMS {
            if client.list_stream_items(stream, false, 1, 0).await.is_err() {
                unsubscribed.push(*stream);
            }
        }
        if unsubscribed.is_empty() {
            healthy += 1;
            continue;
        }

        if !node.id.is_empty() && shared_ledger::is_node_purged(&multichain, &node.id).await {
            skipped_purged += 1;
            console.line(format!(" {} -- intentionally purged, skipping auto-repair", node.name));
            if notify {
                tracing::info!(
                    node = %node.name,
                    missing_streams = unsubscribed.len(),
                    "MultichainNodeHealth: node is intentionally purged, skipping auto-subscribe"
                );
            }
            continue;
        }

        if fix {
            let mut subscribed = 0;
            for stream in &unsubscribed {
                if client.subscribe(stream).await.is_ok() {
                    subscribed += 1;
                }
            }

            if subscribed == unsubscribed.len() {
                repaired += 1;
                tracing::info!(
                    node = %node.name,
                    streams = subscribed,
                    "MultichainNodeHealth: node auto-repaired"
                );
            } else {
                unhealthy += 1;
                tracing::warn!(
                    node = %node.name,
                    subscribed,
                    missing = unsubscribed.len(),
                    "MultichainNodeHealth: partial repair"
                );
            }
        } else {
            unhealthy += 1;
            if notify {
                tracing::warn!(
                    node = %node.name,
                    missing_streams = ?unsubscribed,
                    "MultichainNodeHealth: node is missing stream subscriptions; run with --fix"
                );
            }
        }
    }

    let mut summary = format!("Health check complete: {healthy} healthy, {repaired} repaired, {unhealthy} unhealthy");
    if skipped_purged > 0 {
        summary.push_str(&format!(", {skipped_purged} purged (skipped)"));
    }
    console.success(summary);

    Ok(if unhealthy > 0 && !fix { 1 } else { 0 })
}

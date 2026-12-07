use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::services::{multichain::MultiChain, streams};

/// The smart filters that validate stream items, with the stream each one guards.
const STREAM_FILTERS: &[(&str, &str, &str)] = &[
    (
        "sf_metadata_validation",
        "stream_metadata_validation.js",
        "procurement.metadata",
    ),
    (
        "sf_document_validation",
        "stream_document_validation.js",
        "procurement.documents",
    ),
    (
        "sf_status_validation",
        "stream_status_validation.js",
        "procurement.status",
    ),
    (
        "sf_FILE_METADATA_validation",
        "stream_file_metadata_validation.js",
        streams::FILE_METADATA,
    ),
    (
        "sf_event_validation",
        "stream_event_validation.js",
        "procurement.events",
    ),
    (
        "sf_corrections_validation",
        "corrections_filter_v1_standalone.js",
        "procurement.corrections",
    ),
    (
        "sf_proc_corr_validation",
        "stream_procurement_corrections_validation.js",
        "procurement.metadata.corrections",
    ),
    (
        "sf_archive_validation",
        "stream_archive_validation.js",
        "procurement.archive",
    ),
    (
        "sf_FILE_DATA_validation",
        "stream_file_data_validation.js",
        streams::FILE_DATA,
    ),
    (
        "sf_FILE_CHUNKS_validation",
        "stream_file_chunks_validation.js",
        streams::FILE_CHUNKS,
    ),
];

/// The smart filters that validate transactions before they are accepted.
const TX_FILTERS: &[(&str, &str)] = &[("tf_procurement_validation", "tx_procurement_validation.js")];

/// Deploy and manage the MultiChain smart filters that guard the procurement streams.
#[command("smartcontract:setup")]
pub async fn setup(
    console: &mut Console,
    multichain: Inject<MultiChain>,
    /// Only report which filters are deployed.
    #[arg(long)]
    check: bool,
    /// Activate the deployed filters.
    #[arg(long)]
    activate: bool,
    /// Deactivate every deployed filter.
    #[arg(long)]
    deactivate: bool,
) -> laravel::Result<()> {
    let info = multichain.get_info().await?;
    let chain = info
        .get("chainname")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown");
    let blocks = info
        .get("blocks")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or_default();
    console.info(format!("Connected to: {chain} (block: {blocks})"));
    console.new_line();

    if check {
        return report_status(console, &multichain).await;
    }

    if activate || deactivate {
        return toggle_filters(console, &multichain, activate).await;
    }

    deploy_filters(console, &multichain).await
}

/// Report which filters the node holds.
async fn report_status(console: &mut Console, multichain: &MultiChain) -> laravel::Result<()> {
    console.info("Stream Filters:");

    let stream_filters = multichain.list_stream_filters().await?;
    if stream_filters.is_empty() {
        console.warn("  No stream filters deployed");
    } else {
        for filter in stream_filters {
            console.line(format!(
                "  {} {}",
                status(&filter),
                filter_name(&filter).unwrap_or("unknown")
            ));
        }
    }

    console.new_line();
    console.info("Transaction Filters:");

    let tx_filters = multichain.list_tx_filters().await?;
    if tx_filters.is_empty() {
        console.warn("  No transaction filters deployed");
    } else {
        for filter in tx_filters {
            console.line(format!(
                "  {} {}",
                status(&filter),
                filter_name(&filter).unwrap_or("unknown")
            ));
        }
    }

    Ok(())
}

/// Deploy every filter the application ships with.
async fn deploy_filters(console: &mut Console, multichain: &MultiChain) -> laravel::Result<()> {
    console.info("Deploying smart contracts...");
    console.new_line();

    console.info("Stream Filters:");
    for (name, file, _) in STREAM_FILTERS {
        deploy(console, multichain, "streamfilter", name, file).await?;
    }

    console.new_line();
    console.info("Transaction Filters:");
    for (name, file) in TX_FILTERS {
        deploy(console, multichain, "txfilter", name, file).await?;
    }

    console.new_line();
    console.line("Run with --activate to enable filters");

    Ok(())
}

/// Deploy a single filter from its source file.
async fn deploy(
    console: &mut Console,
    multichain: &MultiChain,
    kind: &str,
    name: &str,
    file: &str,
) -> laravel::Result<()> {
    let path = laravel::config().app.resource_path("blockchain/filters").join(file);

    let code = match tokio::fs::read_to_string(&path).await {
        Ok(code) => code,
        Err(error) => {
            console.warn(format!("  [FAIL] {name}: {error}"));
            return Ok(());
        }
    };

    match multichain.create_filter(kind, name, &code).await {
        Ok(()) => console.info(format!("  [OK] {name}: deployed")),
        Err(error) => console.error(format!("  [FAIL] {name}: {error}")),
    }

    Ok(())
}

/// Activate or deactivate every deployed filter.
async fn toggle_filters(console: &mut Console, multichain: &MultiChain, activate: bool) -> laravel::Result<()> {
    console.info(if activate {
        "Activating filters..."
    } else {
        "Deactivating filters..."
    });

    let addresses = multichain.get_addresses().await?;
    let Some(admin) = addresses.first().and_then(|address| address.as_str()) else {
        console.error("No admin address available");
        return Ok(());
    };

    console.new_line();
    console.info("Stream Filters:");
    for filter in multichain.list_stream_filters().await? {
        let Some(name) = filter_name(&filter) else {
            continue;
        };
        let Some((_, _, stream)) = STREAM_FILTERS.iter().find(|(filter_name, _, _)| *filter_name == name) else {
            continue;
        };

        match multichain.approve_filter(admin, name, activate, Some(stream)).await {
            Ok(()) => console.info(format!("  {} {name}", if activate { "[OK]" } else { "" })),
            Err(error) => console.warn(format!("  [WARN] {name}: {error}")),
        }
    }

    console.new_line();
    console.info("Transaction Filters:");
    for filter in multichain.list_tx_filters().await? {
        let Some(name) = filter_name(&filter) else {
            continue;
        };

        match multichain.approve_filter(admin, name, activate, None).await {
            Ok(()) => console.info(format!("  {} {name}", if activate { "[OK]" } else { "" })),
            Err(error) => console.warn(format!("  [WARN] {name}: {error}")),
        }
    }

    Ok(())
}

/// The name a filter was deployed under.
fn filter_name(filter: &serde_json::Value) -> Option<&str> {
    filter.get("name").and_then(serde_json::Value::as_str)
}

/// Whether the node compiled the filter.
fn status(filter: &serde_json::Value) -> &'static str {
    if filter
        .get("compiled")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
    {
        "[OK]"
    } else {
        ""
    }
}

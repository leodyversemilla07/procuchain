use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use app::models::User;
use laravel::http::client::{self, Request};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_permission::PermissionRegistrar;

fn multichain_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("MULTICHAIN_RPC_HOST", "127.0.0.1"),
            ("MULTICHAIN_RPC_PORT", "4786"),
            ("MULTICHAIN_RPC_USERNAME", "test-user"),
            ("MULTICHAIN_RPC_PASSWORD", "test-password"),
            ("MULTICHAIN_CHAIN_NAME", "testchain"),
        ])
        .create()
}

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned()),
    })
    .await?;
    Ok(user)
}

#[laravel::test(app = multichain_app)]
async fn guests_and_non_admins_cannot_open_the_blockchain_explorer(app: Application) -> laravel::Result<()> {
    app.get("/admin/blockchain-explorer").await.assert_redirect_to("/login");

    let user = User::factory().create().await?;
    app.get("/admin/blockchain-explorer")
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/admin/blockchain-explorer/block?block=12")
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test(app = multichain_app)]
async fn administrators_can_view_live_chain_summary_and_recent_blocks(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let http = client::fake().with("127.0.0.1:4786/", |request: &Request| {
        let result = match request.data()["method"].as_str().unwrap_or_default() {
            "getinfo" => json!({
                "chainname": "testchain",
                "protocol": "20002",
                "version": 32000,
                "nodeaddress": "test-node-address",
                "blocks": 25,
            }),
            "getblockchaininfo" => json!({ "blocks": 25, "difficulty": 0.125 }),
            "getnetworkinfo" => json!({ "connections": 3 }),
            "getpeerinfo" => json!([{
                "id": 7,
                "addr": "192.0.2.7:4777",
                "subver": "MultiChain test node",
                "bytesrecv": 64,
                "bytessent": 32,
            }]),
            "liststreams" => json!([
                { "name": "root" },
                {
                    "name": "procurement.status",
                    "createtxid": "stream-create-txid",
                    "items": 12,
                    "confirmed": 12,
                    "keys": 3,
                    "publishers": 1,
                    "subscribed": true,
                    "synchronized": true,
                },
                { "name": "File.data", "items": 2 },
                { "name": "File.metadata" },
                { "name": "File.chunks" },
                { "name": "External.Stream" },
            ]),
            "listaddresses" => json!(["test-address"]),
            "getblock" => {
                let height = request.data()["params"][0].as_u64().unwrap_or_default();
                json!({
                    "height": height,
                    "hash": format!("block-{height}"),
                    "time": 1_730_000_000,
                    "miner": "test-miner",
                    "tx": ["txid-1"],
                    "size": 512,
                })
            }
            method => panic!("Unexpected RPC method: {method}"),
        };

        json!({ "result": result, "error": null })
    });

    app.get("/admin/blockchain-explorer")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/blockchain-explorer")
        .equals("snapshot.overview.chain", "testchain")
        .equals("snapshot.overview.blocks", 25)
        .equals("snapshot.overview.connections", 3)
        .equals("snapshot.latestBlocks.0.height", 25)
        .equals("snapshot.latestBlocks.0.tx_count", 1)
        .equals("snapshot.streams.0.name", "procurement.status")
        .equals("snapshot.streams.1.name", "file.data")
        .equals("snapshot.streams.1.items", 2)
        .equals("snapshot.streams.2.name", "file.metadata")
        .equals("snapshot.streams.3.name", "file.chunks")
        .equals("snapshot.streams.4.name", "External.Stream")
        .satisfies("streamNames", |names: serde_json::Value| {
            names["file.chunks"] == "File Chunks"
        })
        .equals("snapshot.addresses.0.address", "test-address")
        .equals("snapshot.peers.0.addr", "192.0.2.7:4777")
        .equals("snapshot.peers.0.pingtime", Value::Null)
        .equals("snapshot.error", Value::Null)
        .has("snapshot.updatedAt")
        .equals("canViewMirror", true)
        .missing("mirrorStatus");

    http.assert_sent_count(16);
    http.assert_sent(|request| request.data()["method"] == "liststreams");

    Ok(())
}

#[laravel::test(app = multichain_app)]
async fn mirror_loads_during_an_rpc_outage_and_snapshot_polling_can_recover(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let online = Arc::new(AtomicBool::new(false));
    let node_online = Arc::clone(&online);
    let http = client::fake().with("127.0.0.1:4786/", move |request: &Request| {
        if !node_online.load(Ordering::Relaxed) {
            return json!({ "result": null, "error": { "code": -28, "message": "Node unavailable" } });
        }

        let result = match request.data()["method"].as_str() {
            Some("getinfo") => json!({ "chainname": "testchain", "nodeaddress": "test-node-address" }),
            Some("getblockchaininfo") => json!({ "blocks": 0 }),
            Some("getnetworkinfo") => json!({ "connections": 0 }),
            Some("getpeerinfo" | "liststreams" | "listaddresses") => json!([]),
            Some("getblock") => json!({ "height": 0, "hash": "genesis" }),
            method => panic!("Unexpected RPC method: {method:?}"),
        };
        json!({ "result": result, "error": null })
    });

    let page = app
        .get("/admin/blockchain-explorer")
        .acting_as(&user)
        .await
        .assert_inertia();
    page.equals("snapshot.overview", Value::Null)
        .equals("snapshot.updatedAt", Value::Null)
        .equals("snapshot.health.status", "unhealthy")
        .satisfies("snapshot.error", |error: String| !error.is_empty())
        .missing("mirrorStatus");

    let rpc_count = http.sent().len();
    page.reload_only(&["mirrorStatus"])
        .await
        .missing("snapshot")
        .equals("mirrorStatus.total_records", 0)
        .satisfies("mirrorStatus.stream_names", |names: Value| {
            names["file.metadata"] == "File Metadata"
        });
    http.assert_sent_count(rpc_count);

    online.store(true, Ordering::Relaxed);
    page.reload_only(&["snapshot"])
        .await
        .missing("mirrorStatus")
        .equals("snapshot.error", Value::Null)
        .equals("snapshot.overview.blocks", 0)
        .equals("snapshot.health.status", "healthy")
        .satisfies("snapshot.updatedAt", |updated_at: String| !updated_at.is_empty());

    Ok(())
}

#[laravel::test(app = multichain_app)]
async fn explorer_access_does_not_grant_access_to_mirror_data(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let role = registrar.find_or_create_role("admin", "web", None).await?;
    role.revoke_permission_to("manage users").await?;
    let http = client::fake();

    let page = app
        .get("/admin/blockchain-explorer")
        .acting_as(&user)
        .await
        .assert_inertia();
    page.component("admin/blockchain-explorer")
        .equals("canViewMirror", false)
        .missing("mirrorStatus");

    let rpc_count = http.sent().len();
    app.get("/admin/blockchain-explorer")
        .acting_as(&user)
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &page.page().version)
        .header("X-Inertia-Partial-Component", "admin/blockchain-explorer")
        .header("X-Inertia-Partial-Data", "mirrorStatus")
        .await
        .assert_inertia()
        .equals("canViewMirror", false)
        .missing("mirrorStatus")
        .missing("snapshot");
    http.assert_sent_count(rpc_count);

    app.get("/admin/integrity-breaches/mirror-status")
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test(app = multichain_app)]
async fn administrators_can_search_for_a_block_and_transactions(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let http = client::fake().with("127.0.0.1:4786/", |request: &Request| {
        let result = match request.data()["method"].as_str().unwrap_or_default() {
            "getblock" => json!({ "height": 12, "hash": "block-12" }),
            "getrawtransaction" => json!({ "txid": "txid-12", "confirmations": 4 }),
            "validateaddress" => json!({ "address": "12", "isvalid": false }),
            method => panic!("Unexpected RPC method: {method}"),
        };

        json!({ "result": result, "error": null })
    });

    app.get("/admin/blockchain-explorer/search?query=12")
        .acting_as(&user)
        .await
        .assert_json_path("success", true)
        .assert_json_path("results.block.height", 12)
        .assert_json_path("results.transaction.txid", "txid-12");

    http.assert_sent(|request| request.data()["method"] == "getblock" && request.data()["params"][0] == 12);
    http.assert_sent(|request| request.data()["method"] == "getrawtransaction" && request.data()["params"][0] == "12");

    Ok(())
}

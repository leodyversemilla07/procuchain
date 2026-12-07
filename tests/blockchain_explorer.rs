use app::models::User;
use laravel::http::client::{self, Request};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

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
        .equals("overview.chain", "testchain")
        .equals("overview.blocks", 25)
        .equals("overview.connections", 3)
        .equals("latestBlocks.0.height", 25)
        .equals("latestBlocks.0.tx_count", 1)
        .equals("streams.0.name", "procurement.status")
        .equals("streams.1.name", "file.data")
        .equals("streams.1.items", 2)
        .equals("streams.2.name", "file.metadata")
        .equals("streams.3.name", "file.chunks")
        .equals("streams.4.name", "External.Stream")
        .satisfies("streamNames", |names: serde_json::Value| {
            names["file.chunks"] == "File Chunks"
        })
        .equals("addresses.0.address", "test-address")
        .equals("peers.0.addr", "192.0.2.7:4777");

    http.assert_sent_count(16);
    http.assert_sent(|request| request.data()["method"] == "liststreams");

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

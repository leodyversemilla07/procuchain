use app::models::User;
use laravel::http::client::{self, Request};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

const NODES: &str = r#"[
    {"id":"admin","name":"Primary Node","role":"Administrator","ip":"10.0.0.1","private_ip":"10.0.0.1","p2p_port":6835,"rpc_port":8001},
    {"id":"bac-secretariat","name":"BAC Secretariat","role":"Secretariat","ip":"10.0.0.2","private_ip":"10.0.0.2","p2p_port":6835,"rpc_port":8002}
]"#;

const THREE_NODES: &str = r#"[
    {"id":"admin","name":"Primary Node","role":"Administrator","ip":"10.0.0.1","private_ip":"10.0.0.1","p2p_port":6835,"rpc_port":8001},
    {"id":"bac-secretariat","name":"BAC Secretariat","role":"Secretariat","ip":"10.0.0.2","private_ip":"10.0.0.2","p2p_port":6835,"rpc_port":8002},
    {"id":"hope","name":"HOPE","role":"HOPE","ip":"10.0.0.3","private_ip":"10.0.0.3","p2p_port":6835,"rpc_port":8003}
]"#;

const ONE_NODE: &str = r#"[
    {"id":"local","name":"Local Node","role":"Node","ip":"10.0.0.1","private_ip":"10.0.0.1","p2p_port":6835,"rpc_port":8001}
]"#;

const DUPLICATED_NODES: &str = r#"[
    {"id":"admin","name":"Primary Node","role":"Administrator","ip":"10.0.0.1","private_ip":"10.0.0.1","p2p_port":6835,"rpc_port":8001},
    {"id":"admin","name":"Shadowed Node","role":"Administrator","ip":"10.0.0.9","private_ip":"10.0.0.9","p2p_port":6835,"rpc_port":8009},
    {"id":"bac-secretariat","name":"BAC Secretariat","role":"Secretariat","ip":"10.0.0.2","private_ip":"10.0.0.2","p2p_port":6835,"rpc_port":8002}
]"#;

fn network_app() -> Application {
    network_app_with(NODES)
}

fn network_app_with(nodes: &str) -> Application {
    app::testing::configure()
        .with_envs([
            ("MULTICHAIN_RPC_HOST", "127.0.0.1"),
            ("MULTICHAIN_RPC_PORT", "4786"),
            ("MULTICHAIN_RPC_USERNAME", "test-user"),
            ("MULTICHAIN_RPC_PASSWORD", "test-password"),
            ("MULTICHAIN_CHAIN_NAME", "testchain"),
            ("MULTICHAIN_NETWORK_NODES_JSON", nodes),
        ])
        .create()
}

fn one_node_app() -> Application {
    network_app_with(ONE_NODE)
}

fn three_nodes_app() -> Application {
    network_app_with(THREE_NODES)
}

fn duplicated_nodes_app() -> Application {
    network_app_with(DUPLICATED_NODES)
}

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned()),
    })
    .await?;
    Ok(user)
}

fn network_rpc() -> client::HttpFake {
    client::fake()
        .with("10.0.0.1:8001/", |request: &Request| {
            let result = match request.data()["method"].as_str().unwrap_or_default() {
                "getinfo" => json!({ "blocks": 42, "version": "MultiChain admin" }),
                "getpeerinfo" => json!([{
                    "addr": "10.0.0.2:6835",
                    "bytessent": 100,
                    "bytesrecv": 200,
                    "pingtime": 0.5,
                    "conntime": 1_730_000_000,
                }]),
                method => panic!("Unexpected RPC method: {method}"),
            };
            json!({ "result": result, "error": null })
        })
        .with("10.0.0.2:8002/", |request: &Request| {
            let result = match request.data()["method"].as_str().unwrap_or_default() {
                "getinfo" => json!({ "blocks": 41, "version": "MultiChain secretariat" }),
                "getpeerinfo" => json!([{
                    "addr": "10.0.0.1:6835",
                    "bytessent": 90,
                    "bytesrecv": 80,
                    "pingtime": 0.4,
                    "conntime": 1_730_000_001,
                }]),
                method => panic!("Unexpected RPC method: {method}"),
            };
            json!({ "result": result, "error": null })
        })
}

#[laravel::test(app = network_app)]
async fn only_administrators_can_view_the_blockchain_network(app: Application) -> laravel::Result<()> {
    app.get("/admin/network").await.assert_redirect_to("/login");

    let user = User::factory().create().await?;
    app.get("/admin/network").acting_as(&user).await.assert_forbidden();
    app.get("/admin/network/data").acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test(app = network_app)]
async fn administrators_can_view_masked_network_status_and_peer_connections(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let http = network_rpc();

    app.get("/admin/network")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/network-visualization")
        .equals("overview.blocks", 42)
        .equals("overview.connected_nodes", 2)
        .equals("overview.total_nodes", 2)
        .equals("overview.total_peers", 2)
        .equals("overview.chain_name", "testchain")
        .equals("overview.version", "MultiChain admin")
        .equals("overview.all_connected", true)
        .equals("nodes.0.ip", "10.xxx.xxx.xxx")
        .equals("nodes.0.connected", true)
        .equals("connections.0.status", "active")
        .equals("connections.0.bytes_sent", 100)
        .missing("nodes.0.private_ip");

    http.assert_sent_count(4);
    http.assert_sent(|request| {
        request.url() == "http://10.0.0.1:8001/"
            && request.data()["method"] == "getinfo"
            && request.data()["chain_name"] == "testchain"
    });

    Ok(())
}

#[laravel::test(app = network_app)]
async fn network_data_endpoint_returns_live_network_json(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let _http = network_rpc();

    app.get("/admin/network/data")
        .acting_as(&user)
        .await
        .assert_json_path("overview.blocks", 42)
        .assert_json_path("connections.0.status", "active");

    Ok(())
}

#[laravel::test(app = one_node_app)]
async fn a_single_node_deployment_shows_one_node_without_edges(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let http = client::fake().with("10.0.0.1:8001/", |request: &Request| {
        let result = match request.data()["method"].as_str().unwrap_or_default() {
            "getinfo" => json!({ "blocks": 7, "version": "MultiChain local" }),
            "getpeerinfo" => json!([]),
            method => panic!("Unexpected RPC method: {method}"),
        };
        json!({ "result": result, "error": null })
    });

    app.get("/admin/network")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/network-visualization")
        .equals("overview.total_nodes", 1)
        .equals("overview.connected_nodes", 1)
        .equals("overview.all_connected", true)
        .equals("overview.version", "MultiChain local")
        .equals("nodes.0.id", "local")
        .equals("nodes.0.name", "Local Node")
        .equals("nodes.0.blocks", 7)
        .missing("connections.0");

    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test(app = three_nodes_app)]
async fn a_three_node_deployment_shows_every_node_and_every_pair(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let http = client::fake()
        .with("10.0.0.1:8001/", |request: &Request| {
            let result = match request.data()["method"].as_str().unwrap_or_default() {
                "getinfo" => json!({ "blocks": 42, "version": "MultiChain admin" }),
                "getpeerinfo" => json!([]),
                method => panic!("Unexpected RPC method: {method}"),
            };
            json!({ "result": result, "error": null })
        })
        .with("10.0.0.2:8002/", |request: &Request| {
            let result = match request.data()["method"].as_str().unwrap_or_default() {
                "getinfo" => json!({ "blocks": 41, "version": "MultiChain secretariat" }),
                "getpeerinfo" => json!([]),
                method => panic!("Unexpected RPC method: {method}"),
            };
            json!({ "result": result, "error": null })
        })
        .with("10.0.0.3:8003/", |request: &Request| {
            let result = match request.data()["method"].as_str().unwrap_or_default() {
                "getinfo" => json!({ "blocks": 40, "version": "MultiChain hope" }),
                "getpeerinfo" => json!([]),
                method => panic!("Unexpected RPC method: {method}"),
            };
            json!({ "result": result, "error": null })
        });

    app.get("/admin/network")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/network-visualization")
        .equals("overview.total_nodes", 3)
        .equals("overview.connected_nodes", 3)
        .equals("overview.version", "MultiChain admin")
        .equals("nodes.2.id", "hope")
        .equals("connections.0.from", "admin")
        .equals("connections.0.to", "bac-secretariat")
        .equals("connections.1.from", "admin")
        .equals("connections.1.to", "hope")
        .equals("connections.2.from", "bac-secretariat")
        .equals("connections.2.to", "hope");

    http.assert_sent_count(6);

    Ok(())
}

#[laravel::test(app = duplicated_nodes_app)]
async fn a_duplicated_node_id_is_ignored(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let http = network_rpc();

    app.get("/admin/network")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("admin/network-visualization")
        .equals("overview.total_nodes", 2)
        .equals("overview.connected_nodes", 2)
        .equals("nodes.0.id", "admin")
        .equals("nodes.0.name", "Primary Node")
        .equals("nodes.1.id", "bac-secretariat");

    http.assert_sent_count(4);
    assert!(
        !http.sent().iter().any(|request| request.url().contains("10.0.0.9")),
        "the shadowed node must not be queried"
    );

    Ok(())
}

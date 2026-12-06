use app::console::multichain_node_health::STREAMS;
use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::json;

const NODES: &str = r#"[{
    "id": "hope",
    "name": "HOPE",
    "role": "HOPE",
    "ip": "10.0.0.2",
    "private_ip": "10.0.0.2",
    "p2p_port": 6835,
    "rpc_port": 8002
}]"#;

fn node_health_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("MULTICHAIN_RPC_HOST", "127.0.0.1"),
            ("MULTICHAIN_RPC_PORT", "4786"),
            ("MULTICHAIN_RPC_USERNAME", "test-user"),
            ("MULTICHAIN_RPC_PASSWORD", "test-password"),
            ("MULTICHAIN_CHAIN_NAME", "testchain"),
            ("MULTICHAIN_NETWORK_NODES_JSON", NODES),
        ])
        .create()
}

fn node_health_local_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("MULTICHAIN_RPC_HOST", "127.0.0.1"),
            ("MULTICHAIN_RPC_PORT", "4786"),
            ("MULTICHAIN_RPC_USERNAME", "test-user"),
            ("MULTICHAIN_RPC_PASSWORD", "test-password"),
            ("MULTICHAIN_CHAIN_NAME", "testchain"),
            ("MULTICHAIN_NETWORK_NODES_JSON", "\"\""),
        ])
        .create()
}

#[laravel::test(app = node_health_app)]
async fn healthy_nodes_report_every_subscribed_stream(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("10.0.0.2:8002/", |request: &Request| {
        let result = match request.data()["method"].as_str().unwrap_or_default() {
            "getinfo" => json!({ "blocks": 42 }),
            "liststreamitems" => json!([]),
            method => panic!("Unexpected RPC method: {method}"),
        };
        json!({ "result": result, "error": null })
    });

    app.command("multichain:node-health")
        .await
        .assert_successful()
        .assert_error_output_contains("1 healthy, 0 repaired, 0 unhealthy");

    http.assert_sent_count(STREAMS.len() + 1);
    http.assert_sent(|request| request.data()["method"] == "getinfo");
    http.assert_sent(|request| {
        request.data()["method"] == "liststreamitems" && request.data()["params"][0] == "procurement.metadata"
    });

    Ok(())
}

#[laravel::test(app = node_health_local_app)]
async fn an_empty_node_configuration_uses_the_primary_rpc_endpoint(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("127.0.0.1:4786/", |request: &Request| {
        let result = match request.data()["method"].as_str().unwrap_or_default() {
            "getinfo" => json!({ "blocks": 42 }),
            "liststreamitems" => json!([]),
            method => panic!("Unexpected RPC method: {method}"),
        };
        json!({ "result": result, "error": null })
    });

    app.command("multichain:node-health")
        .await
        .assert_successful()
        .assert_error_output_contains("4 healthy, 0 repaired, 0 unhealthy");

    http.assert_sent_count(4 * (STREAMS.len() + 1));

    Ok(())
}

#[laravel::test(app = node_health_app)]
async fn missing_streams_are_resubscribed_unless_the_node_was_intentionally_purged(
    app: Application,
) -> laravel::Result<()> {
    let http = client::fake()
        .with("127.0.0.1:4786/", |request: &Request| {
            assert_eq!(request.data()["method"], "liststreamkeyitems");
            json!({ "result": [], "error": null })
        })
        .with("10.0.0.2:8002/", |request: &Request| {
            match request.data()["method"].as_str().unwrap_or_default() {
                "getinfo" => json!({ "result": { "blocks": 42 }, "error": null }),
                "liststreamitems" => {
                    if request.data()["params"][0] == "procurement.metadata" {
                        json!({ "result": null, "error": { "code": -1, "message": "not subscribed" } })
                    } else {
                        json!({ "result": [], "error": null })
                    }
                }
                "subscribe" => json!({ "result": true, "error": null }),
                method => panic!("Unexpected RPC method: {method}"),
            }
        });

    app.command("multichain:node-health --fix --notify")
        .await
        .assert_successful()
        .assert_error_output_contains("0 healthy, 1 repaired, 0 unhealthy");

    http.assert_sent(|request| {
        request.url() == "http://10.0.0.2:8002/"
            && request.data()["method"] == "subscribe"
            && request.data()["params"][0] == "procurement.metadata"
    });
    http.assert_sent_count(STREAMS.len() + 3);

    Ok(())
}

#[laravel::test(app = node_health_app)]
async fn unreachable_nodes_fail_the_check_without_fix(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "10.0.0.2:8002/",
        |_: &Request| json!({ "result": null, "error": { "code": -1, "message": "connection refused" } }),
    );

    app.command("multichain:node-health")
        .await
        .assert_failed()
        .assert_error_output_contains("0 healthy, 0 repaired, 1 unhealthy");

    Ok(())
}

use app::models::User;
use laravel::http::client::{self, Request};
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::json;

const NODES: &str = r#"[
    {"id":"admin","name":"Primary Node","role":"Administrator","ip":"10.0.0.1","private_ip":"10.0.0.1","p2p_port":6835,"rpc_port":6834},
    {"id":"bac-secretariat","name":"BAC Secretariat","role":"Secretariat","ip":"10.0.0.2","private_ip":"10.0.0.2","p2p_port":6835,"rpc_port":6835}
]"#;

fn shared_ledger_app() -> Application {
    ledger_app_with_nodes(NODES)
}

fn ledger_app_with_nodes(nodes: &'static str) -> Application {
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

fn shared_ledger_local_app() -> Application {
    ledger_app_with_nodes("\"\"")
}

fn shared_ledger_custom_app() -> Application {
    ledger_app_with_nodes(
        r#"[
        {"id":"edge","name":"Ledger Edge","role":"Node","ip":"10.0.1.1","private_ip":"10.0.1.1","p2p_port":6835,"rpc_port":6834},
        {"id":"relay","name":"Ledger Relay","role":"Node","ip":"10.0.1.2","private_ip":"10.0.1.2","p2p_port":6835,"rpc_port":6834},
        {"id":"archive","name":"Ledger Archive","role":"Node","ip":"10.0.1.3","private_ip":"10.0.1.3","p2p_port":6835,"rpc_port":6834}
    ]"#,
    )
}

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned()),
    })
    .await?;
    Ok(user)
}

fn ledger_rpc() -> client::HttpFake {
    client::fake()
        .with("127.0.0.1:4786/", |request: &Request| {
            match request.data()["method"].as_str().unwrap_or_default() {
                "liststreamkeyitems" => json!({ "result": [], "error": null }),
                method => panic!("Unexpected primary RPC method: {method}"),
            }
        })
        .with("10.0.0.1:6834/", |request: &Request| {
            let result = match request.data()["method"].as_str().unwrap_or_default() {
                "getinfo" => json!({ "blocks": 12, "chainname": "testchain" }),
                "liststreamitems" => {
                    if request.data()["params"][0] == "procurement.events" {
                        json!([{
                            "txid": "event-txid-001",
                            "keys": ["PR-2026-001"],
                            "blocktime": 1_730_000_000,
                            "data": {
                                "json": {
                                    "pr_number": "PR-2026-001",
                                    "procurement_title": "Office Supplies",
                                    "event_type": "stage_completed",
                                    "details": "Procurement initiation completed",
                                    "user_address": "1abc",
                                    "timestamp": "2024-11-01T10:00:00Z"
                                }
                            }
                        }])
                    } else {
                        json!([])
                    }
                }
                method => panic!("Unexpected node RPC method: {method}"),
            };
            json!({ "result": result, "error": null })
        })
        .with("10.0.0.2:6835/", |request: &Request| {
            let result = match request.data()["method"].as_str().unwrap_or_default() {
                "getinfo" => json!({ "blocks": 12, "chainname": "testchain" }),
                "liststreamitems" => json!([]),
                method => panic!("Unexpected secretariat RPC method: {method}"),
            };
            json!({ "result": result, "error": null })
        })
}

#[laravel::test(app = shared_ledger_app)]
async fn shared_ledger_requires_the_role_for_its_route(app: Application) -> laravel::Result<()> {
    app.get("/admin/shared-ledger").await.assert_redirect_to("/login");

    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned()),
    })
    .await?;

    app.get("/admin/shared-ledger")
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test(app = shared_ledger_app)]
async fn administrators_can_filter_and_view_shared_ledger_transactions(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let _http = ledger_rpc();

    app.get("/admin/shared-ledger?node=admin&pr_number=PR-2026-001&stream=procurement.events")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("shared-ledger")
        .equals("selected_node", "admin")
        .equals("available_nodes.0.status", "reachable")
        .equals("available_nodes.1.status", "not_checked")
        .equals("pagination.total", 1)
        .equals("entries.0.pr_number", "PR-2026-001")
        .equals("entries.0.action", "stage_completed")
        .equals("entries.0.txid", "event-txid-001")
        .equals("entries.0.stream_display", "Events")
        .satisfies("stream_totals", |totals: serde_json::Value| {
            totals["procurement.events"] == 1
        })
        .missing("entries.0.sortable_timestamp");

    Ok(())
}

#[laravel::test(app = shared_ledger_app)]
async fn procurement_roles_view_their_configured_node_by_default(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned()),
    })
    .await?;
    let _http = ledger_rpc();

    app.get("/bac-secretariat/shared-ledger")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("shared-ledger")
        .equals("selected_node", "bac-secretariat");

    Ok(())
}

#[laravel::test(app = shared_ledger_local_app)]
async fn shared_ledger_uses_the_primary_rpc_port_when_network_nodes_are_unconfigured(
    app: Application,
) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned()),
    })
    .await?;
    let _http = client::fake().with("127.0.0.1:4786/", |request: &Request| {
        let result = match request.data()["method"].as_str().unwrap_or_default() {
            "getinfo" => json!({ "blocks": 12, "chainname": "testchain" }),
            "liststreamkeyitems" => json!([]),
            "liststreamitems" => {
                if request.data()["params"][0] == "procurement.events" {
                    json!([{
                        "txid": "local-event-txid",
                        "keys": ["PR-2026-001"],
                        "blocktime": 1_730_000_000,
                        "data": { "json": {
                            "pr_number": "PR-2026-001",
                            "event_type": "stage_completed",
                            "details": "Procurement initiation completed"
                        }}
                    }])
                } else {
                    json!([])
                }
            }
            method => panic!("Unexpected local RPC method: {method}"),
        };
        json!({ "result": result, "error": null })
    });

    app.get("/bac-secretariat/shared-ledger")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("shared-ledger")
        .equals("selected_node", "local")
        .equals("default_node", "local")
        .has_count("available_nodes", 1)
        .equals("available_nodes.0.id", "local")
        .equals("available_nodes.0.status", "reachable")
        .equals("pagination.total", 1)
        .equals("entries.0.txid", "local-event-txid");

    Ok(())
}

#[laravel::test(app = shared_ledger_custom_app)]
async fn shared_ledger_combines_configured_nodes_without_requiring_role_named_nodes(
    app: Application,
) -> laravel::Result<()> {
    let user = admin().await?;
    let http = client::fake()
        .with("127.0.0.1:4786/", |request: &Request| {
            assert_eq!(request.data()["method"], "liststreamkeyitems");
            json!({ "result": [], "error": null })
        })
        .with("10.0.1.2:6834/", client::failed_connection())
        .with("10.0.1.*:6834/", |request: &Request| {
            let result = match request.data()["method"].as_str() {
                Some("getinfo") => json!({ "blocks": 12 }),
                Some("liststreamitems") if request.data()["params"][0] == "procurement.events" => json!([{
                    "txid": "shared-event",
                    "keys": ["PR-2026-001"],
                    "blocktime": 1_730_000_000,
                    "data": { "json": { "event_type": "stage_completed", "pr_number": "PR-2026-001" } }
                }]),
                Some("liststreamitems") => json!([]),
                method => panic!("Unexpected node RPC method: {method:?}"),
            };
            json!({ "result": result, "error": null })
        });

    app.get("/admin/shared-ledger?node=unknown")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("selected_node", "all")
        .equals("default_node", "all")
        .has_count("available_nodes", 3)
        .equals("available_nodes.0.status", "reachable")
        .equals("available_nodes.1.status", "unreachable")
        .equals("available_nodes.2.status", "reachable")
        .equals("pagination.total", 1)
        .equals("entries.0.txid", "shared-event")
        .equals("error", serde_json::Value::Null);
    http.assert_sent(|request| {
        request.url().contains("10.0.1.3:6834") && request.data()["method"] == "liststreamitems"
    });
    http.assert_not_sent(|request| {
        request.url().contains("127.0.0.1:4786") && request.data()["method"] == "liststreamitems"
    });

    Ok(())
}

#[laravel::test(app = shared_ledger_app)]
async fn shared_ledger_preserves_stream_options_when_filters_find_no_entries(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let _http = ledger_rpc();

    app.get("/admin/shared-ledger?pr_number=no-match&stream=procurement.events")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("pagination.total", 0)
        .equals("available_streams.0.value", "procurement.events");

    Ok(())
}

#[laravel::test(app = shared_ledger_app)]
async fn shared_ledger_reports_an_unreachable_selected_node(app: Application) -> laravel::Result<()> {
    let user = admin().await?;
    let http = client::fake()
        .with("127.0.0.1:4786/", json!({ "result": [], "error": null }))
        .with("10.0.0.2:6835/", client::failed_connection());

    app.get("/admin/shared-ledger?node=bac-secretariat")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("selected_node", "bac-secretariat")
        .equals("available_nodes.0.status", "not_checked")
        .equals("available_nodes.1.status", "unreachable")
        .equals("node_purge_state.connection_error", true)
        .satisfies("error", |message: String| message.contains("could not be reached"));
    http.assert_not_sent(|request| request.url().contains("10.0.0.1:6834"));

    Ok(())
}

#[laravel::test(app = shared_ledger_app)]
async fn shared_ledger_shows_purge_warning_without_returning_purged_node_entries(
    app: Application,
) -> laravel::Result<()> {
    let user = admin().await?;
    let _http = client::fake().with("127.0.0.1:4786/", |request: &Request| {
        let result = match request.data()["params"][1].as_str().unwrap_or_default() {
            "node_admin_full_purge" => json!([{
                "blocktime": 1_730_000_100,
                "data": { "json": { "reason": "test purge" } }
            }]),
            "node_admin_resync" | "node_bac-secretariat_full_purge" | "node_bac-secretariat_resync" => json!([]),
            key => panic!("Unexpected purge key: {key}"),
        };
        json!({ "result": result, "error": null })
    });

    app.get("/admin/shared-ledger?node=admin")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("shared-ledger")
        .equals("pagination.total", 0)
        .equals("node_purge_state.is_purged", true)
        .equals("node_purge_state.purge_reason", "test purge")
        .equals("available_nodes.0.is_purged", true)
        .equals("available_nodes.0.status", "purged");

    Ok(())
}

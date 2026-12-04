use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::json;

fn setup_app() -> Application {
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

#[laravel::test(app = setup_app)]
async fn deploying_smart_filters_sends_every_filter_to_the_node(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("127.0.0.1:4786/", |request: &Request| {
        let method = request.data()["method"].as_str().unwrap_or_default().to_owned();

        match method.as_str() {
            "getinfo" => json!({
                "result": { "chainname": "testchain", "blocks": 42 },
                "error": null,
            }),
            "create" => json!({ "result": "created-txid", "error": null }),
            method => panic!("Unexpected RPC method: {method}"),
        }
    });

    app.command("smartcontract:setup")
        .await
        .assert_successful()
        .assert_error_output_contains("sf_metadata_validation: deployed")
        .assert_error_output_contains("tf_procurement_validation: deployed");

    http.assert_sent_count(12);
    http.assert_sent(|request| {
        request.data()["method"] == "create"
            && request.data()["params"][0] == "streamfilter"
            && request.data()["params"][1] == "sf_metadata_validation"
            && request.data()["params"][3]
                .as_str()
                .unwrap_or_default()
                .contains("filterstreamitem")
    });
    http.assert_sent(|request| {
        request.data()["method"] == "create"
            && request.data()["params"][0] == "txfilter"
            && request.data()["params"][1] == "tf_procurement_validation"
            && request.data()["params"][3]
                .as_str()
                .unwrap_or_default()
                .contains("filtertransaction")
    });

    Ok(())
}

#[laravel::test(app = setup_app)]
async fn checking_reports_the_deployed_filters(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("127.0.0.1:4786/", |request: &Request| {
        let method = request.data()["method"].as_str().unwrap_or_default().to_owned();

        match method.as_str() {
            "getinfo" => json!({
                "result": { "chainname": "testchain", "blocks": 42 },
                "error": null,
            }),
            "liststreamfilters" => json!({
                "result": [{ "name": "sf_metadata_validation", "compiled": true }],
                "error": null,
            }),
            "listtxfilters" => json!({
                "result": [{ "name": "tf_procurement_validation", "compiled": false }],
                "error": null,
            }),
            method => panic!("Unexpected RPC method: {method}"),
        }
    });

    app.command("smartcontract:setup --check")
        .await
        .assert_successful()
        .assert_output_contains("[OK] sf_metadata_validation")
        .assert_output_contains("tf_procurement_validation");

    http.assert_sent_count(3);

    Ok(())
}

#[laravel::test(app = setup_app)]
async fn activating_approves_the_filters_for_their_streams(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("127.0.0.1:4786/", |request: &Request| {
        let method = request.data()["method"].as_str().unwrap_or_default().to_owned();

        match method.as_str() {
            "getinfo" => json!({
                "result": { "chainname": "testchain", "blocks": 42 },
                "error": null,
            }),
            "getaddresses" => json!({ "result": ["1AdminAddress"], "error": null }),
            "liststreamfilters" => json!({
                "result": [{ "name": "sf_metadata_validation", "compiled": true }],
                "error": null,
            }),
            "listtxfilters" => json!({
                "result": [{ "name": "tf_procurement_validation", "compiled": true }],
                "error": null,
            }),
            "approvefrom" => json!({ "result": true, "error": null }),
            method => panic!("Unexpected RPC method: {method}"),
        }
    });

    app.command("smartcontract:setup --activate")
        .await
        .assert_successful()
        .assert_error_output_contains("[OK] sf_metadata_validation")
        .assert_error_output_contains("[OK] tf_procurement_validation");

    http.assert_sent(|request| {
        request.data()["method"] == "approvefrom"
            && request.data()["params"][0] == "1AdminAddress"
            && request.data()["params"][1] == "sf_metadata_validation"
            && request.data()["params"][2] == json!({ "for": "procurement.metadata", "approve": true })
    });
    http.assert_sent(|request| {
        request.data()["method"] == "approvefrom"
            && request.data()["params"][1] == "tf_procurement_validation"
            && request.data()["params"][2] == json!(true)
    });

    Ok(())
}

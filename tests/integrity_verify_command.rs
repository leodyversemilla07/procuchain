use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::json;

fn integrity_app() -> Application {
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

#[laravel::test(app = integrity_app)]
async fn the_verification_command_reports_without_repairing(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("127.0.0.1:4786/", |request: &Request| {
        let result = match request.data()["method"].as_str().unwrap_or_default() {
            "liststreamitems" => json!([]),
            method => panic!("Unexpected RPC method: {method}"),
        };

        json!({ "result": result, "error": null })
    });

    app.command("integrity:verify")
        .await
        .assert_successful()
        .assert_output_contains("No repairs were performed")
        .assert_output_contains("Verified: 0 records");

    http.assert_sent(|request| request.data()["method"] == "liststreamitems");

    Ok(())
}

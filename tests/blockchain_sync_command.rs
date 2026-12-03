use laravel::http::client;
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

#[laravel::test(app = multichain_app)]
async fn blockchain_sync_command_imports_the_configured_streams(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("127.0.0.1:4786/", json!({ "result": [], "error": null }));

    app.command("blockchain:sync")
        .await
        .assert_successful()
        .assert_error_output_contains("Blockchain synchronization completed.");

    http.assert_sent_count(8);
    http.assert_sent(|request| {
        request.data()["method"] == "liststreamitems" && request.data()["chain_name"] == "testchain"
    });

    Ok(())
}

use app::services::multichain::MultiChain;
use laravel::http::{Method, client};
use laravel::testing::prelude::*;
use serde_json::json;

fn multichain_test_app() -> Application {
    app::testing::configure()
        .with_env("MULTICHAIN_RPC_HOST", "127.0.0.1")
        .with_env("MULTICHAIN_RPC_PORT", "4786")
        .with_env("MULTICHAIN_RPC_USERNAME", "test-user")
        .with_env("MULTICHAIN_RPC_PASSWORD", "test-password")
        .with_env("MULTICHAIN_CHAIN_NAME", "testchain")
        .create()
}

#[laravel::test(app = multichain_test_app)]
async fn multichain_rpc_calls_use_configured_credentials_and_decode_responses(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "127.0.0.1:4786/",
        client::sequence()
            .push(json!({"result": "chain-address", "error": null}))
            .push(json!({"result": {"chain": "testchain"}, "error": null})),
    );
    let multichain = app.resolve::<MultiChain>().await;

    let address = multichain.new_address().await?;
    let info = multichain.get_info().await?;

    assert_eq!(address, "chain-address");
    assert_eq!(info["chain"], "testchain");
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.url() == "http://127.0.0.1:4786/"
            && request.has_header("authorization", "Basic dGVzdC11c2VyOnRlc3QtcGFzc3dvcmQ=")
            && request.data()["method"] == "getnewaddress"
            && request.data()["chain_name"] == "testchain"
    });
    http.assert_sent(|request| request.data()["method"] == "getinfo");

    Ok(())
}

#[laravel::test(app = multichain_test_app)]
async fn multichain_accepts_successful_rpc_calls_with_a_null_result(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("127.0.0.1:4786/", json!({"result": null, "error": null}));
    let multichain = app.resolve::<MultiChain>().await;

    multichain.subscribe("procurement.metadata").await?;

    http.assert_sent_count(1);
    http.assert_sent(|request| request.data()["method"] == "subscribe");
    Ok(())
}

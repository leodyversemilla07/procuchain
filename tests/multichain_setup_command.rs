use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::jobs::publish_user_registration::PublishUserRegistration;
use app::models::User;
use laravel::http::client::{self, Request};
use laravel::model::update;
use laravel::{queue, testing::prelude::*};
use serde_json::json;

const VALID_ADDRESS: &str = "1ValidAdminAddress";
const INVALID_ADDRESS: &str = "1StaleAddress";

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

async fn user_with_role(role: &str, address: Option<&str>) -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some(role.to_owned()),
        blockchain_address: address.map(str::to_owned),
    })
    .await?;
    Ok(user)
}

/// Answer every MultiChain RPC call the setup command makes.
fn fake_node(generated: Arc<AtomicUsize>) -> client::HttpFake {
    client::fake().with("127.0.0.1:4786/", move |request: &Request| {
        let method = request.data()["method"].as_str().unwrap_or_default().to_owned();
        let params = request.data()["params"].clone();

        match method.as_str() {
            "getinfo" => json!({
                "result": { "chainname": "testchain", "protocol": "multichain" },
                "error": null,
            }),
            "getstreaminfo" => {
                let stream = params[0].as_str().unwrap_or_default();
                if stream == "procurement.metadata" {
                    json!({ "result": { "stream": stream }, "error": null })
                } else {
                    json!({ "result": null, "error": { "code": -1, "message": "not found" } })
                }
            }
            "create" => json!({ "result": "created-txid", "error": null }),
            "subscribe" => json!({ "result": true, "error": null }),
            "validateaddress" => {
                let address = params[0].as_str().unwrap_or_default();
                json!({ "result": { "isvalid": address == VALID_ADDRESS }, "error": null })
            }
            "getnewaddress" => {
                let index = generated.fetch_add(1, Ordering::SeqCst);
                json!({ "result": format!("1Generated{index}"), "error": null })
            }
            "grant" => json!({ "result": null, "error": null }),
            method => panic!("Unexpected RPC method: {method}"),
        }
    })
}

#[laravel::test(app = setup_app)]
async fn setup_creates_streams_grants_permissions_and_stores_addresses(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let generated = Arc::new(AtomicUsize::new(0));
    let http = fake_node(Arc::clone(&generated));

    let admin = user_with_role("admin", Some(VALID_ADDRESS)).await?;
    let secretariat = user_with_role("bac_secretariat", Some(INVALID_ADDRESS)).await?;

    app.command("multichain:setup")
        .await
        .assert_successful()
        .assert_error_output_contains("Connected to MultiChain testchain")
        .assert_error_output_contains("MultiChain setup completed.");

    http.assert_sent(|request| {
        request.data()["method"] == "create"
            && request.data()["params"][0] == "stream"
            && request.data()["params"][1] == "procurement.status"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "subscribe" && request.data()["params"][0] == "procurement.status"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "grant"
            && request.data()["params"][0] == VALID_ADDRESS
            && request.data()["params"][1] == "send"
    });
    http.assert_sent(|request| {
        request.data()["method"] == "grant"
            && request.data()["params"][0] == VALID_ADDRESS
            && request.data()["params"][1] == "procurement.status.write"
    });

    assert_eq!(generated.load(Ordering::SeqCst), 3, "three roles need a new address");

    let admin = User::find_or_fail(admin.id).await?;
    assert_eq!(admin.blockchain_address.as_deref(), Some(VALID_ADDRESS));

    let secretariat = User::find_or_fail(secretariat.id).await?;
    assert_eq!(secretariat.blockchain_address.as_deref(), Some("1Generated0"));

    queue.assert_pushed_where::<PublishUserRegistration>(|job| {
        job.user.id == secretariat.id
            && job.previous_address.as_deref() == Some(INVALID_ADDRESS)
            && job.registered_by == "multichain:setup"
    });
    queue.assert_not_pushed_where::<PublishUserRegistration>(|job| job.user.id == admin.id);

    Ok(())
}

#[laravel::test(app = setup_app)]
async fn setup_only_checks_the_connection_when_asked(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let generated = Arc::new(AtomicUsize::new(0));
    let http = fake_node(Arc::clone(&generated));

    app.command("multichain:setup --check")
        .await
        .assert_successful()
        .assert_error_output_contains("Connected to MultiChain testchain");

    http.assert_sent_count(1);
    assert_eq!(generated.load(Ordering::SeqCst), 0);
    queue.assert_nothing_pushed();

    Ok(())
}

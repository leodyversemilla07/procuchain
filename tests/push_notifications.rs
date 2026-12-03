use app::models::{PushSubscription, User};
use laravel::testing::prelude::*;
use serde_json::json;

fn subscription_payload(endpoint: &str) -> serde_json::Value {
    json!({
        "endpoint": endpoint,
        "keys": {
            "p256dh": "test-public-key",
            "auth": "test-auth-token",
        },
    })
}

#[laravel::test]
async fn guests_are_redirected_from_push_notification_settings(app: Application) {
    app.get("/settings/push-notification")
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_open_push_notification_settings_with_the_vapid_key(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/push-notification")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/push-notification")
        .equals("vapidPublicKey", "test-public-key");

    Ok(())
}

#[laravel::test]
async fn users_can_subscribe_once_and_list_only_their_own_devices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let endpoint = "https://push.example.com/endpoint/123";

    app.post("/settings/push-notification/subscribe")
        .acting_as(&user)
        .json(subscription_payload(endpoint))
        .await
        .assert_redirect();

    let subscription = PushSubscription::query()
        .filter(PushSubscription::endpoint.eq(endpoint))
        .first_or_fail()
        .await?;
    assert_eq!(subscription.user_id, user.id);
    assert_eq!(subscription.content_encoding.as_deref(), Some("aesgcm"));
    assert!(subscription.auth_token.is_some());

    app.post("/settings/push-notification/subscribe")
        .acting_as(&user)
        .json(subscription_payload(endpoint))
        .await
        .assert_redirect();

    app.get("/settings/push-notification/subscriptions")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("count", 1)
        .assert_json_path("subscriptions.0.endpoint", endpoint);

    let other_user = User::factory().create().await?;
    app.get("/settings/push-notification/subscriptions")
        .acting_as(&other_user)
        .await
        .assert_ok()
        .assert_json_path("count", 0);

    Ok(())
}

#[laravel::test]
async fn users_cannot_unsubscribe_another_users_device(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let endpoint = "https://push.example.com/endpoint/owner-only";
    app.post("/settings/push-notification/subscribe")
        .acting_as(&owner)
        .json(subscription_payload(endpoint))
        .await
        .assert_redirect();
    let subscription = PushSubscription::query()
        .filter(PushSubscription::endpoint.eq(endpoint))
        .first_or_fail()
        .await?;
    let other_user = User::factory().create().await?;

    app.delete("/settings/push-notification/unsubscribe")
        .acting_as(&other_user)
        .json(json!({ "endpoint": endpoint }))
        .await
        .assert_redirect();

    let still_owned = PushSubscription::find_or_fail(subscription.id).await?;
    assert_eq!(still_owned.user_id, owner.id);

    Ok(())
}

#[laravel::test]
async fn users_can_unsubscribe_their_device(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let endpoint = "https://push.example.com/endpoint/remove-me";

    app.post("/settings/push-notification/subscribe")
        .acting_as(&user)
        .json(subscription_payload(endpoint))
        .await
        .assert_redirect();

    let subscription = PushSubscription::query()
        .filter(PushSubscription::endpoint.eq(endpoint))
        .first_or_fail()
        .await?;
    app.delete("/settings/push-notification/unsubscribe")
        .acting_as(&user)
        .json(json!({ "endpoint": endpoint }))
        .await
        .assert_redirect();

    assert!(PushSubscription::find(subscription.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn subscription_payloads_require_an_https_endpoint_and_both_keys(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/push-notification/subscribe")
        .acting_as(&user)
        .json(json!({
            "endpoint": "http://push.example.com/endpoint/123",
            "keys": { "p256dh": "key", "auth": "token" },
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.endpoint.0", "The endpoint field must be a valid URL.");

    app.post("/settings/push-notification/subscribe")
        .acting_as(&user)
        .json(json!({
            "endpoint": "https://push.example.com/endpoint/456",
            "keys": { "p256dh": "", "auth": "token" },
        }))
        .await
        .assert_status(422)
        .assert_json_path("message", "The keys.p256dh field is required.");

    Ok(())
}

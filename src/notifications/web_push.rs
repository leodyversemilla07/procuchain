use laravel::http::client;
use laravel::notification;
use sad_web_push::{ContentEncoding, SubscriptionInfo, VapidSignatureBuilder, WebPushMessageBuilder};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::services::WebPushConfig;
use crate::models::PushSubscription;

/// The web push channel, delivering notifications to a user's browser subscriptions.
#[derive(Clone, Copy)]
pub struct WebPush;

/// The payload the browser's service worker reads.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebPushPayload {
    pub title: String,
    pub body: String,
    pub icon: String,
    pub badge: String,
    /// The details of the notification. The service worker opens `data.url` when the user clicks it.
    pub data: Value,
    /// Notifications sharing a tag replace each other, so every kind gets its own.
    pub tag: String,
}

impl WebPushPayload {
    pub fn new(title: impl Into<String>, body: impl Into<String>, tag: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            icon: "/favicon.ico".to_owned(),
            badge: "/favicon.ico".to_owned(),
            data: json!({}),
            tag: tag.into(),
        }
    }

    pub fn data(mut self, data: Value) -> Self {
        self.data = data;
        self
    }

    /// The page the service worker opens when the user clicks the notification.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        let url = url.into();

        if let Some(data) = self.data.as_object_mut() {
            data.insert("url".to_owned(), Value::String(url));
        } else {
            self.data = json!({ "url": url });
        }

        self
    }
}

#[notification::channel(name = "web_push")]
impl WebPush {
    async fn send(user_id: i64, message: WebPushPayload) -> laravel::Result<()> {
        let subscriptions = PushSubscription::query()
            .filter(PushSubscription::user_id.eq(user_id))
            .get()
            .await?;

        for subscription in subscriptions {
            if let Err(error) = deliver(&subscription, &message).await {
                tracing::warn!(
                    user_id,
                    endpoint = %subscription.endpoint,
                    %error,
                    "Failed to deliver web push notification"
                );
            }
        }

        Ok(())
    }
}

/// Encrypt a payload for one subscription and hand it to the push service.
async fn deliver(subscription: &PushSubscription, message: &WebPushPayload) -> laravel::Result<()> {
    let app_config = laravel::config();
    let config = app_config.section::<WebPushConfig>();
    let Some(private_key) = config.private_key.as_deref() else {
        return Ok(());
    };
    let Some(public_key) = subscription.public_key.as_deref() else {
        return Ok(());
    };
    let Some(auth) = subscription.auth_token.as_ref() else {
        return Ok(());
    };

    let info = SubscriptionInfo::new(
        subscription.endpoint.clone(),
        base64url(public_key),
        base64url(auth.as_str()),
    );
    let mut signature = signature_builder(private_key, &info)?;
    if let Some(subject) = config.subject.as_deref() {
        signature.add_claim("sub", subject);
    }
    let signature = signature.build()?;

    let body = serde_json::to_vec(message)?;
    let mut builder = WebPushMessageBuilder::new(&info);
    builder.set_payload(ContentEncoding::Aes128Gcm, &body);
    builder.set_vapid_signature(signature);
    let message = builder.build()?;

    let mut request = client::post(message.endpoint.to_string());
    request = request.header("ttl", message.ttl.to_string());
    if let Some(urgency) = &message.urgency {
        request = request.header("urgency", urgency.to_string());
    }

    let Some(payload) = &message.payload else {
        return Ok(());
    };
    for (name, value) in &payload.crypto_headers {
        request = request.header(name, value);
    }

    let response = request
        .body(payload.content.clone(), "application/octet-stream")
        .send()
        .await?;

    if !response.successful() {
        return Err(laravel::abort_with(
            502,
            format!(
                "the push service rejected the notification with status {}",
                response.status()
            ),
        ));
    }

    Ok(())
}

fn signature_builder<'a>(private_key: &str, info: &'a SubscriptionInfo) -> laravel::Result<VapidSignatureBuilder<'a>> {
    let trimmed = private_key.trim();
    if trimmed.contains("-----BEGIN") {
        return VapidSignatureBuilder::from_pem(trimmed.as_bytes(), info)
            .map_err(|error| laravel::Error::msg(format!("the VAPID private key is invalid: {error}")));
    }

    VapidSignatureBuilder::from_base64(&base64url(trimmed), info)
        .map_err(|error| laravel::Error::msg(format!("the VAPID private key is invalid: {error}")))
}

/// Browsers hand out standard base64 keys, while the push protocol expects the URL-safe
/// alphabet without padding.
fn base64url(value: &str) -> String {
    value.trim().trim_end_matches('=').replace('+', "-").replace('/', "_")
}

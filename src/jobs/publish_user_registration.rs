use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::json;

use crate::models::User;
use crate::services::multichain::MultiChain;

#[derive(Queueable)]
pub struct PublishUserRegistration {
    pub user: User,
    pub registered_by: String,
    pub previous_address: Option<String>,
}

#[job(
    name = "users.publish-registration",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 90.seconds(),
)]
impl PublishUserRegistration {
    pub async fn handle(self, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        let mut data = json!({
            "user_id": self.user.id,
            "name": self.user.name,
            "blockchain_address": self.user.blockchain_address,
            "role": self.user.role.as_deref().unwrap_or("unknown"),
            "registered_by": self.registered_by,
            "registered_at": laravel::now().format("%Y-%m-%dT%H:%M:%S%:z"),
        });
        if let Some(previous_address) = self.previous_address {
            data["previous_address"] = json!(previous_address);
            data["change_type"] = json!("address_change");
        }

        multichain
            .publish("user.registrations", &self.user.id.to_string(), json!({"json": data}))
            .await?;
        Ok(())
    }
}

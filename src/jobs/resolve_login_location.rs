use laravel::queue::{Queueable, job};

use crate::services::login_locations;

/// Resolve where a sign-in came from, without holding up the request that recorded it.
#[derive(Queueable)]
pub struct ResolveLoginLocation {
    pub login_log_id: i64,
    pub ip_address: String,
}

#[job(
    name = "logins.resolve_location",
    tries = 2,
    backoff = [30.seconds()],
    timeout = 30.seconds(),
)]
impl ResolveLoginLocation {
    pub async fn handle(self) -> laravel::Result<()> {
        login_locations::resolve(self.login_log_id, &self.ip_address).await
    }
}

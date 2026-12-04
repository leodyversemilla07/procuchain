use laravel::queue::{Queueable, job};

use crate::services::integrity_notifications;

#[derive(Queueable)]
pub struct SendIntegrityBreachDigest {
    pub lookback_days: i64,
}

#[job(name = "integrity.breach-digest", tries = 1, timeout = 5.minutes())]
impl SendIntegrityBreachDigest {
    pub async fn handle(self) -> laravel::Result<()> {
        integrity_notifications::send_daily_digest(self.lookback_days).await
    }
}

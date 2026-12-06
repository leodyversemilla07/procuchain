mod blockchain_audit;
mod blockchain_sync;
mod cache_cleanup;
mod inspire;
mod integrity_verify;
mod multichain;
pub mod multichain_node_health;
mod multichain_setup;
mod smartcontract_setup;
mod temp_cleanup;
mod workflow_defaults;

use laravel::config::Config;
use laravel::schedule::{self, Schedule};

use crate::config::services::IntegrityConfig;
use crate::jobs::integrity_breach_digest::SendIntegrityBreachDigest;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule, config: &Config) {
    schedule.use_cache("database");
    schedule.command("inspire").hourly();
    schedule
        .command("blockchain:sync")
        .hourly()
        .name("blockchain-sync")
        .without_overlapping()
        .on_one_runner();
    schedule
        .command("blockchain:audit --repair --source=scheduled")
        .every_six_hours()
        .name("blockchain-audit-repair")
        .without_overlapping()
        .on_one_runner();
    schedule
        .command("blockchain:audit --source=scheduled")
        .daily_at("06:00")
        .name("blockchain-audit-daily")
        .without_overlapping()
        .on_one_runner();
    schedule
        .command("temp:cleanup --hours=1")
        .hourly()
        .name("temp-cleanup")
        .without_overlapping()
        .on_one_runner();
    schedule
        .command("multichain:node-health --fix --notify")
        .every_six_hours()
        .name("multichain-node-health")
        .without_overlapping()
        .on_one_runner();
    schedule
        .command("cache:cleanup --hours=24")
        .daily_at("03:00")
        .name("cache-cleanup")
        .without_overlapping()
        .on_one_runner();

    let integrity = config.section::<IntegrityConfig>();
    if integrity.breach_digest_enabled {
        schedule
            .job(SendIntegrityBreachDigest { lookback_days: 1 })
            .daily_at(&integrity.breach_digest_time)
            .name("integrity-breach-digest")
            .without_overlapping()
            .on_one_runner();
    }
}

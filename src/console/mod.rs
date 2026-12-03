mod blockchain_sync;
mod inspire;
mod multichain;
mod workflow_defaults;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.use_cache("database");
    schedule.command("inspire").hourly();
    schedule
        .command("blockchain:sync")
        .hourly()
        .name("blockchain-sync")
        .without_overlapping()
        .on_one_runner();
}

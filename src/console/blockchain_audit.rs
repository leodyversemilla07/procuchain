use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::services::{integrity_notifications, integrity_repairs, integrity_verification, multichain::MultiChain};

/// Audit procurement mirror data against the blockchain and optionally repair breaches.
#[command("blockchain:audit")]
pub async fn audit(
    console: &mut Console,
    multichain: Inject<MultiChain>,
    #[arg(long)] pr: Option<String>,
    #[arg(long)] repair: bool,
    #[arg(long)] report: Option<String>,
    #[arg(long, default_value = "scheduled")] source: String,
) -> laravel::Result<()> {
    if let Some(run_id) = report {
        return display_report(console, &run_id).await;
    }

    let run_id = laravel::str::uuid().to_string();
    if repair {
        console.warn("[!] Auto-repair is ENABLED - breaches will be restored from the blockchain automatically.");
        console.new_line();
    }

    let counts = match pr.as_deref() {
        Some(pr_number) => {
            console.info(format!("Auditing PR: {pr_number}"));
            integrity_verification::verify_pr(&multichain, &run_id, &source, pr_number).await?
        }
        None => {
            console.info("Starting full blockchain integrity audit...");
            integrity_verification::verify_all(&multichain, &run_id, &source).await?
        }
    };
    let repairs = if repair {
        integrity_repairs::restore_run(&run_id, "system", &multichain).await?
    } else {
        integrity_repairs::RepairCounts::default()
    };

    console.new_line();
    console.info("Audit Summary");
    console.new_line();
    console.line(format!("  Run ID:     {run_id}"));
    console.line(format!("  Verified:   {} records", counts.verified));

    if counts.violations.is_empty() {
        console.new_line();
        console.success("  [OK] No breaches detected - mirror integrity verified.");
        return Ok(());
    }

    console.new_line();
    console.warn("  Breaches detected:");
    for (kind, count) in &counts.violations {
        console.line(format!(
            "    - {}: {count}",
            integrity_notifications::display_name(kind)
        ));
    }

    if repair {
        console.new_line();
        console.line(format!("  Restored:   {}", repairs.restored));
        console.line(format!("  Failed:     {}", repairs.failed));
    } else {
        console.new_line();
        console.line("  Run with --repair to auto-fix detected breaches.");
        console.line(format!(
            "  Run with --report={run_id} to view the full violation report."
        ));
    }

    Ok(())
}

async fn display_report(console: &mut Console, run_id: &str) -> laravel::Result<()> {
    let report = integrity_verification::generate_report(run_id).await?;

    console.info(format!("Integrity Violation Report - Run {run_id}"));
    console.new_line();
    console.line(format!("  Total violations: {}", report.total_violations));
    console.line(format!("  Critical:  {}", report.critical));
    console.line(format!("  High:      {}", report.high));
    console.line(format!("  Medium:    {}", report.medium));
    console.line(format!("  Low:       {}", report.low));
    console.new_line();
    console.line("  Recovery status:");
    console.line(format!("    Restored: {}", report.restored));
    console.line(format!("    Failed:   {}", report.failed));
    console.line(format!("    Pending:  {}", report.pending));

    if !report.by_type.is_empty() {
        console.new_line();
        console.line("  By type:");
        for (kind, count) in &report.by_type {
            console.line(format!(
                "    - {}: {count}",
                integrity_notifications::display_name(kind)
            ));
        }
    }

    Ok(())
}

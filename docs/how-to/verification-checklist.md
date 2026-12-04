# Verification Checklist

This checklist reflects the current Rust + Inertia codebase.

## Core Local Verification

```bash
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
npm run build
```

Runtime checks that need a configured environment:

```bash
cargo run -- multichain:check
cargo run -- route:list
cargo run -- schedule:list -v
cargo run -- list
```

## Before Merging a Feature

- run the targeted Rust test file, for example `cargo test --test integrity_breaches`
- run `cargo fmt --all` and `cargo clippy --all-targets -- -D warnings`
- run `npm run types:check` and `npm run check` if routes, shared props, or frontend code changed
- run `npm run build` if Inertia pages, assets, or the Vite config changed
- confirm scheduled work is registered with `cargo run -- schedule:list -v`
- confirm migrations are forward-only and `cargo run -- migrate:status` is clean

## Before Releasing

- verify MultiChain connectivity with `cargo run -- multichain:check`
- run `cargo run -- blockchain:audit` and confirm the mirror has no unexpected breaches
- run `cargo run -- multichain:node-health` and confirm peer stream subscriptions
- run `cargo run -- multichain:setup --check` and `cargo run -- smartcontract:setup --check` and confirm the streams, addresses, and filters are in place
- run `cargo run -- cache:cleanup --hours=24` and confirm the expired cache entries and stale sessions are gone
- verify dashboards and procurement lists render for expected roles
- verify report generation/export and document upload/viewing
- verify the admin integrity dashboard, blockchain explorer, and workflow configuration screens
- ensure a queue worker and the scheduler (`schedule:work` or cron-driven `schedule:run`) are running

## If You Need Historical Rollout Notes

See:

- [Implementation Summary](../archive/IMPLEMENTATION_SUMMARY.md)
- [Implementation Complete](../archive/IMPLEMENTATION_COMPLETE.txt)

Those files are archival references only.

# Quick Start

This guide gets a local ProcuChain instance running.

## Prerequisites

- Rust toolchain (stable, 2024 edition)
- Node.js 18+
- PostgreSQL
- A reachable MultiChain node with the application streams provisioned

## First Boot

1. Install dependencies.

```bash
cargo build
npm install
```

2. Configure the application.

```bash
copy .env.example .env
cargo run -- key:generate
```

Set the database URL and MultiChain RPC credentials in `.env`. If the
`laravel` CLI is installed, it is an alias for `cargo run --`, so
`laravel key:generate` works the same way.

3. Prepare the database and workflow configuration.

```bash
cargo run -- migrate --seed
cargo run -- workflow:sync-defaults
```

4. Check the blockchain connection and import existing chain data.

```bash
cargo run -- multichain:check
cargo run -- blockchain:sync
```

`multichain:check` only verifies connectivity. Streams and role addresses are
provisioned on the MultiChain side; the application does not create them.

5. Start the application.

```bash
npm run dev
```

This runs three processes together: the Rust server, a queue worker, and Vite.
To run them separately:

```bash
cargo run -- serve
cargo run -- queue:work
npm run dev:vite
```

## Local Verification

Run these checks after the first boot:

```bash
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
npm run build
```

## Common Daily Commands

```bash
npm run dev                 # server + queue worker + Vite
cargo test integrity        # targeted integrity tests
cargo run -- route:list      # registered routes
cargo run -- schedule:list -v
cargo run -- blockchain:audit
cargo run -- multichain:node-health
cargo run -- temp:cleanup --dry-run
```

## Scheduled Work

The scheduler runs these tasks in production. Keep a long-running
`cargo run -- schedule:work` process alive (or invoke `schedule:run` every
minute from cron):

| Task | Cadence |
|------|---------|
| `blockchain:sync` | hourly |
| `blockchain:audit --repair --source=scheduled` | every 6 hours |
| `blockchain:audit --source=scheduled` | daily at 06:00 |
| `temp:cleanup --hours=1` | hourly |
| `multichain:node-health --fix --notify` | every 6 hours |
| integrity breach digest | daily at `INTEGRITY_BREACH_DIGEST_TIME` (default `08:00`) |

Inspect the live schedule with:

```bash
cargo run -- schedule:list -v
```

## Fresh Local Reset

To reset the database and reseed it:

```bash
cargo run -- migrate:fresh --seed
cargo run -- workflow:sync-defaults
```

`migrate:fresh` only affects PostgreSQL. Blockchain data remains on the node;
run `cargo run -- blockchain:sync` to mirror it again.

## If the UI Looks Stale

- keep `npm run dev` running during development
- run `npm run build` if you need a production build
- clear application caches after configuration changes

```bash
cargo run -- cache:clear
```

## If MultiChain Looks Broken

Start with:

```bash
cargo run -- multichain:check
cargo run -- multichain:node-health
```

Then review:

- [Blockchain Schema](../reference/blockchain-schema.md)
- [Architecture](../explanation/architecture.md)

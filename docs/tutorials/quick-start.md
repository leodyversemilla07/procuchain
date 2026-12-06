# Quick Start

This guide gets a local ProcuChain instance running.

## Prerequisites

- Rust toolchain (stable, 2024 edition)
- Node.js 18+
- PostgreSQL
- A reachable MultiChain node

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

When PostgreSQL runs inside WSL, the address of the distribution changes on
every restart. Point the application at the current address instead of a
stale one:

```bash
wsl hostname -I                     # e.g. 172.27.172.42
# then set DATABASE_URL=postgres://procuchain@172.27.172.42/procuchain
```

A stable address is better for anything that outlives a shell session: give
PostgreSQL a fixed IP in WSL, or expose it through `localhost` with a port
proxy.

3. Prepare the database and workflow configuration.

```bash
cargo run -- migrate --seed
cargo run -- workflow:sync-defaults
```

4. Provision the blockchain and import the existing chain data.

```bash
cargo run -- multichain:setup
cargo run -- smartcontract:setup
cargo run -- blockchain:sync
```

`multichain:setup` creates the procurement streams, gives every role a
blockchain address, grants the permissions that role needs, and publishes the
registrations. `smartcontract:setup` deploys the smart filters that validate
the streams, and `--activate` turns them on. Both commands are idempotent, so
running them again is safe.

Use `cargo run -- multichain:setup --check` to verify connectivity without
changing anything, and `cargo run -- smartcontract:setup --check` to list the
filters the node already holds.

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
cargo run -- multichain:setup --check
cargo run -- smartcontract:setup --check
cargo run -- cache:cleanup --hours=24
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
| `cache:cleanup --hours=24` | daily at 03:00 |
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
cargo run -- smartcontract:setup --check
```

Then review:

- [Blockchain Schema](../reference/blockchain-schema.md)
- [Architecture](../explanation/architecture.md)

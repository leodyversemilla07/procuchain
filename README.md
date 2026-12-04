<p align="center">
  <h1>ProcuChain</h1>
  <p><strong>Public procurement, recorded on a blockchain.</strong></p>
</p>

ProcuChain is a full-stack procurement system for Philippine government
agencies. It follows the RA 12009 IRR procurement lifecycle, records every
procurement milestone on a [MultiChain](https://www.multichain.com/) node, and
mirrors that chain into PostgreSQL so the data stays queryable.

The backend is a [Laravel for Rust](https://laravel.com/rust) application; the
frontend is Inertia + React + TypeScript + Tailwind CSS.

## Stack

| Layer | Technology |
| --- | --- |
| Backend | Rust 2024, `laravel-rust` 0.2, Axum, SQLx |
| Frontend | Inertia v3, React, TypeScript, Tailwind CSS v4, Vite Plus, shadcn-style Base UI components |
| Database | PostgreSQL — operational state and the normalized chain mirror |
| Blockchain | MultiChain CE — immutable procurement records, file integrity data, and audit streams |
| Queue | Database-backed queue with retries and per-job blockchain status |
| Mail and push | Laravel mailables, database notifications, and VAPID web push |
| Observability | Sentry error reporting and OpenTelemetry traces over OTLP |

## Roles

`admin`, `bac_secretariat`, `bac_chairman`, and `hope` each get their own
dashboard, route surface, and permissions. Every role that writes to the
chain holds a blockchain address and a set of global and per-stream
permissions.

## Getting Started

```bash
cargo build
npm install
cp .env.example .env          # then fill in the database and MultiChain credentials
cargo run -- key:generate
cargo run -- migrate --seed
cargo run -- workflow:sync-defaults
cargo run -- multichain:setup  # create the streams, addresses, and permissions
cargo run -- smartcontract:setup
npm run dev                    # server + queue worker + Vite
```

The full walkthrough, including the scheduler and the reset procedure, lives in
the [Quick Start](docs/tutorials/quick-start.md).

## Everyday Commands

```bash
cargo run -- route:list          # the registered routes
cargo run -- schedule:list -v    # the scheduled tasks and their next run
cargo run -- blockchain:sync      # mirror the chain into PostgreSQL
cargo run -- blockchain:audit     # compare the mirror with the chain
cargo run -- multichain:node-health
cargo run -- cache:cleanup --hours=24
```

See the [Command Reference](docs/reference/commands.md) for the full list.

## Verification

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
```

The same gate runs in GitHub Actions on every push and pull request, and the
[Verification Checklist](docs/how-to/verification-checklist.md) adds the
runtime checks that need a configured environment.

## Documentation

The [documentation index](docs/index.md) follows the Diátaxis structure:

- **Tutorials** — [Quick Start](docs/tutorials/quick-start.md)
- **How-to** — [Verification Checklist](docs/how-to/verification-checklist.md)
- **Reference** — [Routes](docs/reference/routes.md), [Commands](docs/reference/commands.md), [Blockchain Schema](docs/reference/blockchain-schema.md), [Database Schema](docs/reference/database-schema.md), [Data Dictionary](docs/reference/data-dictionary.md), [Testing](docs/reference/testing.md)
- **Explanation** — [Architecture](docs/explanation/architecture.md), [Reporting Subsystem](docs/explanation/reporting-architecture.md)
- **Specification** — the [ProcuChain Specification Index](docs/spec/README.md)

## License

MIT. See [LICENSE.md](LICENSE.md).

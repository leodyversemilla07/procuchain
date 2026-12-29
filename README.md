<div align="center">
  <img src="public/logo.png" width="160" alt="ProcuChain logo" />

  # ProcuChain

  **Blockchain-backed procurement document management for Philippine government agencies.**

  [![CI](https://img.shields.io/github/actions/workflow/status/leodyversemilla07/procuchain/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/leodyversemilla07/procuchain/actions/workflows/ci.yml)
  [![Rust](https://img.shields.io/badge/Rust-1.99%2B-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
  [![Laravel for Rust](https://img.shields.io/badge/Laravel_for_Rust-0.7-FF2D20?style=flat-square&logo=laravel&logoColor=white)](https://laravel.com/rust)
  [![React](https://img.shields.io/badge/React-19-61DAFB?style=flat-square&logo=react&logoColor=black)](https://react.dev/)
  [![TypeScript](https://img.shields.io/badge/TypeScript-5.9-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
  [![PostgreSQL](https://img.shields.io/badge/PostgreSQL-18-4169E1?style=flat-square&logo=postgresql&logoColor=white)](https://www.postgresql.org/)
  [![MultiChain](https://img.shields.io/badge/MultiChain-CE-0B8A6E?style=flat-square)](https://www.multichain.com/)
  [![License: MIT](https://img.shields.io/badge/License-MIT-yellow?style=flat-square)](LICENSE.md)

  [Overview](#overview) • [Features](#features) • [Architecture](#architecture) • [Getting started](#getting-started) • [Commands](#commands) • [Testing](#testing-and-verification) • [Documentation](#documentation)
</div>

## Overview

ProcuChain is a full-stack procurement document management and workflow platform for Philippine government agencies, built around the **New Government Procurement Act (RA 12009)** and its Implementing Rules and Regulations. It gives Bids and Awards Committee (BAC) offices and the Head of the Procuring Entity (HOPE) one auditable path from procurement initiation through award, contract implementation, and completion.

Every governed write is published to a [MultiChain](https://www.multichain.com/) node and mirrored into PostgreSQL. **MultiChain is the authoritative ledger** for procurement records, file integrity, and audit history. **PostgreSQL holds operational state** (users, configuration, sessions, queues, notifications) and a normalized, queryable mirror that can be rebuilt or repaired from the chain.

> [!NOTE]
> ProcuChain prepares and preserves evidence for procurement publication, but it does not replace the mandatory use of PhilGEPS.

## Features

- **Guided procurement lifecycle** — 11 built-in procurement modes, including competitive bidding, small value procurement, direct contracting, and direct acquisition, with phase-aware stages (pre-procurement, procurement, post-procurement), optional or repeatable stages, and required and optional document checklists drawn from a catalog of 183 document types.
- **Stage-by-stage document management** — upload validation (up to 55 MB per request), document guides, completion checks, stage decisions, stage repetition, delivery details, corrections and correction history, and procurement archive/restore.
- **Immutable blockchain records** — queued jobs publish procurement metadata, documents, status history, events, corrections, archive flags, file content, and file metadata to MultiChain. Small files go to `file.data`; larger files are chunked across `file.chunks`.
- **Integrity verification and repair** — compares the PostgreSQL mirror against chain records at the hash, field, content, and existence levels. Admins can inspect breaches, repair individual violations or a whole PR from chain data, and track verification runs and reports.
- **Security and access control** — session authentication, email verification, password reset and confirmation, TOTP two-factor authentication with recovery codes, account lockout, login history, IP blocking, request throttling, security headers, and permission-backed role gates.
- **Dashboards, reporting, and ledgers** — role-specific dashboards, procurement lists and detail views, cross-role shared ledger, filtered keyword search, and report exports in CSV, JSON, and PDF.
- **Blockchain operations tools** — admin blockchain explorer, node network view, full chain sync, audit trail views, node health checks, and configurable smart filters that validate stream writes.
- **Notifications and operations** — email, in-app, and VAPID web push notifications with per-user preferences; a database queue worker; a scheduler for sync, audits, and cleanup; Sentry error reporting; and OpenTelemetry tracing over OTLP.

## Architecture

```mermaid
flowchart LR
    UI["Browser<br/>Inertia + React"] --> App["Laravel for Rust app"]
    App --> DB[("PostgreSQL<br/>state + normalized mirror")]
    App -->|reads / RPC| Chain[("MultiChain node<br/>authoritative streams")]
    App -->|dispatch jobs| Worker["Queue worker"]
    Worker -->|publish records and files| Chain
    Worker --> DB
    Worker --> Notify["Email, in-app, and web push"]
    Scheduler["Scheduler"] -->|sync, audits, cleanup| App
    Scheduler --> Worker
```

- **Request path:** Inertia pages call resource-oriented handlers, which authorize requests, delegate domain work to services under `src/services/`, and dispatch blockchain writes as queued jobs.
- **Chain path:** workers publish immutable records to MultiChain and update normalized mirror rows with transaction IDs and record hashes.
- **Verification path:** `blockchain:audit` compares mirror rows with chain data. Detected breaches are stored, notified according to policy, and can be restored from the chain. A full audit with auto-repair runs every six hours; a read-only audit runs daily at 06:00.
- **Workflow resolution:** active workflow and stage-document configuration in PostgreSQL wins per mode and stage; missing configuration falls back to the built-in defaults in `src/http/handlers/workflow-defaults.json`.
- **File staging:** uploads temporarily land in `temp/blockchain-uploads`; the hourly `temp:cleanup` task removes leftovers from failed jobs.

### Blockchain streams

The application publishes to 17 MultiChain streams:

| Group | Streams |
| --- | --- |
| Procurement | `procurement.metadata`, `procurement.documents`, `procurement.status`, `procurement.events`, `procurement.corrections`, `procurement.metadata.corrections`, `procurement.archive` |
| File storage | `file.data`, `file.metadata`, `file.chunks` |
| Identity and audit | `user.registrations`, `integrity.violations`, `audit.trail`, `document.access`, `user.login_sessions` |
| Configuration | `config.workflows`, `config.stage_docs` |

See the [Blockchain Schema](docs/reference/blockchain-schema.md) for payload fields and keys.

## Tech stack

| Layer | Technology |
| --- | --- |
| Backend | Rust 1.99+ (edition 2024), Laravel for Rust 0.7 (Axum, tokio-postgres), Tokio, mimalloc |
| Frontend | Inertia v3, React 19, TypeScript 5.9, Tailwind CSS v4, Vite Plus, Base UI and shadcn-style components (`base-nova`) |
| Database | PostgreSQL (CI uses PostgreSQL 18); the test harness uses in-memory SQLite |
| Blockchain | MultiChain CE over JSON-RPC with JavaScript stream and transaction filters |
| Queue and scheduling | Database-backed queue and scheduler by default; Redis and SQS drivers are available |
| Authentication and permissions | Laravel for Rust session auth with built-in two-factor authentication, `spatie-laravel-permission` 0.1.5 |
| Notifications | Laravel mailables, database notifications, VAPID web push via `sad-web-push` |
| Observability | Sentry 0.49 and OpenTelemetry traces exported over OTLP |
| Testing and CI | Rust integration tests with `#[laravel::test]`, Vite Plus frontend tests, GitHub Actions |

## Roles and permissions

The default permission seeder defines four roles, each with its own dashboard, routes, and permission set:

| Role | Surface and responsibilities |
| --- | --- |
| `admin` | Platform administration: users and invitations, locked accounts, login logs and blocked IPs, audit logs, integrity breaches and audit logs, blockchain explorer, network view, full blockchain sync, shared ledger, workflow and stage-document configuration, reports, and procurement views |
| `bac_secretariat` | Procurement initiation, stage document uploads and validation, completion checks, stage skip/repeat actions, stage decisions, delivery details, corrections, archive/restore, reports, and shared ledger |
| `bac_chairman` | Oversight dashboard, procurement list/detail views, reports, shared ledger, and seeded approval permissions |
| `hope` | Oversight dashboard, procurement list/detail views, reports, shared ledger, and seeded approval permissions |

Authorization uses Spatie-compatible role and permission tables exposed to Inertia as `auth.roles`, `auth.permissions`, and `auth.can`. Admin modules require the matching permission; the blockchain explorer, network view, and full sync additionally require the `admin` role. For existing databases, `cargo run -- db:seed permissions` creates missing roles and permissions and backfills users from `users.role` only when they have no role assignments.

## Getting started

### Prerequisites

- **Rust 1.99+** with the stable toolchain (edition 2024; pinned in `rust-toolchain.toml`)
- **Node.js** `^22.18.0 || ^24.11.0 || >=26.0.0` with npm (CI uses Node 24)
- **PostgreSQL** (CI uses PostgreSQL 18)
- A reachable **MultiChain CE** node with RPC credentials and admin access for initial provisioning
- Optional: Redis, SQS, Resend, Sentry, an OTLP collector, and VAPID keys for web push

> [!TIP]
> If the `laravel` CLI is installed, it is an alias for `cargo run --`; every backend command below can be run as `laravel <command>`.

### First boot

1. **Install dependencies.**

   ```bash
   cargo build
   npm install
   ```

2. **Configure the environment.** Copy `.env.example` to `.env`, generate an application key, and set at least `DATABASE_URL` and the `MULTICHAIN_*` RPC credentials.

   ```bash
   cp .env.example .env          # PowerShell: Copy-Item .env.example .env
   cargo run -- key:generate
   ```

   If PostgreSQL runs inside WSL, its IP can change on each restart. Point `DATABASE_URL` at the current address from `wsl hostname -I`, or give PostgreSQL a fixed address or local port proxy.

3. **Prepare the database and workflow configuration.**

   ```bash
   cargo run -- migrate --seed
   cargo run -- workflow:sync-defaults
   ```

4. **Provision the MultiChain node and import existing chain data.** Both setup commands are idempotent. `smartcontract:setup` deploys the filters but does not enable them; run it again with `--activate` to approve them on their streams.

   ```bash
   cargo run -- multichain:setup
   cargo run -- smartcontract:setup
   cargo run -- smartcontract:setup --activate
   cargo run -- blockchain:sync
   ```

   Use `multichain:setup --check` and `smartcontract:setup --check` to inspect the node without changing anything.

5. **Start the development stack.** This runs the Rust server, queue worker, and Vite watcher together. Open `APP_URL` (default `http://localhost:8000`).

   ```bash
   npm run dev
   ```

   To run the processes separately:

   ```bash
   cargo run -- serve
   cargo run -- queue:work
   npm run dev:vite
   ```

> [!WARNING]
> `smartcontract:setup` only deploys the filters. Run `smartcontract:setup --activate` to enable them; deployed but inactive filters do not validate stream writes.

> [!IMPORTANT]
> `migrate --seed` runs the default development seeder, creating `test@example.com` (`admin`), `secretariat@example.com` (`bac_secretariat`), `chairman@example.com` (`bac_chairman`), and `hope@example.com` (`hope`), all with the password `password`. Never use these demo accounts in production. For a real deployment, run `migrate`, seed only permissions with `cargo run -- db:seed permissions`, and onboard users through invitations.

## Configuration

All settings live in `.env`; see [`.env.example`](.env.example) for every variable, default, and comment.

| Area | Key variables | Notes |
| --- | --- | --- |
| Application | `APP_NAME`, `APP_ENV`, `APP_KEY`, `APP_DEBUG`, `APP_URL` | `APP_URL` controls the local server address |
| Database | `DB_CONNECTION`, `DATABASE_URL` | PostgreSQL is the primary database |
| Sessions, cache, queue | `SESSION_DRIVER`, `CACHE_STORE`, `QUEUE_CONNECTION`, `REDIS_URL`, `DB_QUEUE_*`, `SQS_*` | Database drivers are the default; Redis and SQS are optional |
| MultiChain | `MULTICHAIN_RPC_HOST`, `MULTICHAIN_RPC_PORT`, `MULTICHAIN_RPC_USERNAME`, `MULTICHAIN_RPC_PASSWORD`, `MULTICHAIN_CHAIN_NAME`, `MULTICHAIN_USE_SSL`, `MULTICHAIN_TIMEOUT`, `MULTICHAIN_AUDIT_STREAMS_ENABLED`, `MULTICHAIN_NETWORK_NODES_JSON` | `MULTICHAIN_AUDIT_STREAMS_ENABLED` publishes document access, config, and login-session audit streams. `MULTICHAIN_NETWORK_NODES_JSON` is a single-quoted JSON array for the network view; leave it empty for a single node |
| Mail and support | `MAIL_MAILER`, `MAIL_FROM_ADDRESS`, `MAIL_SUPPORT_EMAIL`, `RESEND_API_KEY` | `MAIL_MAILER=log` writes mail to the log in local development |
| Web push | `VAPID_PUBLIC_KEY`, `VAPID_PRIVATE_KEY`, `VAPID_SUBJECT` | Required for browser push notifications |
| Integrity alerts | `INTEGRITY_BREACH_EMAIL_ENABLED`, `INTEGRITY_BREACH_DIGEST_ENABLED`, `INTEGRITY_BREACH_DIGEST_TIME`, `INTEGRITY_BREACH_COOLDOWN_HOURS`, `INTEGRITY_BREACH_MIN_SEVERITY` | Controls per-breach email, daily digest, cooldowns, and severity threshold |
| Observability | `LOG_CHANNEL`, `LOG_LEVEL`, `SENTRY_DSN`, `OTEL_SERVICE_NAME`, `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT`, `OTEL_EXPORTER_OTLP_TRACES_HEADERS` | Sentry and OTLP tracing are optional |
| Frontend rendering | `INERTIA_SSR` | Enables Inertia server-side rendering |

## Running and operations

For a production build, compile the frontend assets and the Rust binary, then run the web server as a long-lived process:

```bash
npm ci
npm run build
cargo build --release

cargo run --release -- serve          # HTTP server; health check at /up
cargo run --release -- queue:work     # blockchain publishing, notifications, verification jobs
cargo run --release -- schedule:work  # runs due scheduled tasks every minute
```

You can also invoke the compiled binary directly instead of `cargo run --release --`. If you run the scheduler through cron, call `schedule:run` every minute instead of keeping `schedule:work` alive. To enable Inertia SSR, build with `npm run build:ssr`, set `INERTIA_SSR=true`, and keep `npm run ssr` running.

> [!NOTE]
> Keep `resources/blockchain/filters` available alongside the deployed application. `smartcontract:setup` reads the JavaScript filter sources from that directory.

### Scheduled tasks

The schedule is defined in `src/console/mod.rs`. Inspect it with `cargo run -- schedule:list -v`.

| Task | Cadence |
| --- | --- |
| `inspire` | Hourly |
| `blockchain:sync` | Hourly |
| `blockchain:audit --repair --source=scheduled` | Every 6 hours |
| `blockchain:audit --source=scheduled` | Daily at 06:00 |
| `temp:cleanup --hours=1` | Hourly |
| `multichain:node-health --fix --notify` | Every 6 hours |
| `cache:cleanup --hours=24` | Daily at 03:00 |
| Integrity breach digest job | Daily at `INTEGRITY_BREACH_DIGEST_TIME` (default 08:00), when enabled |

## Commands

### Backend commands

| Command | Purpose |
| --- | --- |
| `cargo run -- route:list` | List registered routes |
| `cargo run -- schedule:list -v` | Show scheduled tasks and their next run |
| `cargo run -- migrate` | Run pending migrations |
| `cargo run -- migrate --seed` | Migrate and run the development seeder |
| `cargo run -- db:seed permissions` | Seed roles and permissions and backfill missing role assignments |
| `cargo run -- workflow:sync-defaults` | Create missing default workflow and stage-document configuration without overwriting custom rows |
| `cargo run -- multichain:check` | Check MultiChain RPC connectivity and print the chain name and protocol |
| `cargo run -- multichain:setup` | Create streams, role addresses, and permissions, and publish user registrations |
| `cargo run -- smartcontract:setup` | Deploy smart filters; supports `--check`, `--activate`, and `--deactivate` |
| `cargo run -- multichain:node-health` | Check peer stream subscriptions; supports `--fix` and `--notify` |
| `cargo run -- blockchain:sync` | Mirror procurement records from MultiChain into PostgreSQL |
| `cargo run -- blockchain:audit` | Audit the mirror against the chain; supports `--pr`, `--repair`, and `--report` |
| `cargo run -- integrity:verify` | Run verification without repairs; supports `--actor` |
| `cargo run -- cache:cleanup` | Delete expired cache entries and locks and stale sessions; supports `--hours` |
| `cargo run -- temp:cleanup` | Remove orphaned temporary uploads; supports `--hours` and `--dry-run` |

See the [Command Reference](docs/reference/commands.md) for flags, permission commands, and details.

### Frontend scripts

| Script | Purpose |
| --- | --- |
| `npm run dev` | Start the Rust server, queue worker, and Vite together |
| `npm run dev:server`, `npm run dev:queue`, `npm run dev:vite` | Run each development process separately |
| `npm run build` | Build production frontend assets |
| `npm run build:ssr` | Build client assets and the SSR bundle |
| `npm run ssr` | Run the Inertia SSR server |
| `npm run types:check` | Type-check the frontend |
| `npm run check` | Lint and format-check with Vite Plus |
| `npm run check:fix` | Apply lint and formatting fixes |
| `npm run test` | Run frontend tests with Vite Plus |

## Project structure

```text
src/
  app.rs                  Application configuration, migrations, auth, middleware, providers
  routes/                 Web, API, and broadcast channel routes
  http/
    handlers/             Resource-oriented request handlers
    middleware/           Inertia shared props, role guard, security headers, blocked-IP check
  services/               Workflow, chain sync, integrity, reports, notifications, explorer, ledger
  jobs/                   Queued publishers, stage transitions, verification, and digests
  models/                 Database models, factories, and policies
  console/                Console commands and scheduled tasks
  config/                 Typed environment-backed configuration
  mail/                   Mailables
  notifications/          Web push notifications
database/
  migrations/             Forward-only migrations
  seeders/                Development and permission seeders
resources/
  js/                     Inertia pages, layouts, components, hooks, types, and utilities
  blockchain/filters/     MultiChain stream and transaction filter sources
  views/                  Inertia root template and email templates
docs/                     Diátaxis guides, reference docs, specifications, and NGPA summaries
tests/                    Rust integration tests and frontend tests
public/                   Static assets, logo, favicon, and service worker
```

## Testing and verification

Run the full local gate before opening a pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run test
npm run types:check
npm run check
npm run build
```

Targeted test runs are supported as well:

```bash
cargo test integrity
cargo test --test integrity_breaches
cargo test --test multichain_node_health_command
```

The test harness in `src/testing.rs` uses in-memory SQLite, sync queues, in-memory cache and sessions, log mail, and disabled OpenTelemetry and SSR. MultiChain RPC calls are faked in tests rather than sent to a live node. GitHub Actions runs the same checks in two jobs: **Rust** (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` with a PostgreSQL 18 service) and **Frontend** (`npm ci`, type check, lint/format check, tests, and production build on Node 24).

See the [Testing Guide](docs/reference/testing.md) and [Verification Checklist](docs/how-to/verification-checklist.md) for runtime checks and troubleshooting.

## Documentation

| Area | Documents |
| --- | --- |
| Start here | [Documentation index](docs/index.md), [Quick Start](docs/tutorials/quick-start.md), [Verification Checklist](docs/how-to/verification-checklist.md) |
| Reference | [Routes](docs/reference/routes.md), [Commands](docs/reference/commands.md), [Blockchain Schema](docs/reference/blockchain-schema.md), [Database Schema](docs/reference/database-schema.md), [Data Dictionary](docs/reference/data-dictionary.md), [Testing](docs/reference/testing.md) |
| Explanation | [Architecture](docs/explanation/architecture.md), [Reporting Subsystem](docs/explanation/reporting-architecture.md) |
| Specification | [Specification index](docs/spec/README.md) — target platform specification covering product, platform, compliance, lifecycle, domain model, architecture, acceptance criteria, and verification ledger |
| Legal reference | [NGPA Rules](docs/ngpa/README.md) — secondary summaries of RA 12009 IRR Rules I–XXIII; verify against official issuances |
| History | [Legacy PHP Parity](docs/reference/legacy-php-parity.md) — what was ported from the legacy Laravel PHP application |

## Troubleshooting

| Issue | What to try |
| --- | --- |
| The UI looks stale or Vite reports a missing manifest | Keep `npm run dev` running, or run `npm run build` for production assets |
| MultiChain calls fail | Run `cargo run -- multichain:check`, `cargo run -- multichain:node-health`, and `cargo run -- smartcontract:setup --check` |
| Smart filters are deployed but not blocking invalid writes | Run `cargo run -- smartcontract:setup --activate` |
| Reports or dashboards show no procurement data | Run `cargo run -- blockchain:sync` to refresh the PostgreSQL mirror |
| PostgreSQL in WSL is unreachable | Refresh `DATABASE_URL` with `wsl hostname -I`, or configure a fixed IP or port proxy |
| Configuration changes are not taking effect | Run `cargo run -- cache:clear`, and confirm the queue worker and scheduler are running |
| A local reset is needed | Run `cargo run -- migrate:fresh --seed`, then `cargo run -- workflow:sync-defaults` and `cargo run -- blockchain:sync`; the chain itself is unchanged |

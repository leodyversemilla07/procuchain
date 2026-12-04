# ProcuChain Architecture

This document describes the current runtime architecture of ProcuChain.

Related documents:

- [Quick Start](../tutorials/quick-start.md)
- [Route Reference](../reference/routes.md)
- [Blockchain Schema](../reference/blockchain-schema.md)
- [Database Schema](../reference/database-schema.md)
- [Reporting Subsystem](reporting-architecture.md)

## System Overview

```mermaid
graph TD
    Browser["Browser / Inertia React UI"] --> App["Laravel for Rust Application"]
    App --> PostgreSQL["PostgreSQL"]
    App --> Queue["Database Queue Workers"]
    App --> MultiChain["MultiChain RPC"]
    Queue --> MultiChain
    App --> Mail["Email / In-App Notifications"]
```

The application uses PostgreSQL for mutable operational state and normalized
mirror tables. MultiChain is the immutable source of truth for procurement
records and file integrity data.

**Key design principle:** the configured MultiChain node is authoritative.
PostgreSQL rows are a queryable mirror and can be rebuilt or repaired from the
chain.

## Core Runtime Layers

### Web Layer

- `src/routes/web.rs`, `src/routes/api.rs`, and `src/routes/channels.rs` define
  the route surface.
- Inertia pages live under `resources/js/pages`.
- Handlers under `src/http/handlers/` stay thin and delegate to services for
  workflow, publishing, reporting, dashboard assembly, integrity, and admin
  operations.
- Middleware under `src/http/middleware/` supplies shared Inertia props, auth
  context, and application-wide request behavior.

### Application Services

The backend uses focused service modules under `src/services/`:

- **`workflow`** — Resolves active workflow stages and document requirements
  from admin configuration, falling back to built-in mode definitions.
- **`integrity_verification`** — Verifies normalized mirror rows against
  MultiChain data. Supports full audits, PR-scoped audits, record-hash checks,
  stale-violation resolution, and verification reports.
- **`integrity_repairs`** — Restores mirror rows from chain data, resolves
  pending violations, and removes unauthorized rows.
- **`integrity_notifications`** — Sends per-breach notifications and the daily
  digest to admins, the BAC chairman, and HOPE, honoring recipient preferences,
  severity thresholds, and cooldowns.
- **`blockchain_sync`** — Imports MultiChain streams into normalized PostgreSQL
  tables.
- **`multichain`** — Wraps MultiChain RPC calls with configured credentials and
  per-node clients.
- **`shared_ledger`** — Builds the cross-role ledger view and detects
  intentionally purged or resyncing nodes.
- **`reports`** — Generates report data, CSV/PDF exports, and filtered keyword
  search.
- **`dashboard_analytics`**, **`notifications`**,
  **`notification_preferences`**, **`audit_logs`**, **`login_logs`**,
  **`two_factor`**, and **`record_hash`** support the remaining product areas.

### Background Jobs

Queued jobs under `src/jobs/` handle blockchain writes, stage transitions,
audit-log publishing, user registration publishing, integrity verification,
and the breach digest. The queue uses the database driver by default.

### Persistence Split

**PostgreSQL stores:**

- users, roles, sessions, cache, jobs, and failed jobs
- workflow and stage-document configuration
- notifications, push subscriptions, and invitation records
- security/audit records such as `audit_logs`, `user_login_logs`,
  `blocked_ips`, and `integrity_audit_logs`
- normalized mirror tables: `procurements`, `procurement_stages`,
  `procurement_documents`, `procurement_events`,
  `procurement_metadata_corrections`, `procurement_archives`, and
  `blockchain_files`
- `integrity_violation_logs` for breach review and repair state

**MultiChain stores:**

- procurement metadata and status history
- procurement documents and events
- correction streams
- archive flags
- file content and metadata
- user registration records
- integrity and audit trail records

## Workflow Definition Resolution

Workflow/document rules are resolved in one place:

```mermaid
graph LR
    Caller["Handler / Service"] --> Workflow["services::workflow"]
    Workflow --> DB["Active DB configuration"]
    Workflow --> Defaults["Built-in mode definitions"]
```

Resolution order:

1. active `procurement_workflow_configs` rows
2. active `stage_document_configs` rows
3. built-in mode, stage, and document defaults

Admin overrides win per procurement mode and stage; missing configuration falls
back to the built-in definitions.

## Procurement Flow

Typical document upload/completion flow:

1. BAC Secretariat opens a stage page through an Inertia route.
2. The handler gathers procurement details, stage rules, and document
   requirements.
3. Request validation and workflow/document services enforce the stage rules.
4. Write actions dispatch blockchain publishing or stage-transition jobs.
5. Jobs publish immutable records to the relevant MultiChain streams.
6. Handlers and services read the normalized mirror tables, with chain data as
   the fallback authority.

## File Storage Model

Files are stored on-chain:

| Stream | Purpose |
|--------|---------|
| `File.data` | Raw file payloads for small files |
| `File.chunks` | Chunked payloads and chunk metadata for large files |
| `File.metadata` | File metadata, hash, storage method, and retrieval references |
| `procurement.documents` | Procurement-facing document records pointing to file storage |

The canonical file key is generated when the document is published and includes
procurement number, phase, stage, document type, timestamp, and hash fragment.
Uploads temporarily land in `temp/blockchain-uploads`; the hourly
`temp:cleanup` command removes stale leftovers.

## Integrity Verification System

The integrity system ensures data consistency between PostgreSQL and the chain:

```mermaid
graph TD
    Page["Integrity Breaches Page"] --> Job["RunIntegrityVerification"]
    Job --> Service["integrity_verification"]
    Service --> Blockchain["MultiChain (source of truth)"]
    Service --> Mirror["PostgreSQL mirror tables"]
    Service --> Violations["integrity_violation_logs"]
    Service --> Notify["integrity_notifications"]
    Notify --> Mail["Email / in-app notifications"]
```

**Automatic verification:** the admin integrity page queues a verification job
and polls its status. Scheduled work also runs an audit with auto-repair every
six hours and a read-only audit daily at 06:00.

**Breach detection layers:**

1. **Record hash** — was a mirror row modified since the last sync?
2. **Field-level diff** — which fields differ from the chain record?
3. **Authoritative content comparison** — does the projected chain payload
   match the mirror?
4. **Existence checks** — detect rows missing from either side.

**Breach types:**

- `hash_mismatch` — stored record hash does not match the current mirror data
- `content_mismatch` — field values differ from the chain record
- `user_address_tampered` — the user identity anchor differs from chain data
- `unauthorized_record` — mirror row has no matching chain record
- `row_deleted` — chain record has no matching mirror row

Repairs are admin-only. Supported violations can be restored from chain data,
either individually or scoped to a PR; unsupported tampering is marked for
manual review. Per-breach notifications honor a configurable email toggle,
minimum severity, and cooldown. When the digest is enabled, a daily summary is
sent at `INTEGRITY_BREACH_DIGEST_TIME` (default `08:00`).

## Security Model

Security controls are layered:

- session-based authentication and password reset flows
- email verification and two-factor authentication
- single-role authorization (`admin`, `bac_secretariat`, `bac_chairman`,
  `hope`) enforced by handler policies
- account lockout, login logging, and blocked-IP tooling
- request throttling on sensitive and write-heavy routes
- explicit shared Inertia auth payloads through `HandleInertiaRequests`
- immutable chain records for status, document, and event history

## Dashboard, Reporting, and Search

- Dashboards aggregate procurement data per role and degrade gracefully when
  the chain is unavailable.
- Reporting and search are implemented by `src/http/handlers/reports.rs` and
  `src/services/reports.rs`.
- Search is filtered keyword search, not embeddings or vector retrieval.

## Frontend Structure

Frontend code is organized around:

- `resources/js/pages` — route-bound Inertia pages
- `resources/js/components` — reusable UI components
- `resources/js/layouts` — role-aware layouts
- `resources/js/routes` and `resources/js/wayfinder` — route helpers used by the
  frontend

Build and type-check the frontend with:

```bash
npm run types:check
npm run check
npm run build
```

## Operational Commands

```bash
# Check MultiChain connectivity
cargo run -- multichain:check

# Sync workflow defaults
cargo run -- workflow:sync-defaults

# List routes and scheduled work
cargo run -- route:list
cargo run -- schedule:list -v

# Audit the mirror; add --repair to restore breaches automatically
cargo run -- blockchain:audit
cargo run -- blockchain:audit --repair

# Audit one procurement
cargo run -- blockchain:audit --pr PR-2026-001

# Inspect a previous run
cargo run -- blockchain:audit --report <run-id>

# Check peer node subscriptions; add --fix to re-subscribe
cargo run -- multichain:node-health --fix --notify

# Remove stale temporary uploads
cargo run -- temp:cleanup --hours=1

# Sync normalized tables from chain
cargo run -- blockchain:sync
```

## Architectural Boundaries

When extending the application:

1. **Keep handlers thin** — delegate to services.
2. **Route workflow/document lookups** through `services::workflow`.
3. **Write chain records through jobs/services**, not ad hoc handler RPC calls.
4. **Treat PostgreSQL as operational state** and **MultiChain as immutable
   procurement state**.
5. **Keep mirror rows repairable** — any new mirror table should participate in
   integrity verification and sync.
6. **Keep long-running work queued**, and register recurring work in
   `src/console/mod.rs`.

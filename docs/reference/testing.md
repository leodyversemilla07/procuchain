# Testing Guide

This document describes the current verification surface for ProcuChain.

## Test Stack

- Rust integration tests under `tests/`, built with the framework's `#[laravel::test]` attribute
- Rust unit tests colocated with the code where useful
- frontend unit and component tests under `tests/frontend/`, run with Vite Plus
- browser end-to-end smoke tests under `tests/e2e/`, run with Playwright
- TypeScript type checking for the Inertia/React frontend
- Vite Plus checks for formatting and linting

Each integration test file compiles as its own test binary. Shared test-app setup
lives in `src/testing.rs`; subsystem test helpers come from
`laravel::testing::prelude::*`.

## Current Defaults

`src/testing.rs` builds the test application with safe overrides, including:

- in-memory cache, session, feature, and workflow stores
- `sync` queue and `log` mail transport unless a test fakes them
- low bcrypt rounds for fast authentication tests
- database refresh between tests
- disabled OpenTelemetry and Inertia SSR

Database-backed tests use the PostgreSQL connection from `.env`/`.env.testing`.
MultiChain RPC calls are faked with `laravel::http::client::fake()`.

The Playwright smoke suite runs against the production frontend build (`public/build`)
and a Rust server on `127.0.0.1:8765` (override with `E2E_PORT`). It resets and seeds
an isolated SQLite database at `procuchain.e2e.sqlite` before starting, so it never
touches your local development database. The suite needs Chromium installed with
`npx playwright install chromium` and `public/hot` absent while it runs.

Playwright starts a fake MultiChain RPC server (`tests/e2e/support/fake-multichain-rpc.mjs`)
on `127.0.0.1:4876` (override with `E2E_RPC_PORT`) and points the app at it with
`MULTICHAIN_RPC_HOST` and `MULTICHAIN_RPC_PORT`, so no live node is required. The fake
keeps streams in memory and supports publishing, listing, and reading stream items,
including uploaded document bytes for integrity verification. The E2E environment also
uses `QUEUE_CONNECTION=sync` so queued blockchain jobs run inline without a worker, and
disables audit stream publishing (`MULTICHAIN_AUDIT_STREAMS_ENABLED=false`).

The browser specs cover login and lockout, two-factor authentication (including invalid
and replayed codes), the setup dialog viewport fit, procurement creation, document
upload, integrity verification, and mobile viewport navigation. Playwright runs specs
alphabetically with one worker against the seeded database, so each spec should create
the records it depends on or use distinct seeded users.

## Day-to-Day Commands

### Backend

```bash
cargo test
cargo test integrity
cargo test --test integrity_breaches
cargo test --test multichain_node_health_command
```

### Frontend and Tooling

```bash
npm run test
npm run types:check
npm run check
npm run check:fix
npm run build
npm run build:ssr
npm run test:e2e
```

Run a single Playwright spec after building with `npx playwright test tests/e2e/two-factor.e2e.ts`.

### Rust Formatting and Lints

```bash
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

## Test Patterns

- HTTP feature tests use `app.get`, `app.post`, and `acting_as` for authorization flows.
- Subsystems are replaced with fakes such as `laravel::mail::fake()`,
  `laravel::queue::fake()`, `laravel::storage::fake("local")`, and `client::fake()`.
- Console commands are exercised with `app.command("name --flag")` and its
  assertion helpers.
- Jobs, listeners, and scheduled logic should be tested directly when their
  behavior is not already covered through an HTTP or command test.

## Recommended Verification Strategy

Use the smallest relevant scope first.

Examples:

- handler or middleware change -> targeted feature test file
- service or command change -> targeted integration test plus a direct unit test if useful
- route or shared prop change -> `npm run types:check` plus the relevant Rust test
- frontend page change -> `npm run test`, `npm run check`, `npm run types:check`, and `npm run build`
- docs-only change -> no test run required; optionally verify commands with
  `cargo run -- route:list` or `cargo run -- list`

## Minimal Safe Verification Set

For a typical feature or refactor PR:

```bash
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
npm run test
npm run types:check
npm run check
npm run build
```

## Troubleshooting

### Tests Reach for MultiChain

Tests that exercise blockchain code should fake the HTTP client first:

```rust
let http = client::fake().with("127.0.0.1:4786/", json!({
    "result": [],
    "error": null
}));
```

Use `http.assert_sent` and `http.assert_sent_count` to verify RPC calls instead
of relying on a live node.

### Vite Manifest Errors During Manual Testing

Run one of:

```bash
npm run dev
npm run build
```

### Tests Cannot Connect to PostgreSQL

Ensure the database from `.env`/`.env.testing` exists and is reachable. The
framework refreshes the schema for each test, so the configured user needs
create/drop privileges.

### Playwright Browser or Build Is Missing

Run `npx playwright install chromium` to download the browser, and use
`npm run test:e2e` (or run `npm run build` first) so the tests run against fresh
built assets instead of the Vite dev server.

# Route Reference

This document summarizes the current route surface of ProcuChain.

The route inventory was generated from:

```bash
cargo run -- route:list --json
```

Current snapshot: 193 routes.

## Route Families

| Family | Count | Purpose |
| --- | ---: | --- |
| Public and shared authenticated routes | 33 | marketing pages, auth-adjacent pages, notifications, files, PDF viewer, verification, corrections, blockchain job polling |
| Authentication | 20 | login, password reset, email verification, two-factor challenge, invitations |
| Settings | 16 | profile, password, 2FA, appearance, push/email notification preferences |
| BAC Secretariat | 44 | dashboard, list/detail views, stage pages, document guides, completion checks, validation, reporting |
| BAC Chairman | 9 | dashboard, procurement list/detail views, reporting |
| HOPE | 9 | dashboard, procurement list/detail views, reporting |
| Admin | 62 | dashboard, reports, explorer, audit logs, users, invitations, workflow config, stage docs, security and integrity tools |

Counts include redirect routes and fallbacks registered by the framework.

## Public Routes

Defined in `src/routes/web.rs`:

- `/`
- `/about`
- `/team`
- `/contact`
- `/privacy`
- `/terms`
- `/workflow`
- invitation acceptance routes

## Authentication Routes

Defined by `auth::guest_routes` and the two-factor handlers in
`src/http/handlers/`:

- `login`
- `forgot-password`
- `reset-password`
- `two-factor-challenge`
- `email/verify`
- `logout`

Authentication uses the framework's session guard configured in `src/app.rs`,
with custom login/logout handlers for lockout tracking and auditing.

## Settings Routes

All under `src/http/handlers/settings.rs`:

- `settings/profile`
- `settings/password`
- `settings/push-notification`
- `settings/email-notification`
- `settings/notification-preferences`
- `settings/appearance`
- `settings/two-factor`

These are authenticated routes.

## Shared Authenticated Routes

- notifications page and mark-as-read actions
- file download and PDF viewer routes
- procurement blockchain job polling
- procurement/document verification routes
- reporting and search routes
- procurement correction history/check routes
- shared ledger routes per role

Additional role restrictions apply to:

- procurement correction submission
- document correction pages/actions
- procurement archive/restore actions
- admin integrity, security, and configuration screens

## Reports and Search

Reporting endpoints are role-prefixed:

- `GET /admin/reports`, `POST /admin/reports/generate`,
  `POST /admin/reports/export`, `POST /admin/reports/search`
- the same four routes exist under `/bac-secretariat`, `/bac-chairman`, and
  `/hope`

Search is filtered keyword search. The route naming remains from the original
feature rollout.

## BAC Secretariat Routes

Prefix: `/bac-secretariat`

Key capabilities:

- dashboard
- procurement list/detail pages
- procurement initiation page and commands
- pre-procurement, procurement-phase, and post-procurement stage pages and
  commands
- document guides, completion checks, upload validation, and uploads
- reporting

Write-heavy blockchain routes are protected by request throttling and role
policies.

## BAC Chairman Routes

Prefix: `/bac-chairman`

- dashboard
- procurement list/detail
- shared ledger
- reporting

## HOPE Routes

Prefix: `/hope`

- dashboard
- procurement list/detail
- shared ledger
- reporting

## Admin Routes

Prefix: `/admin`

Admin modules include:

- dashboard
- audit log
- procurement list/detail views
- integrity breaches, repairs, and audit reports
- user management and invitations
- login logs, blocked IPs, and account lockout management
- read-only blockchain explorer and network view
- workflow configuration
- stage document configuration
- reports and shared ledger

## Source Files

The route surface is split across:

- `src/routes/web.rs`
- `src/routes/api.rs`
- `src/routes/channels.rs`

Handlers live under `src/http/handlers/`. When a route changes, update the
frontend route helpers under `resources/js/routes/` and regenerate any generated
artifacts through the project's existing frontend tooling instead of editing
generated files directly.

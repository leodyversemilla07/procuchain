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

Every admin module is reachable only by an account that holds the matching
Spatie permission, except the platform tools — the blockchain explorer, the
node network view, and the full blockchain sync — which additionally require
the `admin` role through the `ensure_role` middleware in
`src/http/middleware/role_guard.rs`. The legacy PHP application applied the
same rule with its `role:admin` route middleware.

### The Node Network View

The node network view shows the nodes of the deployment. The topology follows
`MULTICHAIN_NETWORK_NODES_JSON`:

- empty — the deployment runs the local node alone, and the view shows one
  node without edges;
- one or more entries — every entry becomes a node of the topology. Each entry
  needs an `id`, a `name`, a `role`, an `ip`, a `private_ip`, a `p2p_port`,
  and a `rpc_port`. A duplicated `id` is ignored, and the first entry of that
  id wins.

The value is single quoted, because the `.env` parser strips double quotes
from an unquoted value:

```dotenv
MULTICHAIN_NETWORK_NODES_JSON='[{"id":"admin","name":"Primary Node","role":"Administrator","ip":"10.0.0.1","private_ip":"10.0.0.1","p2p_port":6835,"rpc_port":4786}]'
```

A single node sits in the middle of the canvas, two nodes stand on either
side, and three or more nodes form a circle.

## Source Files

The route surface is split across:

- `src/routes/web.rs`
- `src/routes/api.rs`
- `src/routes/channels.rs`

Handlers live under `src/http/handlers/`. The frontend has no generated route
helpers: pages use literal paths and the URLs passed to Inertia as props. When a
route changes, update both the handler and every page or component that links to
it.

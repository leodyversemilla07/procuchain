# Reporting and Search Architecture

This document covers the reporting subsystem only.

Important naming note: parts of the codebase and docs still use the label
"semantic search", but the current implementation is filtered keyword search
over procurement data. It is not vector search and it does not use embeddings.

## Route Surface

Reporting is role-prefixed:

- `GET /admin/reports`
- `POST /admin/reports/generate`
- `POST /admin/reports/export`
- `POST /admin/reports/search`
- the same four routes under `/bac-secretariat`, `/bac-chairman`, and `/hope`

All routes require authentication and the role-specific `ReportsPolicy` checks.

## Main Components

```mermaid
graph TD
    Page["Inertia reports page"] --> Handler["reports handler"]
    Handler --> Service["services::reports"]
    Service --> Mirror["PostgreSQL procurement mirror"]
```

## Responsibilities

### `src/http/handlers/reports.rs`

- renders the reports page
- validates request input through `ReportRequest`
- authorizes the actor with `ReportsPolicy`
- delegates generation, export, and search

### `src/services/reports.rs`

- builds `ReportFilters` from month/quarter/year/date-range input
- queries active procurements from the normalized mirror
- applies keyword, status, stage, mode, category, and date filters
- assembles summary and time-series payloads
- exports CSV, JSON, and a minimal PDF

## Data Flow

1. User opens the reports page for their role.
2. The page submits filter/search criteria.
3. The handler validates the request and authorizes the actor.
4. `services::reports` loads active procurements from the mirror tables.
5. The service returns summary cards, distributions, time-series data, result
   rows, or an export file.
6. The frontend renders the response and allows export.

## Filters

Current reporting/search filters include:

- keyword query
- month
- quarter
- year
- explicit date range
- status
- stage
- procurement mode
- category

## Exports

Current export formats:

- CSV
- JSON
- PDF

## Operational Constraints

- report output depends on the normalized procurement mirror being populated by
  `blockchain:sync`
- reports are generated on demand
- the "semantic search" name is legacy and should not be interpreted as
  AI-based retrieval

## Recommended Extension Points

If you extend this subsystem:

- keep request validation in the `#[laravel::input]` struct
- keep filtering/aggregation in `src/services/reports.rs`
- read procurement data from the mirror through model queries rather than
  issuing ad hoc RPC calls in handlers
- preserve the role-prefixed route surface so each role's frontend keeps working

# Database Schema

This document summarizes the PostgreSQL schema used by ProcuChain.

## Overview

PostgreSQL stores mutable application state and the normalized procurement
mirror. MultiChain remains authoritative for immutable procurement history and
file integrity records.

At a high level, PostgreSQL is responsible for:

- identity and access management
- workflow/document configuration
- the normalized procurement mirror used by pages, reports, and integrity checks
- notifications and user preferences
- queues, cache, and sessions
- security, audit, and integrity review records

## Core Application Tables

### `users`

Primary application users.

Important fields include:

- `name`
- `email`
- `password`
- `role` (`admin`, `bac_secretariat`, `bac_chairman`, `hope`, or null)
- `blockchain_address`
- account lockout fields
- two-factor fields
- notification preference fields

This table links application identities to role-based blockchain addresses.

Role checks are performed directly against `users.role` through policies in
`src/models/`.

### `user_invitations`

Invitation-based onboarding records, including the invited email, role, token,
expiry, and acceptance state.

### `procurement_workflow_configs`

Admin-managed workflow definitions per procurement mode.

Key columns:

- `procurement_mode`
- `display_name`
- `description`
- `stages`
- `optional_stages`
- `is_active`
- `updated_by`

### `stage_document_configs`

Admin-managed document requirements per stage and procurement mode.

Key columns:

- `stage`
- `procurement_mode`
- `stage_display_name`
- `required_documents`
- `optional_documents`
- `is_active`
- `updated_by`

These two configuration tables are the first lookup layer for
`services::workflow`.

## Normalized Procurement Mirror

These tables are populated by `blockchain:sync` and verified against chain data
by the integrity subsystem:

- `procurements`
- `procurement_stages`
- `procurement_documents`
- `procurement_events`
- `procurement_document_corrections`
- `procurement_metadata_corrections`
- `procurement_archives`
- `blockchain_files`

Each mirror row carries the transaction identifiers and record hash needed to
detect drift from MultiChain. They are a queryable cache, not the source of
truth.

## Integrity and Audit Tables

- `integrity_audit_logs` — detected breaches, field differences, severity,
  recovery status, and verification run identifiers
- `audit_logs` — application audit records
- `user_login_logs` — successful and failed login history
- `blocked_ips` — IP-level access blocks
- `document_views` — document access tracking

## Notification and User Preference Tables

- `notifications`
- `push_subscriptions`
- `user_invitations`

These support in-app notifications, stored browser push subscriptions, and
invitation-based user onboarding.

## Framework Infrastructure Tables

- `migrations`
- `jobs`
- `job_batches`
- `failed_jobs`
- `sessions`
- `cache`
- `cache_locks`

The application uses database-backed queue, cache, and session infrastructure in
normal operation.

## What Is Not in PostgreSQL

MultiChain remains authoritative for:

- procurement metadata
- status history
- document metadata
- events
- corrections
- archive records
- file content and metadata
- user registration records
- integrity and audit trail records

## How Schema and Runtime Interact

Important runtime relationships:

- `users.blockchain_address` ties application users to chain permissions and
  audit identity
- workflow configuration tables override built-in defaults through
  `services::workflow`
- notifications, invitations, and security tables power admin and settings screens
- queue/cache/session tables support asynchronous blockchain publishing and UI
  responsiveness
- integrity tables drive the admin breach dashboard, repair flows, and reports

## Related Documents

- [Architecture](../explanation/architecture.md)
- [Blockchain Schema](blockchain-schema.md)
- [Route Reference](routes.md)

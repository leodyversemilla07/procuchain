# Blockchain Schema

This document describes the current application-facing MultiChain streams used by ProcuChain.

## Overview

ProcuChain uses MultiChain as the immutable record of:

- procurement metadata
- procurement documents
- workflow status transitions
- audit events
- correction history
- archive flags
- file storage metadata and content

Application code should normally access chain data through services under `src/services/` and publishers under `src/jobs/` rather than raw RPC calls.

## Stream Catalog

| Stream | Purpose | Typical Key | Written By |
| --- | --- | --- | --- |
| `procurement.metadata` | core procurement records | `pr_number` | `PublishProcurement` |
| `procurement.documents` | procurement-facing document records | `pr_number` | `PublishProcurementDocument` |
| `procurement.status` | workflow and stage status history | `pr_number` | document/decision/transition jobs |
| `procurement.events` | audit/event log | composite key from `pr_number` and title | document/decision/transition jobs |
| `procurement.corrections` | document correction trail | `pr_number` | `PublishProcurementDocumentCorrection` |
| `procurement.metadata.corrections` | procurement metadata corrections | `pr_number` | `PublishProcurementCorrection` |
| `procurement.archive` | archive/restore flags | `pr_number` | archive flows |
| `file.data` | raw small-file payloads | normalized `data_key` | `PublishProcurementDocument` |
| `file.metadata` | file metadata and retrieval references | normalized `data_key` | `PublishProcurementDocument` |
| `file.chunks` | chunk payloads and chunk metadata for large files | `<data_key>_chunk_<index>` | `PublishProcurementDocument` |
| `user.registrations` | published user identity anchors | `user_id` | `PublishUserRegistration` |
| `integrity.violations` | integrity breach records | violation identifier | `integrity_repairs` |
| `audit.trail` | append-only audit records | audit log identifier | `PublishAuditLog` |

## `procurement.metadata`

Immutable procurement header data.

Common fields:

- `pr_number`
- `app_reference`
- `title`
- `description`
- `abc_amount`
- `funding_source`
- `category`
- `procurement_mode`
- `office`
- `end_user`
- `delivery_location`
- `delivery_date`
- `delivery_term_days`
- `prepared_by`
- `bac_resolution_number`
- `bac_resolution_date`
- `philgeps_reference`
- `philgeps_posting_date`
- `approved_by`
- `approval_date`
- `status`
- `user_id`
- `created_at`

## `procurement.documents`

Immutable procurement document records. These are the business-facing document entries used by procurement pages and verification flows.

Common fields:

- `pr_number`
- `procurement_title`
- `user_address`
- `stage`
- `status`
- `document_type`
- `file_key`
- `file_name`
- `file_size`
- `mime_type`
- `hash`
- `data_txid`
- `metadata_txid`
- `uploaded_by`
- `timestamp`
- `description`
- `stage_metadata`

Notes:

- the stream key is currently the procurement number, not the file key
- `file_key` points into the blockchain file storage structure
- the actual bytes live in `file.data` or `file.chunks`

## `procurement.status`

Immutable workflow history.

Common fields:

- `pr_number`
- `procurement_title`
- `stage`
- `current_status`
- `previous_status`
- `user_address`
- `timestamp`
- `metadata`

This stream is the durable source for stage and status progression history.

## `procurement.events`

Immutable event log for procurement activity.

Common fields:

- `pr_number`
- `procurement_title`
- `stage`
- `event_type`
- `category`
- `severity`
- `details`
- `document_count`
- `user_address`
- `timestamp`
- `metadata`

Current publisher behavior uses a composite-style key:

```text
<pr_number>_<sanitized_procurement_title>
```

Consumers should not depend on the stream key alone for filtering. The JSON payload is the durable contract.

## Correction Streams

### `procurement.corrections`

Used for document-level corrections. Common fields include:

- `pr_number`
- `procurement_title`
- `original_txid`
- `original_document_hash`
- `correction_type`
- `action`
- `reason`
- `corrected_by`
- `user_address`
- `timestamp`
- `corrected_metadata`

### `procurement.metadata.corrections`

Used for procurement metadata corrections. Common fields include:

- `pr_number`
- `procurement_title`
- `correction_type`
- `reason`
- `corrected_by`
- `user_address`
- `timestamp`
- `original_*`
- `corrected_*`

## `procurement.archive`

Archive/restore history for procurement records.

Common fields:

- `pr_number`
- `archived`
- `archived_by`
- `archived_at`
- `reason`

## File Storage Streams

ProcuChain uses lowercase file stream names. MultiChain resolves names case-insensitively, so `file.chunks` addresses the existing stream even when the node lists it as `File.chunks`. The explorer displays the lowercase name. Existing stream items and transaction IDs do not need to be migrated.

### `file.data`

Stores raw hex-encoded content for smaller files in a single publish operation.

Key:

- normalized `data_key` derived from the canonical `file_key`

### `file.metadata`

Stores the retrieval and integrity metadata for a file.

Common fields:

- `filename`
- `file_key`
- `data_txid`
- `data_key`
- `mime_type`
- `size`
- `hash`
- `storage_method`
- `stored_at`
- additional metadata such as `pr_number`, `stage_id`, `phase`, `document_type`

### `file.chunks`

Stores large files in chunked form.

Current behavior:

- each chunk is written with key `<data_key>_chunk_<index>`
- chunk metadata is written with key `<data_key>_chunk_<index>_meta`
- metadata tracks `chunk_index`, `total_chunks`, `chunk_hash`, and `chunk_size`

## Address and Permission Model

Role-scoped blockchain addresses are provisioned on the MultiChain side and
stored on `users.blockchain_address` for:

- `admin`
- `bac_secretariat`
- `bac_chairman`
- `hope`

The Rust application verifies and publishes records using those addresses, but
it does not create streams or grant MultiChain permissions. Those are node-level
setup steps.

## Operational Notes

- `multichain:check` verifies RPC connectivity; it does not provision streams
- `multichain:node-health` verifies peer stream subscriptions and can re-subscribe
  dropped streams with `--fix`
- `workflow:sync-defaults` affects PostgreSQL workflow tables, not blockchain streams
- `blockchain:sync` imports chain records into the normalized PostgreSQL mirror
- after clearing local chain data, stream counts will be zero until new procurements are created

## Source of Truth in Code

Useful implementation references:

- `src/jobs/` — publishers for procurement, documents, users, corrections, and audit logs
- `src/services/blockchain_sync.rs` — chain-to-mirror import
- `src/services/integrity_verification.rs` — chain-to-mirror verification
- `src/services/shared_ledger.rs` — cross-stream ledger reads
- `src/services/multichain.rs` — RPC client and stream helpers

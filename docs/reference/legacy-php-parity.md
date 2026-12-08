# Legacy PHP to Rust Parity Audit

This audit compares the last Laravel PHP application (`2deb4923^`, commit
`1387a16d`) with the current Laravel for Rust application. The PHP checkout was
read from a git worktree of that commit; `docs/archive/PROCUCHAIN_SOURCE_DOCS.md`
is a frozen copy of the same source.

The goal is to answer two questions:

1. Which frontend modules existed only for the PHP application and can be
   removed?
2. Which legacy features were actually ported, and which were not?

## Verdict

The procurement workflow, document storage and correction, integrity
verification and repair, authentication and account security, notifications,
reports, shared ledger, blockchain explorer, and admin surfaces are ported.
Route handlers, services, jobs, policies, schema, and tests all have Rust
equivalents.

The port is not a literal one-to-one translation. The Rust application
consolidates many small PHP services and handler strategies, replaces the
legacy SQL mirror with normalized read models, publishes audit events to
MultiChain streams instead of a local audit table, and uses framework auth for
password reset and email verification.

Two runtime reductions are intentional and visible:

- The legacy on-demand "verify only" endpoint was consolidated into
  "verify and repair". The legacy UI already used only the combined action.
  Operators still have a verify-only path through `integrity:verify`.
- The RPC circuit breaker of the legacy monitoring service is not ported.
  MultiChain has no circuit breaker of its own, so the breaker was an
  application-side wrapper that is not worth the extra state. The explorer
  keeps the node probe, the queue metrics, and the document metrics of the
  health tab; the breaker state, its recovery window, and the manual reset
  route are gone.

One-off repair, migration, and debug commands were not ported. They are listed
under [Console commands](#console-commands).

## Inventory

| Area | Legacy PHP | Rust | Notes |
| --- | ---: | ---: | --- |
| Route registrations | 169 | 150 | Framework routes add the remainder of the 193-route published surface. |
| Controllers / handler modules | 43 concrete controllers | 37 handler modules | Several PHP controllers split into focused Rust sub-resources. |
| Services | 85 classes | 21 modules | Consolidated by domain; see [Services](#services). |
| Jobs | 3 queued jobs, 6 handler strategies, 1 temp-file trait | 13 queue jobs | Publish jobs replace the generic write job and its strategies. |
| Console commands | 17 | 11 | Missing commands are repair/migration/debug utilities. |
| Policies | 10 | 16 | Rust adds document, invitation, and integrity policies. |
| Models | 20 | 19 domain models | Framework-managed sessions replace `UserSession`. |
| Migrations | 24 | 30 committed | Rust also adds the permission tables in the current tree. |
| Seeders | 6 | 2 + `workflow:sync-defaults` | Legacy mass-data and production-user seeders are not development fixtures. |
| Tests | 129 PHP test files | 56 files, 225 tests | Feature tests cover each route family. |
| Frontend modules | 315 TS/TSX modules | 274 | 64 unreachable modules removed, 23 ported back. |

## Routes

All role dashboards, procurement lists and details, stage pages, document
upload/validation/completion, corrections, verification, archives, reports,
notifications, files, PDF viewer, settings, user management, invitations,
security, integrity, explorer, network, and workflow configuration routes have
Rust equivalents.

The intentional route differences are:

| Legacy route | Rust route | Status |
| --- | --- | --- |
| `POST /admin/integrity-breaches/verify` | `POST /admin/integrity-breaches/verify-and-repair` | Consolidated. The legacy UI already called only verify-and-repair. |
| `GET /documents/corrections/{id}` | `GET /procurements/{pr_number}/corrections` plus the document correction sheet | Redesigned into the procurement corrections page. |
| `POST /documents/{fileKey}/verify` | `POST /documents/verify/{*file_key}` | Path changed; unused by both frontends. |
| `POST /bac-secretariat/upload-bidding-documents` | None | Legacy route returned `410 Gone`; removed. |
| `GET /errors/{status}` | None | Local-only error preview; the Inertia `error` page remains. |
| `GET /settings` (redirect) | `GET /settings` (page) | Equivalent destination. |

Every other legacy route has a matching Rust route under
`src/routes/web.rs`.

## Controllers and handlers

| Legacy controller | Rust handler |
| --- | --- |
| `AdminDashboardController`, `BacChairmanDashboardController`, `BacSecretariatDashboardController`, `HopeDashboardController`, `BaseDashboardController` | `dashboard.rs` |
| `AccountLockoutController` | `locked_accounts.rs` |
| `AuditLogController` | `audit_logs.rs` |
| `BlockchainExplorerController` | `blockchain_explorer.rs` |
| `BlockchainJobStatusController` | `blockchain_jobs.rs` |
| `BlockchainNodeController` | `blockchain_network.rs` |
| `DocumentCorrectionController`, `DocumentVerificationController` | `procurement_document_corrections.rs`, `procurement_verification.rs` |
| `DocumentDownloadController` | `document_downloads.rs` |
| `LoginHistoryController` | `login_logs.rs`, `blocked_ips.rs` |
| `NotificationController` | `notifications.rs` |
| `PdfViewerController` | `pdf_viewer.rs` |
| `ProcurementCorrectionController` | `procurement_corrections.rs` |
| `ProcurementListController` | `procurements.rs` |
| `ReportController` | `reports.rs` |
| `SharedLedgerController` | `shared_ledger.rs` |
| `UserManagementController` | `users.rs` |
| `WorkflowController` | `workflow.rs` |
| `Admin\IntegrityBreachController` | `integrity_breaches.rs`, `integrity_repairs.rs` |
| `Admin\ProcurementWorkflowConfigController` | `workflow_configs.rs` |
| `Admin\StageDocumentConfigController` | `stage_document_configs.rs` |
| `Admin\SyncBlockchainController` | `blockchain_sync.rs` |
| `Admin\UserInvitationController` | `user_invitations.rs` |
| `Auth\AcceptInvitationController` | `invitations.rs` |
| `Auth\AuthenticatedSessionController`, password reset, email verification | `auth.rs`, `email_verification.rs`, `two_factor.rs` |
| `Procurement\ProcurementArchiveController` | `procurement_archives.rs` |
| `Procurement\ProcurementInitiationController` | `procurement_initiation.rs`, `procurement_documents.rs` |
| `Procurement\ProcurementStageController` | `procurement_documents.rs`, `procurement_stage_actions.rs`, `procurement_stage_decisions.rs`, `procurement_stage_repetitions.rs`, `procurement_delivery_details.rs` |
| `Settings\*` | `settings.rs`, `two_factor.rs` |

## Services

| Domain | Legacy services | Rust replacement |
| --- | --- | --- |
| Procurement workflow | `ProcurementWorkflowService`, `ProcurementStageTransitionService`, `ProcurementActionService`, `Procurement\*` (13), `ModeAwareDocumentRequirementsService`, `ModeAwareDocumentValidationService`, `StageDocumentRequirementsService`, `StageDocumentConfigService` | `workflow.rs`, procurement handlers, `workflow_configs.rs`, `stage_document_configs.rs` |
| Procurement data and search | `ProcurementDataService`, `ProcurementFetcherService`, `ProcurementFormatterService`, `ProcurementDetailService`, `ProcurementListAggregatorService`, `ProcurementSearchService` | `procurements.rs`, `reports.rs` |
| Blockchain RPC and storage | `BlockchainRpcClient`, `BlockchainMonitoringService`, `BlockchainRecordSyncService`, `BlockchainStorageService`, `BlockchainStreamReader`, `BlockchainSyncService`, `DirectDbSyncService`, `NormalizedTableSyncService`, `MirrorSyncOrchestrator`, `NodePurgeDetector`, `LedgerEntryBuilder`, `BlockchainAddressResolverService`, `Blockchain\FileLifecycleManager`, `Blockchain\FileUploader`, `Blockchain\FileRetriever` | `multichain.rs`, `blockchain_monitoring.rs`, `blockchain_sync.rs`, `blockchain_network.rs`, `shared_ledger.rs`, `publish_*` jobs |
| Integrity | `IntegrityVerificationService`, `Integrity\*` (11) | `integrity_verification.rs`, `integrity_repairs.rs`, `integrity_notifications.rs`, `record_hash.rs` |
| Documents and verification | `DocumentValidationService`, `Verification\*` (10), `PdfViewerService` | `procurement_documents.rs`, `procurement_verification.rs`, `pdf_viewer.rs`, `document_downloads.rs` |
| Login and account security | `LoginLoggerService`, `LoginAnalyticsService`, `GeoLoginAnomalyService`, `DeviceDetectionService`, `AccountLockoutService`, `BlockedIpService` | `login_logs.rs`, `login_locations.rs`, `account_lockout_notifications.rs`, `auth.rs` |
| Dashboard and analytics | `DashboardService`, `DashboardCacheService`, `AdminAnalyticsService`, `Dashboard\ModeAnalyzer`, `Dashboard\StatisticsCalculator` | `dashboard.rs`, `dashboard_analytics.rs` |
| Notifications | `NotificationService`, `NotificationPreferenceService`, publisher services | `notifications.rs`, `notification_preferences.rs`, `notifications/web_push.rs`, `mail.rs` |
| Reports | `ReportGenerationService`, `ProcurementSearchService` | `reports.rs` |
| Shared ledger | `SharedLedgerService` | `shared_ledger.rs` |
| Users and invitations | `UserService`, `UserRegistrationService` | `users.rs`, `invitations.rs`, `user_invitations.rs` |
| Audit and cache | `AuditLogService`, `BlockchainAuditTrailService`, `CacheStrategyService` | `audit_logs.rs`, `audit_streams.rs`, framework cache |

The Rust modules are not stubs. They are exercised through the feature tests,
with representative coverage in `tests/reports.rs`, `tests/shared_ledger.rs`,
`tests/integrity_verification_index.rs`, `tests/procurement_stage_actions.rs`,
and `tests/workflow.rs`.

## Jobs

| Legacy job or strategy | Rust job |
| --- | --- |
| `BlockchainWriteJob` | `publish_procurement`, `publish_procurement_document`, `publish_procurement_document_correction`, `publish_procurement_correction`, `publish_procurement_decision`, `publish_delivery_details`, `publish_user_registration`, `publish_audit_log`, `publish_audit_stream` |
| `CorrectionHandler`, `DocumentUploadHandler`, `ProcurementInitiationHandler`, `ProcurementUpdateHandler`, `StageCompletionHandler`, `StageTransitionHandler` | Actions above plus `transition_procurement_stage` |
| `IntegrityBreachDigestJob` | `integrity_breach_digest` |
| `RunIntegrityVerificationJob` | `run_integrity_verification` |
| `HandlesTempFiles` | `temp:cleanup` command and the `blockchain_files` model |
| Login location resolution in `LoginLoggerService` | `resolve_login_location` |

## Console commands

| Legacy command | Rust status |
| --- | --- |
| `blockchain:audit` | Migrated. |
| `blockchain:sync` | Migrated. |
| `cache:cleanup` | Migrated. |
| `integrity:verify` | New. Runs the verification job without the repair step for operators. |
| `temp:cleanup` | Migrated. |
| `multichain:node-health` | Migrated. |
| `multichain:setup` | Migrated. |
| `smartcontract:setup` | Migrated. |
| `workflow:sync-defaults` | Migrated. |
| `inspire` | Migrated. |
| `multichain:check` | Rust equivalent of the connectivity/debug commands. |
| `blockchain:audit-trail` | No CLI. The audit trail is published to `audit.*` streams and shown in the integrity audit log pages. |
| `blockchain:repair {pr}` | Covered by `blockchain:audit --repair` and the admin repair actions. |
| `blockchain:sync-normalized`, `blockchain:sync-table` | Consolidated into `blockchain:sync`. |
| `status:correct` | Dropped. The current workflow writes status transitions directly. |
| `permission:status` | Dropped. Roles and permissions are seeded and exercised by `tests/permissions.rs`. |
| `blockchain:query-docs` | Dropped debug command. Document metadata is available in the UI. |
| `email:resend-verification` | No CLI. `POST /email/verification-notification` still resends the link. |
| `users:sync-production` | Dropped one-time production migration utility. |
| `debug:node-rpc` | Covered by `multichain:check`. |

Scheduled tasks match the legacy schedule: blockchain sync hourly, audit with
repair every six hours, audit-only daily at 06:00, node health every six hours,
temp cleanup hourly, plus the digest and cache cleanup.

## Events, mail, and notifications

The PHP application used four events and four listeners for account lock,
account unlock, suspicious login, and invitations. The Rust application calls
the notification services directly from the account-lockout, login-location,
and invitation flows. Behavior is preserved; the event indirection is not.

| Legacy notification or mail | Rust |
| --- | --- |
| `AccountLockedMail`, `AccountUnlockedMail` | `AccountLockedEmail`, `AccountUnlockedEmail` |
| `NewLocationLoginAlert` | `NewLocationLoginAlertEmail` |
| `UserInvitationMail` | `UserInvitationEmail` in `src/mail.rs` |
| `AuditEventNotification` | `AuditEventEmail` |
| `BlockchainJobFailedNotification` | `BlockchainJobFailedEmail` |
| `IntegrityBreachNotification` | `IntegrityBreachEmail` and the digest email |
| `ProcurementCorrectionSubmitted` | `ProcurementCorrectionSubmittedEmail` |
| `ProcurementStageNotification` | `ProcurementStageUpdatedEmail` |
| `ResetPasswordNotification` | Framework password reset mail |
| `VerifyEmailNotification` | Framework email verification mail |

Database notifications and web push are implemented by `notifications.rs` and
`notifications/web_push.rs`; preferences are stored per event type by
`notification_preferences.rs`.

## Authorization

| Legacy policy | Rust policy |
| --- | --- |
| `AuditLogPolicy` | `AuditLogPolicy` |
| `BlockchainPolicy` | `BlockchainExplorerPolicy`, `BlockchainSyncPolicy`, `BlockchainNetworkPolicy`, `SharedLedgerPolicy` |
| `DashboardPolicy` | Role checks in `dashboard.rs` |
| `DocumentPolicy` | `ProcurementDocumentPolicy`, `ProcurementDocumentCorrectionPolicy`, download and verification checks |
| `LoginLogPolicy` | `LoginLogPolicy`, `BlockedIpPolicy` |
| `NotificationPolicy` | Per-user ownership checks in `notifications.rs` |
| `ProcurementPolicy` | `ProcurementPolicy` |
| `ReportPolicy` | `ReportsPolicy` |
| `SettingsPolicy` | `SettingsPolicy`, `UserInvitationPolicy` |
| `UserPolicy` | `UserManagementPolicy`, `AccountLockPolicy`, `UserInvitationPolicy` |

Rust adds `IntegrityViolationLogPolicy` for audit and repair actions. All 16
policy structs are used by handlers; there is no policy that exists only as a
declaration.

## Models and schema

| Legacy model or table | Rust model or table |
| --- | --- |
| `Procurement`, `ProcurementStage`, `ProcurementDocument`, `ProcurementEvent` | Same names in `src/models/` and `database/migrations/` |
| `ProcurementArchive`, `ProcurementCorrection`, `ProcurementMetadataCorrection` | `procurement_archive`, `procurement_metadata_correction` |
| `ProcurementDocument` corrections | `procurement_document_correction` |
| `ProcurementWorkflowConfig`, `StageDocumentConfig` | Same names |
| `User`, `UserInvitation`, `UserLoginLog`, `BlockedIp` | Same names |
| `DocumentViewLog`, `DocumentAccess` | `document_view_log` / `document_views` |
| `File` | `blockchain_file` / `blockchain_files` |
| `IntegrityViolationLog` | `integrity_violation_log` |
| `AuditLog` | `audit_log` |
| `BlockchainAuditLog` | Published to MultiChain `audit.*` streams |
| `UserSession` | Framework `sessions` table |
| `ProcurementWorkflowConfig`, `StageDocumentConfig` seed data | `workflow:sync-defaults` |
| Legacy `procurement_mirror` / `procurement_records` | Dropped; normalized read models replace the mirror |

The legacy permission tables were added to the Rust schema in the current tree
and are backed by `spatie-laravel-permission`.

## Authorization

The Rust application reads and writes the same Spatie tables as the PHP
application: `roles`, `permissions`, `model_has_roles`, `model_has_permissions`,
and `role_has_permissions`, all on the `web` guard, with the account morph type
stored as `App\Models\User` so grants survive the port unchanged. The
`permissions` seeder reproduces the legacy `RoleAndPermissionSeeder` matrix
exactly, including the admin role holding every permission except
`create procurement`.

Authorization itself moved from PHP's route-level `role:` middleware to
Laravel's policy style, where a handler asks for an ability and the policy
resolves it against the account's Spatie grants:

```rust
user.authorize(UserManagementPolicy::manage, ()).await?;
```

Two consequences are visible:

- A custom role or a direct permission grant authorizes a page, which the PHP
  application could not express because it only knew four role names.
- The admin platform tools — the blockchain explorer, the node network view,
  and the full blockchain sync — keep the legacy rule and require the `admin`
  role through the `ensure_role` middleware, because the permissions behind
  them (`view blockchain transactions`, `publish to blockchain`) are also held
  by the BAC Secretariat.

`database/audits/authorization_parity.sql` compares a legacy database with the
Rust schema using aggregate counts only, inside a read-only transaction.

## Seeders and defaults

| Legacy seeder | Rust equivalent |
| --- | --- |
| `DatabaseSeeder` | `database()` in `database/seeders/mod.rs` |
| `RoleAndPermissionSeeder` | `permissions()` in `database/seeders/permissions.rs` |
| `ProcurementWorkflowConfigSeeder`, `StageDocumentConfigSeeder` | `workflow:sync-defaults` |
| `UserSeeder` | Four test users in the default seeder |
| `MassDataSeeder` | Not ported; development-only fixture data |

## Frontend

The current frontend no longer contains the PHP-only Wayfinder runtime, the
generated `@/actions` controllers, or the handwritten `resources/js/routes`
helpers. Those were removed in `c958612c` when routing was aligned with the Rust
starter kit.

The remaining dead code was identified with a static import graph rooted at
`resources/js/app.tsx` and every `resources/js/pages/**` page. The graph found
64 unreachable modules in the Rust tree; all were removed:

| Category | Count | Examples |
| --- | ---: | --- |
| Unused `components/ui` primitives | 20 | `accordion`, `carousel`, `command`, `drawer`, `menubar`, `slider` |
| Legacy procurement and stage-upload components | 9 | `stage-upload/*` except `delivery-details-panel.tsx`, `workflow-progress-indicator` |
| Admin widgets for removed views | 6 | `health-tab`, `mirror-status-tab`, `revision-tree`, `locked-accounts-*` |
| Starter-kit and generic components | 13 | `app-header`, `appearance-dropdown`, `calendar-28`, `people-input`, `seo` |
| Hooks | 5 | `use-stage-actions` (broken `@/actions` imports), `use-locked-accounts`, `use-verification` |
| Layouts | 3 | `app-header-layout`, `auth-card-layout`, `auth-split-layout` |
| Libraries, type shims, and utilities | 8 | `stage-upload`, `stage-action-map`, `seo-utils`, `utils/dashboard` |

Running the same graph against the PHP tree at `1387a16d` separates code that
was already unused from capabilities that the PHP application actually exposed:

| Classification | Count |
| --- | ---: |
| Unreachable in the PHP tree as well | 43 |
| Reachable in the PHP tree, unreachable in the Rust tree | 21 |

The 21 modules in the second row were parity gaps rather than dead code. All
of them are ported back now:

| Area | Ported modules | What the port restores |
| --- | --- | --- |
| Blockchain explorer | `health-tab.tsx`, `mirror-status-tab.tsx` | Node Status shows RPC, queue, and document health alongside a permission-gated Inertia partial reload of the PostgreSQL mirror. The legacy JSON endpoint still works. The mirror shows the latest recorded finding rather than treating its timestamp as proof of a completed audit or verification. The circuit-breaker state and its manual reset are not ported; see [Verdict](#verdict). |
| Locked accounts | `locked-accounts-filter-bar.tsx`, `locked-accounts-table.tsx`, `use-locked-accounts.tsx` | The page has the PHP filter bar, lock statistics, activity insights, and the account table. |
| Integrity audit logs | `revision-tree.tsx` | The breach detail page renders the revision lineage of the changed record. |
| User management | `user-login-history-sheet.tsx` | The per-user login-history sheet is available from the row actions of the user table and the mobile card list. |
| BAC Secretariat stage upload | `components/procurement/stage-upload/*` (6 modules), `components/procurement/workflow-progress-indicator.tsx`, `hooks/use-stage-actions.ts`, `lib/stage-action-map.ts`, `lib/stage-upload.ts`, `types/document-guide.ts` | The stage page has the workflow progress panel, the per-document upload areas, the upload and completion confirmations, and the completion footer. The stage endpoints are resolved from the phase in `use-stage-actions.ts` instead of the removed Wayfinder runtime. |
| Shared page helpers | `components/heading.tsx`, `utils/dashboard.ts` | The settings layout uses the shared heading again, and the dashboard formats stage names, user names, deduplicates the recent procurements, and shows the error state on every card. |
| Notifications | `components/ui/item.tsx` | The notification list uses the shared item primitive again. |

The other 43 modules were already unreachable in the PHP tree, so removing
them did not change any user-visible behavior.

`resources/js/pages/error.tsx` is intentionally kept: it is the Inertia error
page rendered by the framework. `components/procurement/stage-upload/delivery-details-panel.tsx`
is kept because the live stage-upload page uses it.

After the cleanup and the ports back the Rust graph contains 274 modules. Every
module is reachable from `resources/js/app.tsx` and `resources/js/pages/**`;
`resources/js/lib/navigation.test.ts` is the root of its own test graph. There
are no broken imports. The npm packages used only by the removed primitives
(`cmdk`, `embla-carousel-react`, `vaul`, and `react-resizable-panels`) were
uninstalled.

## Verification

Frontend:

```bash
npm run types:check
npm run check
npm run test
npm run build
```

Rust:

```bash
cargo test
cargo clippy --all-targets
cargo fmt --check
```

The frontend checks pass. The Rust suite contains 225 tests across the 56 files
in `tests/`; the feature tests are the evidence for the route and service
parity above.

## Follow-ups

- The 21 PHP-reachable UI modules listed in the frontend parity table are
  ported back. The next frontend step is a component test suite: the sidebar
  navigation is covered by `resources/js/lib/navigation.test.ts`, the other
  pages are only covered by the type checker and the build.
- The remaining console gaps are repair, migration, and debug utilities. Port
  them only if the operational runbooks still depend on them.
- The legacy "verify only" route stays consolidated into "verify and repair";
  operators use `integrity:verify` when they need a run without repairs.

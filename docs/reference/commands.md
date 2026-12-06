# Command Reference

The console commands ProcuChain adds on top of the framework defaults. Run
`cargo run -- list` for the complete set, or `cargo run -- <command> --help`
for a single command. When the `laravel` CLI is installed it is an alias for
`cargo run --`.

## Blockchain

| Command | Purpose |
| --- | --- |
| `multichain:check` | Verify connectivity to the MultiChain node and print its chain name and protocol. |
| `multichain:setup` | Create the procurement streams, give every role a blockchain address, grant the role permissions, and publish the user registrations. `--check` only reports the connection. |
| `multichain:node-health` | Check that every peer node is subscribed to the procurement streams. `--fix` re-subscribes a node that dropped a stream, `--notify` logs the outcome. |
| `smartcontract:setup` | Deploy the smart filters that validate the streams. `--check` lists the deployed filters, `--activate` and `--deactivate` toggle them for their streams. |
| `blockchain:sync` | Mirror the procurement records from the node into the normalized tables. |
| `blockchain:audit` | Compare the mirrored records with the blockchain and report integrity breaches. `--repair` repairs what it can. |
| `integrity:verify` | Run the verification without the repair step and report the result. `--actor` records who started the run. |

Both setup commands are idempotent. `multichain:setup` reuses an address that
the node still validates, and `smartcontract:setup` reports the filters that
are already deployed.

The smart filter sources live in `resources/blockchain/filters` and are
deployed from there, so keep that directory next to the binary.

## Cache and temporary files

| Command | Purpose |
| --- | --- |
| `cache:cleanup` | Delete expired cache entries and cache locks, and sessions that have been idle for `--hours` (24 by default). |
| `cache:prune` | Prune expired cache entries immediately (framework command). |
| `cache:clear` | Clear the application cache. |
| `temp:cleanup` | Remove orphaned blockchain upload files left behind by failed publish jobs. `--hours` sets the age, `--dry-run` only lists them. |

## Workflow configuration

| Command | Purpose |
| --- | --- |
| `workflow:sync-defaults` | Create the default workflow and stage-document configurations that are missing, without overwriting customized rows. |

## Scheduled work

`schedule:list -v` shows every task, its cadence, and its next run.
`schedule:run` executes the due tasks once, and `schedule:work` keeps running
them every minute.

| Task | Cadence |
| --- | --- |
| `inspire` | hourly |
| `blockchain:sync` | hourly |
| `blockchain:audit --repair --source=scheduled` | every 6 hours |
| `blockchain:audit --source=scheduled` | daily at 06:00 |
| `temp:cleanup --hours=1` | hourly |
| `multichain:node-health --fix --notify` | every 6 hours |
| `cache:cleanup --hours=24` | daily at 03:00 |
| integrity breach digest | daily at `INTEGRITY_BREACH_DIGEST_TIME` (default `08:00`) |

## Authorization compatibility

The Spatie-compatible permission tables are added by `migrate`. When rolling the
Rust application onto a database with existing users, run
`db:seed permissions` before serving requests. It creates the default
roles and permissions and backfills users from the legacy `users.role` field
only when they have no role assignments, preserving existing multi-role and
direct-permission grants. This named seeder does not create the default test
accounts.

Before rollout, `database/audits/authorization_parity.sql` returns only
aggregate counts from the legacy Spatie tables, inside a read-only transaction.
Run it against the legacy database with an authorized read-only account; do not
use the local `.env` database as a substitute for production counts.

`spatie-laravel-permission` registers its own command group:

| Command | Purpose |
| --- | --- |
| `permission:show [guard]` | List roles, their permissions, and the guard namespace. |
| `permission:create-permission <name> [guard]` | Create a permission if it is missing. |
| `permission:create-role <name> [guard] [permissions]` | Create a role and grant pipe-separated permissions. |
| `permission:assign-role <name> <user-id> [guard]` | Assign a role to a persisted account. |
| `permission:cache-reset` | Clear the permission catalog cache. |

Authorization reads live grants on every check, so a grant change takes effect
immediately. When the PHP application and the Rust application share one
database, set `PERMISSION_PHP_CACHE_STORE` (and `PERMISSION_PHP_CACHE_KEY` when
the key differs) so Rust writes also invalidate PHP's permission cache;
otherwise reset it with `php artisan permission:cache-reset` after changing
roles or permissions from Rust.

## Maintenance and inspection

| Command | Purpose |
| --- | --- |
| `route:list` | List the registered routes. |
| `queue:work` | Process queued jobs. |
| `migrate` | Run the pending migrations. |
| `db:seed` | Seed the database. |
| `schema:dump` | Dump the database schema to a file. |
| `key:generate` | Generate the application key. |
| `make:migration` | Create a migration file. |

See the [Verification Checklist](../how-to/verification-checklist.md) for when
to run each of them.

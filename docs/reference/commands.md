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

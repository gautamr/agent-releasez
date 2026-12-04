# Connections and operations

Read this when a change touches pooling, role timeouts, TLS, monitoring, vacuum, backups,
replicas, extensions or retention, or when you review how a service runs on PostgreSQL 15 to 17.
*Managed* marks settings a hosted platform usually keeps behind its console: `ALTER SYSTEM`,
`postgresql.conf` and `pg_hba.conf` are out of reach there.

## Contents
- Connections and pooling
- Timeouts per role
- TLS
- Observability
- Vacuum and bloat
- Backups, recovery and replicas
- Extensions
- Data lifecycle
- Safety for agents and humans
- Operations review checklist

## Connections and pooling

- Treat connections as a scarce budget. Each is a server process with its own memory; past a
  modest number of active sessions, throughput falls as they contend for CPU and locks.
  `max_connections` needs a restart (*managed*). Size a pool from load: peak transactions per
  second × typical transaction seconds, plus headroom; core-count formulas only start the guess.
- Budget the fleet: pool max × processes × maximum instances (count autoscaling), plus
  migrations, workers, monitoring and replication, stays below `max_connections` minus the
  reserved slots. Put an external pooler in front when the fleet can outgrow that.
- One pool per process, created at startup and shared by every module. Never a pool or client
  per request; close the pool on shutdown. Set `application_name` per service and worker.

| Pool setting | Rule |
| --- | --- |
| Max size | From the budget. 1 to 2 for short-lived or serverless instances behind a pooler. |
| Idle timeout | Below every idle cut-off on the path (pooler, proxy, load balancer, server). |
| Acquire timeout | A few seconds: fail fast and visibly instead of queueing without bound. |
| Max lifetime | Rotate connections so they rebalance after failover and pick up role settings. |

Session pooling gives a client one server connection per session; transaction pooling lends one
per transaction, so state that outlives a transaction breaks or, worse, leaks to the next client:

| Breaks in transaction mode | Use instead |
| --- | --- |
| Session `SET` (search_path, role, user context for policies) | `SET LOCAL`, `set_config(name, value, true)`, role defaults |
| Session advisory locks (`pg_advisory_lock`) | `pg_advisory_xact_lock` |
| `LISTEN` | A dedicated direct or session-mode connection |
| Temporary tables, `WITH HOLD` cursors | Real tables keyed by job, or one transaction |
| Named prepared statements | Only if the pooler tracks them (recent PgBouncer and several managed poolers do); else disable in the driver |
| Startup `options` (`PGOPTIONS`, `-c statement_timeout=...`) | `SET LOCAL` per transaction, or role defaults |

A transaction-local setting ends at commit or rollback, so it is safe in either mode. Many
poolers reject startup parameters they cannot track: PgBouncer raises an error for any it does
not track, including settings such as `statement_timeout` inside `options`, unless told to
ignore them, and then they never apply. Put per-transaction settings in `SET LOCAL`. Test that a pooled connection reused
by another request never sees the previous request's context.

## Timeouts per role

Set defaults on the role, not in `postgresql.conf` and not by session `SET` through a pooler.
Role settings apply at session start, so the pooler must log in as that role. Example values:

```sql
ALTER ROLE app_runtime SET statement_timeout = '5s';
ALTER ROLE app_runtime SET lock_timeout = '2s';
ALTER ROLE app_runtime SET idle_in_transaction_session_timeout = '30s';
ALTER ROLE app_worker SET statement_timeout = '60s';     -- batch jobs, still bounded
ALTER ROLE app_worker SET idle_in_transaction_session_timeout = '30s';
ALTER ROLE app_owner SET lock_timeout = '3s';            -- fail fast, retry the migration
ALTER ROLE app_owner SET statement_timeout = '30min';    -- index builds can be long
ALTER ROLE app_review SET statement_timeout = '15s';
ALTER ROLE app_review SET default_transaction_read_only = on;
```

- `statement_timeout` bounds each statement and `lock_timeout` each lock wait; keep the lock
  limit lower, or it never fires first. `idle_in_transaction_session_timeout` ends a session
  that went quiet inside a transaction, freeing its locks and its hold on vacuum. Raise a limit
  for one known slow step with `SET LOCAL` inside its transaction, not on the role.
- Keep `idle_session_timeout` off roles used by poolers and long-lived pools: they handle
  surprise disconnects badly. PG 17 adds `transaction_timeout` as a hard cap per transaction.
  `default_transaction_read_only` is a safety net, not a boundary: a session can switch it off.

## TLS

| sslmode | Encrypted | Certificate chain checked | Host name checked |
| --- | --- | --- | --- |
| `disable`, `allow`, `prefer` | Maybe not | No | No |
| `require` | Yes | No (as `verify-ca` if a root CA file is present) | No |
| `verify-ca` | Yes | Yes | No |
| `verify-full` | Yes | Yes | Yes |

- Use `verify-full` with the provider's CA across any network you do not own. `require` stops
  eavesdroppers, not an impostor; the libpq default `prefer` silently falls back to plaintext.
  libpq 16+ accepts `sslrootcert=system` (the OS trust store), which forces `verify-full`.
  Other drivers map these names differently: check the driver and pass the CA explicitly.
- Enforce on the server: `ssl = on` only offers TLS. Require it with `hostssl` entries and no
  plain `host` entries (or `hostnossl ... reject`), with `ssl_min_protocol_version` at TLSv1.2+.
  *Managed*: usually an "enforce SSL" switch. Check with `pg_stat_ssl` (query below); behind a
  pooler it shows the pooler-to-server leg, so check the client leg in the pooler's settings.

## Observability

- Install `pg_stat_statements` early: it needs `shared_preload_libraries` and a restart
  (*managed*: often preloaded), then `CREATE EXTENSION` in each database. `pg_monitor` includes
  `pg_read_all_stats`, which shows every session's query text with its literals, personal data
  and role DDL passwords: grant either to the review role only for a slow-query investigation,
  or expose a SECURITY DEFINER function that omits the text (rls-and-privileges.md).
- Statistics are per server, cumulative since the last reset, and lost after a crash, failover
  or restore; a replica's index use does not show on the primary. Snapshot them rather than
  reset them: a reset destroys evidence, so ask first.
- Read the cache hit ratio as a smell, not a target: it counts only PostgreSQL's own buffers
  (OS cache hits look like reads), averages the whole period, and stays high while one query
  scans a large table. Run each diagnostic through `scripts/pg-readonly.sh`, which
  wraps it in a read-only transaction with timeouts.

```sql
-- Top statements; also sort by mean_exec_time and by calls.
SELECT queryid, calls, round(total_exec_time) AS total_ms,
       round(mean_exec_time::numeric, 1) AS mean_ms, left(query, 80) AS query
FROM pg_stat_statements ORDER BY total_exec_time DESC LIMIT 20;
-- Long-running and idle-in-transaction sessions.
SELECT pid, usename, application_name, state, now() - xact_start AS xact_age, left(query, 80)
FROM pg_stat_activity
WHERE backend_type = 'client backend' AND xact_start < now() - interval '1 minute' ORDER BY 5 DESC;
-- Blocked sessions and blockers; pg_blocking_pids is costly, so call it on waiters only.
SELECT pid, pg_blocking_pids(pid) AS blocked_by, wait_event, now() - query_start AS waiting
FROM pg_stat_activity WHERE wait_event_type = 'Lock';
-- waiting locks
SELECT pid, locktype, relation::regclass, mode FROM pg_locks WHERE NOT granted;
-- Scans, dead tuples and vacuum recency per table.
SELECT relname, seq_scan, idx_scan, n_live_tup, n_dead_tup, last_autovacuum, last_autoanalyze
FROM pg_stat_user_tables ORDER BY n_dead_tup DESC LIMIT 20;
-- Unused indexes: run scripts/catalog-audit.sql check 10, which skips constraint indexes.
-- Cache hit ratio for this database.
SELECT round(100.0 * blks_hit / nullif(blks_hit + blks_read, 0), 2) AS hit_pct
FROM pg_stat_database WHERE datname = current_database();
-- Which client connections are encrypted.
SELECT a.pid, a.usename, a.client_addr, s.ssl, s.version
FROM pg_stat_activity a JOIN pg_stat_ssl s USING (pid) WHERE a.backend_type = 'client backend';
```

## Vacuum and bloat

- An `UPDATE` or `DELETE` leaves the old row version until no snapshot can see it; vacuum then
  makes the space reusable but rarely returns it to the OS. Never disable autovacuum: for hot
  tables (queues, outboxes, counters) lower per-table thresholds, not global ones, in a migration:
  `ALTER TABLE job_queue SET (autovacuum_vacuum_scale_factor = 0.01, autovacuum_vacuum_threshold = 1000);`
- Watch transaction ID age. IDs are 32-bit: a table must be frozen before its oldest unfrozen
  ID reaches an age of 2^31 (2,147,483,648, about 2.1 billion), the limit the query below
  divides by. Autovacuum forces freezing from `autovacuum_freeze_max_age` (default 200
  million); warnings start 40 million before the limit, and 3 million before it the server
  refuses every command that needs a new ID. Recover with a plain database-wide
  `VACUUM`, not `VACUUM FULL` and not single-user mode. Alert early, for example at 25% and 50%.

```sql
SELECT datname, age(datfrozenxid) AS xid_age,
       round(100.0 * age(datfrozenxid) / 2147483648, 1) AS pct_of_limit
FROM pg_database ORDER BY xid_age DESC;
-- What holds back cleanup: old snapshots, slots, forgotten prepared transactions.
SELECT 'session' AS kind, pid::text AS id, age(backend_xmin) AS xmin_age
FROM pg_stat_activity WHERE backend_xmin IS NOT NULL
UNION ALL SELECT 'slot', slot_name, age(coalesce(xmin, catalog_xmin)) FROM pg_replication_slots
UNION ALL SELECT 'prepared', gid, age(transaction) FROM pg_prepared_xacts
ORDER BY xmin_age DESC NULLS LAST;
-- WAL each slot retains (on the primary).
SELECT slot_name, active, wal_status, pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), restart_lsn))
FROM pg_replication_slots;
```

- A long transaction, an idle-in-transaction session, a long `pg_dump`, a replica with
  `hot_standby_feedback` or an abandoned replication slot stops cleanup everywhere; a slot also
  keeps WAL until the disk fills. Cap slots with `max_slot_wal_keep_size`. Drop an abandoned
  slot only with approval: a live consumer must then be rebuilt.
- Use `VACUUM FULL` only when a table has shrunk for good and the space must go back: it holds
  an ACCESS EXCLUSIVE lock for the whole rewrite and needs room for a full copy. `pg_repack`
  rewrites online with brief exclusive locks, needs a primary key or a non-null unique index,
  and must be on the host's allow-list. Run `ANALYZE` after a bulk load or large delete, before
  the first queries; autovacuum never analyses a partitioned parent, so analyse parents yourself.

## Backups, recovery and replicas

| | Logical (`pg_dump`) | Physical (base backup + WAL archive) |
| --- | --- | --- |
| Scope | One database, chosen objects | Whole cluster |
| Restore target | Same or newer major version | Same major version |
| Point in time | The dump's snapshot only | Any moment after the base backup (PITR) |
| Cost | Slow restore at size; one snapshot held for the run | Fast restore; archiving must be monitored |

- Recover with physical backups and PITR; keep dumps for migration and partial restores.
  *Managed*: learn the retention, the PITR window, and whether a restore gets a new host name.
- "We have backups" means nothing until a restore has been rehearsed. Restore on a schedule into
  a scratch instance, run checks, time it against the recovery time objective, record the date.
  Check self-run base backups with `pg_verifybackup`.
- Replicas are asynchronous unless configured otherwise. Monitor lag (`replay_lag` in
  `pg_stat_replication` on the primary) and send only lag-tolerant reads there. Never read your
  own writes from a replica: a read that follows a write in the same flow goes to the primary.
  A replica is not a backup: it replays a mistaken `DROP` at once.

## Extensions

- `CREATE EXTENSION` needs superuser unless the extension is trusted (then `CREATE` on the
  database). *Managed* hosts allow a fixed list of extensions and versions: review it first
  (`pg_available_extensions`). Create them in migrations, in a schema no untrusted role writes to:

```sql
CREATE SCHEMA IF NOT EXISTS extensions; -- grant USAGE as needed, CREATE to no one
CREATE EXTENSION IF NOT EXISTS pg_trgm SCHEMA extensions;
```

## Data lifecycle

- Give every table holding personal data a documented retention period and a job enforcing it.
  Erasure means deleting for real: the rows and their copies in derived tables, caches, search
  indexes, files, outbox payloads and logs (statement logs carry literals). Deleted tuples stay
  on disk until vacuum reuses the space, and in WAL archives and backups until those expire.
- Document backups as the one exception, with their retention. Keep an erasure log of IDs only
  to re-apply erasures after a restore, or encrypt per subject and destroy the key.
- For time-series retention, partition by time and drop whole partitions, not bulk `DELETE`: no
  dead tuples. `DETACH PARTITION ... CONCURRENTLY` cannot run inside a transaction block.

## Safety for agents and humans

- An agent never runs DDL or DML against production: changes arrive as reviewed migrations,
  applied by the pipeline as `app_owner`. Production access is read-only by default:
  `app_review` with read-only transactions, a statement timeout, no `SELECT` on personal data
  and no `pg_monitor` or `pg_read_all_stats` unless approved.
- A human approves every destructive or disruptive action first: `DROP`, `TRUNCATE`, wide
  `DELETE` or `UPDATE`, `VACUUM FULL`, cancelling or terminating backends, dropping slots,
  partitions or indexes, resetting statistics, changing server settings, restoring over a live
  database. State the exact command, its lock and the way back.

## Operations review checklist

- [ ] Connection budget fits the server or pooler limit; one pool per process; pool timeouts set.
- [ ] Nothing session-scoped runs through a transaction pooler; context is transaction-local.
- [ ] Statement, lock and idle-in-transaction timeouts set per role: `app_runtime`, `app_worker`,
      `app_owner`, `app_review`; no setting relies on startup `options` through a pooler.
- [ ] Clients use `sslmode=verify-full`; the server rejects plaintext; `pg_stat_ssl` checked.
- [ ] `pg_stat_statements` and `application_name` in place; XID age, idle transactions and slot
      retention alerted on; hot tables tuned; no `VACUUM FULL` without a window and approval.
- [ ] PITR in place; a restore rehearsed recently; reads after writes go to the primary.
- [ ] Extensions allowed by the host, created in migrations, in a pinned schema.
- [ ] Retention and erasure cover rows, copies, logs and backups; time series expire by partition.
- [ ] No agent holds production write access; destructive steps name an approving human.

## Sources
- PostgreSQL 17 docs: Client Connection Defaults (runtime-config-client).
- PostgreSQL 17 docs: Connections and Authentication (runtime-config-connection) and pg_hba.conf.
- PostgreSQL 17 docs: Routine Vacuuming, including transaction ID wraparound.
- PostgreSQL 17 docs: The Cumulative Statistics System (monitoring-stats); pg_blocking_pids.
- PostgreSQL 17 docs: pg_stat_statements; Predefined Roles (pg_monitor, pg_read_all_stats).
- PgBouncer docs: configuration, `ignore_startup_parameters` and `track_extra_parameters`.
- PostgreSQL 17 docs: libpq connection parameters (sslmode).
- PostgreSQL 17 docs: Continuous Archiving and Point-in-Time Recovery; CREATE EXTENSION.
- planetscale/database-skills, skill `postgres`, commit f6ed002 (MIT): operations references.
- supabase/agent-skills, `supabase-postgres-best-practices`, commit c9be0e9 (MIT): connections, monitoring.
- timescale/pg-aiguide, `schema-exploration`, commit 1aef6e4 (Apache-2.0): read-only diagnostics.
- Dimitri Fontaine, *The Art of PostgreSQL*: application_name, LISTEN, extensions, logical backups.

Rules adapted from these sources are rewritten in our own words and extended; see ../NOTICE.md.

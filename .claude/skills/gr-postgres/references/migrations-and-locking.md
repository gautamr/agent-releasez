# Migrations and locking

Read this when a change adds or alters a table, column, constraint, index, type, policy or
grant on a database that serves traffic, when it moves or transforms existing rows, and when
reviewing a migration before merge. Baseline: PostgreSQL 15-17; later features are marked.

## Contents
- The lock queue and timeouts
- Lock levels for common DDL
- Expand and contract
- Backfills
- Migration runners
- Data migrations and schema migrations
- Privileges in migrations
- Linting
- Pre-merge migration review checklist

## The lock queue and timeouts

Lock modes, weakest to strongest, as they matter for DDL:

| Mode | Blocks | Typical holder |
| --- | --- | --- |
| ACCESS SHARE | ACCESS EXCLUSIVE only | `SELECT` |
| ROW EXCLUSIVE | SHARE and stronger | `INSERT`, `UPDATE`, `DELETE`, `MERGE` |
| SHARE UPDATE EXCLUSIVE | other schema changes and VACUUM, not reads or writes | `VALIDATE CONSTRAINT`, `CREATE INDEX CONCURRENTLY` |
| SHARE | writes, not reads | `CREATE INDEX` |
| SHARE ROW EXCLUSIVE | writes, and itself | `ADD FOREIGN KEY`, `CREATE TRIGGER` |
| ACCESS EXCLUSIVE | everything, including plain `SELECT` | most `ALTER TABLE` forms, `DROP`, `TRUNCATE` |

- Treat "brief" ACCESS EXCLUSIVE as dangerous. A DDL statement that waits for its lock sits
  in the queue, and every later request that conflicts with it waits behind it. One
  long-running report plus one `ALTER TABLE` stops all reads and writes on the table.
- Set `lock_timeout` on every DDL transaction, a few seconds at most, so a blocked
  statement gives up instead of building a queue. Retry from the runner with backoff, one
  new transaction per attempt; never loop with sleeps inside one transaction.
- Set `statement_timeout` as a ceiling, and keep it above `lock_timeout` or the lock timeout
  never fires first. Raise it for `CONCURRENTLY` builds and `VALIDATE`, which hold weak locks
  but run long.
- Use `SET LOCAL` inside the migration's transaction, so the setting dies at commit and
  cannot leak through a pool. Statements that run outside a transaction need session `SET`
  on a direct connection, or per-role settings on `app_owner`.
- Set `idle_in_transaction_session_timeout` on application roles: a forgotten open
  transaction holds its locks and blocks every migration. PG 17 adds `transaction_timeout`.
- Before running DDL on a busy table, look for long transactions in `pg_stat_activity`;
  `pg_blocking_pids(pid)` shows who blocks a waiting migration.
- Locks are held until commit. Group statements in one transaction only when each is
  instant; one slow statement keeps every earlier lock in the transaction.

```sql
BEGIN;
SET LOCAL lock_timeout = '3s';
SET LOCAL statement_timeout = '60s';
ALTER TABLE orders ADD COLUMN cancelled_at timestamptz;
COMMIT;
```

## Lock levels for common DDL

`ALTER TABLE` takes ACCESS EXCLUSIVE unless its page names a weaker lock for that form;
several subcommands in one statement take the strictest one. A rewrite copies the table and
all its indexes under the lock and needs up to twice the disk. A scan reads every row under
the lock. Rewriting forms are not MVCC-safe: older snapshots see the table as empty.

| Change | Lock | Rewrite or scan | Safe approach |
| --- | --- | --- | --- |
| `ADD COLUMN`, no default | ACCESS EXCLUSIVE, brief | none | Fine with `lock_timeout`. |
| `ADD COLUMN ... DEFAULT` non-volatile | ACCESS EXCLUSIVE, brief | none (PG 11+) | Fine. `now()` is stable: existing rows all get the migration's time. |
| `ADD COLUMN ... DEFAULT` volatile (`gen_random_uuid()`, `clock_timestamp()`), identity or stored generated | ACCESS EXCLUSIVE, whole rewrite | rewrite | Add it nullable, `SET DEFAULT` for new rows, backfill in batches. |
| `DROP COLUMN` | ACCESS EXCLUSIVE, brief | none; space returns as rows are updated | Contract step only, after no code reads or writes it. The data stays on disk, in WAL and in backups. |
| `SET DEFAULT`, `DROP DEFAULT` | ACCESS EXCLUSIVE, brief | none; future rows only | Fine. |
| `ALTER COLUMN TYPE`, binary-coercible: `varchar(n)` to larger `n` or `text`, `numeric(p,s)` to larger `p` with the same `s`, `timestamp` to `timestamptz` with session `TimeZone` UTC (PG 12+) | ACCESS EXCLUSIVE, brief | none; indexes rebuilt unless provably equivalent (`text` and `varchar` are) | Fine. A collation change always rebuilds indexes. |
| `ALTER COLUMN TYPE`, anything else (`integer` to `bigint`, shrinking `varchar`, casts with `USING`) | ACCESS EXCLUSIVE, whole rewrite | rewrite | Expand and contract: new column, sync trigger, backfill, swap. |
| `SET NOT NULL` | ACCESS EXCLUSIVE, through the scan | scan | `ADD CHECK (col IS NOT NULL) NOT VALID`, `VALIDATE`, `SET NOT NULL` (scan skipped), drop the CHECK. PG 18 adds NOT NULL ... NOT VALID. |
| `ADD CHECK` | ACCESS EXCLUSIVE, through the scan | scan | `ADD ... NOT VALID` (ACCESS EXCLUSIVE, brief), then `VALIDATE CONSTRAINT` (SHARE UPDATE EXCLUSIVE). |
| `ADD FOREIGN KEY` | SHARE ROW EXCLUSIVE on both tables, through the scan | scan of the referencing table | `NOT VALID` (same locks, brief), then `VALIDATE` (SHARE UPDATE EXCLUSIVE here, ROW SHARE on the referenced table). Index the referencing column first. A partitioned table cannot take a NOT VALID foreign key in PG 17. |
| `ADD UNIQUE`, `ADD PRIMARY KEY` | ACCESS EXCLUSIVE, through the index build | build | `CREATE UNIQUE INDEX CONCURRENTLY`, then `ADD CONSTRAINT ... USING INDEX` (brief). The index must be a plain b-tree: no expression, no predicate. For a primary key, make the columns NOT NULL first or it scans. Not on partitioned tables. |
| `CREATE INDEX` | SHARE: writes blocked for the whole build | build | `CREATE INDEX CONCURRENTLY` (SHARE UPDATE EXCLUSIVE): two scans, waits for older transactions, one at a time per table, not on a partitioned parent. |
| `DROP INDEX` | ACCESS EXCLUSIVE | none | `DROP INDEX CONCURRENTLY`: one index, no CASCADE, not one that backs a constraint, not partitioned. |
| `REINDEX` | writes blocked; ACCESS EXCLUSIVE on the index, so most queries block | rebuild | `REINDEX ... CONCURRENTLY` (PG 12+, SHARE UPDATE EXCLUSIVE). Not for exclusion-constraint indexes. |
| `RENAME` table, column or constraint | ACCESS EXCLUSIVE, brief | none | Instant, but it breaks every running release that uses the old name: expand and contract. `ALTER INDEX ... RENAME` takes SHARE UPDATE EXCLUSIVE. |
| `ENABLE` / `FORCE ROW LEVEL SECURITY` | ACCESS EXCLUSIVE, brief | none | With no policy, RLS denies every row: create policies in the same transaction. |
| `CREATE`, `ALTER`, `DROP POLICY` | ACCESS EXCLUSIVE (measured in `pg_locks` on 17; not stated on the page) | none | Use `lock_timeout`; pair with the table change. |
| `CREATE TRIGGER` / `DROP TRIGGER` | SHARE ROW EXCLUSIVE / ACCESS EXCLUSIVE (measured on 17; not stated on its page) | none | Use `lock_timeout`. |
| `GRANT`, `REVOKE` | no table lock (measured on 17); it updates the catalog row, so two concurrent grants on one object can fail with "tuple concurrently updated" | none | Cheap; route to security review. |
| `SET STATISTICS`, `SET (fillfactor, autovacuum_*)` | SHARE UPDATE EXCLUSIVE | none | Fine. |
| `ATTACH PARTITION` | SHARE UPDATE EXCLUSIVE on the parent; ACCESS EXCLUSIVE on the new and default partitions | scan of the new partition | Add a valid CHECK that matches the bound first. `DETACH ... CONCURRENTLY` (PG 14+). |
| `ALTER TYPE ... ADD VALUE` | EXCLUSIVE on the type object, no table lock (measured on 17) | none | In a transaction block the value is unusable until commit: ship it in its own migration before code writes it. |
| Remove an enum value | not supported | - | Only `ADD VALUE` and `RENAME VALUE` exist. Removing means a new type and a column type change (a rewrite). Prefer `text` plus CHECK, or a lookup table, for sets that change. |

## Expand and contract

Make every breaking change in steps that each work with the release before and after it:
1. **Expand.** Add the new column, table or index. Additive and nullable, or with a default.
2. **Sync.** Keep old and new consistent: a trigger, or application dual writes in a release
   that is fully deployed before the backfill starts.
3. **Backfill** existing rows in batches (next section), then verify.
4. **Switch reads** to the new shape in a release.
5. **Stop old writes** in a release; remove the trigger.
6. **Contract.** Drop the old shape in a later migration, once nothing deployed uses it.

Where the application and the database ship independently, a migration must run against
the current release and the next one:
- Allowed at any time: new tables, nullable columns or columns with defaults, new indexes
  built concurrently, constraints added NOT VALID, new enum values code does not yet write.
- Never in one step: rename, drop, a type narrowing, NOT NULL on a column old code leaves
  empty, a constraint old code violates.
- Drop only after a release in which nothing reads the column, and code tolerates its absence.

A type change by column swap, for `invoices.total integer` to `bigint`:

```sql
BEGIN;
SET LOCAL lock_timeout = '3s';
ALTER TABLE invoices ADD COLUMN total_new bigint;           -- expand
CREATE FUNCTION invoices_sync_total() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN NEW.total_new := NEW.total; RETURN NEW; END $$;
CREATE TRIGGER invoices_sync_total BEFORE INSERT OR UPDATE ON invoices
  FOR EACH ROW EXECUTE FUNCTION invoices_sync_total();    -- sync before backfilling
COMMIT;
-- backfill, verify, add NOT NULL via the CHECK route, build indexes concurrently, then:
BEGIN;
SET LOCAL lock_timeout = '3s';
ALTER TABLE invoices DROP COLUMN total;
ALTER TABLE invoices RENAME COLUMN total_new TO total;
DROP TRIGGER invoices_sync_total ON invoices;
DROP FUNCTION invoices_sync_total();
COMMIT;
```

Without the trigger, rows written between the backfill and the swap keep a stale or empty
new column, and the swap silently loses them. Do the swap in one short transaction so no
reader sees the table without the column. Swapping a primary key also means dropping and
re-adding every foreign key that references it (NOT VALID, then VALIDATE).

## Backfills

- Batch by keyset on the primary key: each batch takes the next N keys after a cursor. Never
  walk fixed id ranges and stop at the first empty range; a gap in ids ends the loop early.
- Advance the cursor to the largest key read, not the largest key changed, so batches whose
  rows are already done do not stop the loop. Stop only when a batch reads no rows.
- Commit each batch in its own transaction. A single `UPDATE` holds row locks on every row
  until it ends and bloats the table in one go.
- Throttle: size batches to well under a second, pause between them, and back off when
  replication lag or lock waits rise.
- Make it restartable and idempotent: record the cursor, and skip rows already correct.
- Keep the sync trigger or dual writes running for the whole backfill, so concurrent writes
  are not lost.
- Verify at the end with a count of mismatches, expected zero, then `VACUUM (ANALYZE)`.
- A one-transaction add, fill and index is fine only on a small table: one whose whole
  migration takes well under the lock timeout on a production-sized copy.

**Under row-level security.** With FORCE ROW LEVEL SECURITY the owner sees zero rows, so a
backfill run as the owner reads an empty first batch and stops, and its mismatch count returns
0: it updates nothing and passes. Without FORCE, any role subject to the policies sees a subset.
- Run the backfill and its checks as a role that sees every row: a superuser, or a NOLOGIN
  BYPASSRLS maintenance role granted only what the job touches, used through `SET ROLE`. Only the
  operator's or migration login may be a member of it, never `app_runtime` or `app_worker` (the
  startup check refuses roles that can become BYPASSRLS).
- Set `row_security = off` with `SET LOCAL` in each batch's transaction (so it cannot outlive the
  batch, and works behind a transaction pooler): a query that a policy would filter then fails
  instead of silently returning less. Assert `row_security_active('invoices')` is false.
- `ALTER TABLE ... NO FORCE ROW LEVEL SECURITY` inside the migration's transaction also works,
  but takes ACCESS EXCLUSIVE until commit: only for a small table in a one-transaction fill.
- Verify against a figure RLS cannot filter, such as the row count from the same bypassing
  session before the run, and require a nonzero rows-updated count when rows are expected.

```sql
-- As the maintenance role. :cursor starts below the smallest id; repeat while next_cursor is
-- not null. Fail the job if no batch updates a row while rows still need filling.
BEGIN;
SET LOCAL row_security = off;
WITH batch AS (
  SELECT id FROM invoices WHERE id > :cursor ORDER BY id LIMIT 5000
), fill AS (
  UPDATE invoices i SET total_new = i.total
  FROM batch b
  WHERE i.id = b.id AND i.total_new IS DISTINCT FROM i.total
  RETURNING 1
)
SELECT (SELECT max(id) FROM batch) AS next_cursor, (SELECT count(*) FROM fill) AS updated;
COMMIT;

-- After the last batch, in the same bypassing role: expect 0.
BEGIN;
SET LOCAL row_security = off;
SELECT count(*) FROM invoices WHERE total_new IS DISTINCT FROM total;
COMMIT;
```

## Migration runners

- Run each migration file in one transaction by default: DDL is transactional, so a failure
  leaves nothing half applied.
- Put statements that cannot run in a transaction block in their own file, one statement
  each, marked with the runner's no-transaction option: `CREATE INDEX CONCURRENTLY`,
  `DROP INDEX CONCURRENTLY`, `REINDEX CONCURRENTLY`, `DETACH PARTITION CONCURRENTLY`,
  `VACUUM`. A file sent as one multi-statement query runs as one implicit transaction, so
  these fail there too.
- After a failed concurrent build, drop the INVALID index (`pg_index.indisvalid` is false)
  and retry. It still costs every write. `CREATE INDEX CONCURRENTLY IF NOT EXISTS` skips an
  invalid leftover silently.
- Run psql scripts with `-v ON_ERROR_STOP=1`, and `--single-transaction` for transactional
  files, so the first error stops the run. Never set `ON_ERROR_ROLLBACK`: it wraps each
  statement in a savepoint, and the transaction commits without the failed statement.
- Treat migrations as forward-only. Plan the rollback as a new migration, and name the steps
  that cannot be undone: drops, lossy casts, deletes.
- Never edit an applied migration; environments drift and checksums break. Fix forward.
- Read the SQL an ORM or schema-diff tool generates before applying it. Look for a rename
  emitted as drop plus add, indexes without `CONCURRENTLY`, constraints without `NOT VALID`,
  in-place type changes and missing grants.
- Run migrations as the owner (`app_owner`), over a direct connection rather than a
  transaction pooler. Run backfills and their checks as a role that sees every row (see
  Backfills): under FORCE ROW LEVEL SECURITY the owner sees none.
- Rehearse on a production-sized copy and time each statement.

## Data migrations and schema migrations

| | Schema migration | Data migration |
| --- | --- | --- |
| Holds | DDL, grants, policies, small reference rows | backfills, transforms, bulk deletes |
| Duration | seconds, under a lock timeout | minutes to days, batched |
| Runs | in the versioned runner at deploy | as a separate restartable job, outside the deploy |
| Idempotent | applied once, tracked by the runner | re-runnable, tracks its own cursor |

- Keep reference rows the code needs with the schema, inserted with
  `ON CONFLICT DO NOTHING`. Keep development and test seeds out of production migrations.
- Never put an unbounded `UPDATE` or `DELETE` in a schema migration.

## Privileges in migrations

- Create every new table with ENABLE and FORCE ROW LEVEL SECURITY (FORCE by default; a profile
  may override), a policy per command it
  grants, and its grants, in one migration, so no release sees it unprotected. Grant
  `app_runtime` and `app_worker` only the commands their policies allow, and `USAGE` on
  sequences behind `serial` columns. A partitioned table takes grants on the parent only.
- Never set default privileges that grant DML on tables: a later table or partition created
  without RLS would be readable at once. Default privileges for `app_owner` may grant USAGE
  on sequences and revoke `EXECUTE` on functions from `PUBLIC`; they apply only to objects
  that role creates later. Details and the CI guard: rls-and-privileges.md.
- Enabling RLS on an existing table without policies denies every row: add policies first,
  or in the same transaction.
- Route every `GRANT`, `REVOKE`, policy and `SECURITY DEFINER` change to security review.

```sql
BEGIN;
SET LOCAL lock_timeout = '3s';
CREATE TABLE app.refunds (id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  account_id bigint NOT NULL REFERENCES app.accounts, amount_minor bigint NOT NULL CHECK (amount_minor > 0), currency char(3) NOT NULL);
CREATE INDEX refunds_account_id_idx ON app.refunds (account_id);  -- new, empty table
ALTER TABLE app.refunds ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
CREATE POLICY refunds_select ON app.refunds FOR SELECT TO app_runtime
  USING (account_id = (SELECT app.current_account_id()));
CREATE POLICY refunds_insert ON app.refunds FOR INSERT TO app_runtime
  WITH CHECK (account_id = (SELECT app.current_account_id()));
GRANT SELECT, INSERT ON app.refunds TO app_runtime;
COMMIT;
```

## Linting

- Run squawk on every migration file; it catches most dangerous patterns, such as indexes
  without `CONCURRENTLY`, constraints without `NOT VALID`, `SET NOT NULL`, type changes,
  renames and drops. The skill's `scripts/lint-migration.sh` runs it.
- Pass `--pg-version` for the target server and `--assume-in-transaction` when the runner
  wraps each file, so the findings match how the file runs.
- A lint pass is not a review: squawk does not know table sizes, traffic or the lock queue.
  Each `squawk-ignore` needs a reason in a comment next to it.

## Pre-merge migration review checklist

- [ ] Every statement has a known lock level and rewrite or scan cost, from the table above.
- [ ] Every DDL transaction sets `lock_timeout` (seconds) and `statement_timeout`, with
      `SET LOCAL`, and the runner retries on lock timeout.
- [ ] No ACCESS EXCLUSIVE statement shares a transaction with a slow one.
- [ ] Indexes are built and dropped `CONCURRENTLY`, alone in a no-transaction file.
- [ ] Foreign keys and CHECKs are added `NOT VALID`, then validated in a later transaction.
- [ ] NOT NULL on an existing column uses the validated CHECK route.
- [ ] UNIQUE and PRIMARY KEY come from a concurrently built unique index.
- [ ] No volatile default, rewriting type change, rename or drop runs on a live table in one
      step; breaking changes follow expand and contract.
- [ ] The migration works with both the deployed release and the next one.
- [ ] Backfills are keyset-batched, committed per batch, throttled, restartable, kept in
      sync by a trigger or dual writes, and verified by a mismatch count; under RLS they run
      as a role that sees every row, with `row_security = off` and a nonzero updated count.
- [ ] Data migrations run outside the schema migration.
- [ ] New tables carry ENABLE and FORCE RLS, per-command policies and their grants in the
      same migration; no default privileges grant DML on tables.
- [ ] New enum values ship before code writes them; no plan relies on removing one.
- [ ] No applied migration was edited; generated SQL was read.
- [ ] The rollback is a planned forward migration; irreversible steps are named.
- [ ] squawk passes, or each finding on a line the script names as `squawk-ignore` has a
      reason the review accepts; the migration was timed on a production-sized copy.

## Sources

- PostgreSQL 17 documentation, 13.3 Explicit Locking: https://www.postgresql.org/docs/17/explicit-locking.html
- PostgreSQL 17 documentation, ALTER TABLE: https://www.postgresql.org/docs/17/sql-altertable.html
- PostgreSQL 17 documentation, CREATE INDEX: https://www.postgresql.org/docs/17/sql-createindex.html
- PostgreSQL 17 documentation, 19.11 Client Connection Defaults: https://www.postgresql.org/docs/17/runtime-config-client.html
- PostgreSQL 17 documentation, ALTER INDEX, DROP INDEX, REINDEX, ALTER TYPE, CREATE POLICY, GRANT, DROP TRIGGER and psql.
- PostgreSQL 17 documentation, Row Security Policies and the `row_security` setting; behaviour of
  backfills under FORCE ROW LEVEL SECURITY checked on PostgreSQL 17.11 in a scratch database.
- Dimitri Fontaine, The Art of PostgreSQL, Parts II to VIII.
- timescale/pg-aiguide, skill postgres-database-migration with its references (Apache-2.0), commit 1aef6e4; its lock levels, backfill loop and column swap are corrected here.
- squawk, a linter for PostgreSQL migrations: https://github.com/sbdchd/squawk

Rules adapted from these sources are rewritten in our own words and extended; see ../NOTICE.md.

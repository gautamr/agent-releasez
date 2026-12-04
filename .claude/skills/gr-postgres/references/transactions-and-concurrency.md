# Transactions, locks and concurrency

Read this when a change spans several statements, takes or waits on row locks, upserts,
claims work from a table, writes an outbox, or adds a trigger or a materialized view, and
when reviewing whether a write path is safe under concurrency. Baseline: PostgreSQL 15-17.

## Contents
- Snapshots and isolation
- Retries
- Row locks
- Advisory locks
- Upsert and MERGE
- Check-then-act races
- Queues and outboxes
- Short transactions
- Time and sequences inside a transaction
- Triggers
- Caching with views
- Concurrency review checklist

## Snapshots and isolation

- One statement reads one snapshot. A use case of several statements does not, unless
  they run in one explicit transaction at a chosen isolation level. Otherwise a write
  committed between them yields silently wrong output, not an error. Prefer one
  statement (writable CTEs, `RETURNING`); if you need several, state the level.
- Decide transaction boundaries at design time: wrong ones are a correctness bug. Default
  to read committed; raise the level per transaction, with a recorded reason.
- After any error inside a transaction block, the transaction is aborted: later
  statements fail and `COMMIT` rolls back. Never swallow an error and carry on.

| Anomaly | Read committed (default) | Repeatable read | Serializable |
| --- | --- | --- | --- |
| Dirty read | prevented | prevented | prevented |
| Non-repeatable read | possible | prevented | prevented |
| Phantom read | possible | prevented (stricter than the standard) | prevented |
| Lost update (read, then write back) | possible | raises 40001 | raises 40001 |
| Write skew | possible | possible | raises 40001 |

- Read uncommitted behaves as read committed, which takes a new snapshot per statement.
  An `UPDATE` that meets a row changed by a concurrent writer waits, then re-checks its
  `WHERE` on the new version. So `set stock = stock - 1 where stock > 0` is safe as one
  statement; a `SELECT` followed by an `UPDATE` with a computed value is not.
- Repeatable read keeps the first statement's snapshot; use it for reports and exports.
- Write skew: two transactions read an overlapping set, write different rows, and
  together break a rule each checked. Two workers each see two approvers on an invoice
  and each remove one; none remain. Serializable, or locking the rows read, prevents it.
- For long read-only reports, `SERIALIZABLE READ ONLY DEFERRABLE` waits for a safe
  snapshot and then cannot fail with 40001.

## Retries

- Retry 40001 (`serialization_failure`) and 40P01 (`deadlock_detected`, possible at any
  level) in the application. Retry 23505 or 23P01 only when the conflict is transient.
- Replay the whole transaction, including the reads and the code that chose which SQL
  and values to send. Re-running only the failed statement reuses stale decisions.
- Bound the attempts (3 to 5) with jittered exponential backoff, then fail clearly.
- So the body must be safe to replay: no external calls, emails, payments or in-memory
  side effects inside it, and no trust in its reads until it commits. Effects happen
  after commit, or through an outbox.

## Row locks

Row locks block only writers and lockers of the same rows; plain reads never wait.

| Requested ↓ / held → | KEY SHARE | SHARE | NO KEY UPDATE | UPDATE |
| --- | --- | --- | --- | --- |
| `FOR KEY SHARE` | | | | blocks |
| `FOR SHARE` | | | blocks | blocks |
| `FOR NO KEY UPDATE` | | blocks | blocks | blocks |
| `FOR UPDATE` | blocks | blocks | blocks | blocks |

- `DELETE`, and an `UPDATE` that changes a column a foreign key could reference, take
  `FOR UPDATE`; other updates take `FOR NO KEY UPDATE`. A foreign-key check on insert
  takes `FOR KEY SHARE` on the parent row.
- So lock a row you will update without changing its keys `FOR NO KEY UPDATE`:
  `FOR UPDATE` on an order blocks every concurrent insert of its order lines.
- `NOWAIT` errors at once instead of waiting; use it where a user should see "busy".
  `SKIP LOCKED` skips locked rows and gives an inconsistent view: queues only.
- Under read committed, `ORDER BY ... FOR UPDATE` may return rows out of order if the
  sort column changed while waiting. Rows that stop matching are locked but not returned.
- Avoid deadlocks: lock in one global order (such as by primary key), strongest mode
  first. A multi-row `UPDATE` locks rows one by one, so it can deadlock too.

```sql
select account_id from account
 where account_id in ($1, $2)
 order by account_id
   for no key update;          -- both transfers lock the lower id first
```

- Set `lock_timeout` per transaction or role (`SET LOCAL lock_timeout = '2s'`), never
  globally. It bounds each lock wait; keep it below `statement_timeout`.

## Advisory locks

- Use an advisory lock to make a job or per-key section single-run without locking rows:
  `pg_advisory_xact_lock(key)` waits, `pg_try_advisory_xact_lock(key)` does not.
- Prefer transaction-scoped locks: they release at commit or rollback. Session-scoped
  ones (`pg_advisory_lock`) survive a rollback and need one unlock per lock. Behind a
  transaction-mode pooler your next transaction may run on another server connection,
  leaving the lock on one you no longer own. Never use them through such a pooler.
- Take keys from an explicit key space (two `int4` values: kind and id), not a hash of
  free text. Never lock in a query whose `LIMIT` may apply after the locking function.

## Upsert and MERGE

- "Update; if no row, insert" races: two transactions both find nothing and both insert.
  Use `INSERT ... ON CONFLICT`, which gives an atomic insert-or-update even under load.
- `DO NOTHING` skips the conflicting row and returns nothing for it; read it with a
  second statement. `DO UPDATE` needs a conflict target and sees the proposed row as
  `excluded` and the existing row by the table name. Its `WHERE` runs last, and the
  conflicting row is locked even when the condition is false.
- The conflict target must infer a unique index or constraint (columns, plus the
  predicate of a partial index). Prefer column inference to `ON CONSTRAINT`. Deferrable
  constraints are never arbiters; exclusion constraints cannot be for `DO UPDATE`.
- One statement may change a target row only once; duplicates in the input raise a
  cardinality error. Aggregate the input by the conflict key first.

```sql
insert into daily_invoice_total (day, invoiced_cents)
select issued_on, sum(amount_cents) from invoice_batch group by issued_on
on conflict (day) do update
   set invoiced_cents = daily_invoice_total.invoiced_cents + excluded.invoiced_cents;
```

- Upsert removes the race, not the contention: writers to one summary row still queue.
  For hot counters, append one row per event and aggregate later, or fold in batches.
- `MERGE` (15+) suits batch syncs; 17 adds `WHEN NOT MATCHED BY SOURCE` and `RETURNING`
  with `merge_action()`. It does not guarantee insert-or-update: a concurrent insert of
  the same key raises a unique violation. Keep `ON CONFLICT` for concurrent single-key
  upserts, and deduplicate `MERGE` sources by key.

## Check-then-act races

- Two transactions each check, see no conflict in their own snapshot, then both write.
  Enforce the rule in the schema; only a constraint's index sees uncommitted rivals. Map
  the resulting 23505 or 23P01 to a domain error rather than retrying blindly.
- Uniqueness: a unique constraint. "One active row per owner": a partial unique index
  (`where status = 'active'`). Non-overlap: an exclusion constraint on a range
  (`btree_gist` for the equality columns). Swaps: a deferrable unique constraint.
- Guard a state transition with its expected state and check the affected row count:

```sql
update invoice set status = 'paid', paid_at = now()
 where invoice_id = $1 and status = 'open'
returning invoice_id;           -- no row: someone else won, or it never was open
```

## Queues and outboxes

- Claim work with `FOR UPDATE SKIP LOCKED` and a `LIMIT`, in a short transaction, with
  a partial index that matches the claim predicate and order.
- For long work, lease: the claim commits `locked_until` and a fresh token, the worker
  finishes with an update guarded by the token, and an expired lease is claimable again.

```sql
update job set status = 'running', attempts = attempts + 1,
       lease_token = gen_random_uuid(), locked_until = now() + interval '5 minutes'
 where job_id in (select job_id from job
                   where (status = 'queued' and run_after <= now())
                      or (status = 'running' and locked_until < now())
                   order by run_after limit 10
                     for update skip locked)
returning job_id, lease_token, payload;
```

- Delivery is at least once: a worker can die after the effect and before marking the
  job done. Consumers must be idempotent, keyed by a stable job or event id.
- Transactional outbox: insert the event row in the same transaction as the state
  change, so both commit or neither does. A relay drains it as above. `SKIP LOCKED`
  gives no global order; if order per aggregate matters, claim per aggregate key.
- Count attempts. After a maximum, move the job to a dead-letter state with its last
  error and alert; one poison message must not block the queue. Purge finished rows in
  batches: high-churn queue tables bloat.
- `LISTEN`/`NOTIFY` is a wake-up signal, never a queue. Notifications go out at
  commit, reach only sessions listening now, and are lost otherwise; identical
  payloads on one channel in one transaction may be merged into one. A listener must
  `LISTEN` first, then load state from the tables, then apply notifications. It needs
  a dedicated session connection, not a transaction-mode pooler.

## Short transactions

- Make no network calls inside a transaction: a slow peer holds your locks and snapshot.
- A long or idle-in-transaction session holds locks and stops vacuum removing dead rows
  across the database. Set `idle_in_transaction_session_timeout` (it ends the session)
  and, on 17+, `transaction_timeout` per role, not globally.
- Behind a transaction-mode pooler, use `SET LOCAL` or `set_config(name, value, true)`.
- Split large writes into bounded batches, each in its own transaction.

## Time and sequences inside a transaction

- `now()`, `current_timestamp` and `transaction_timestamp()` return the transaction start
  and never move within it: every row written shares one time. `statement_timestamp()`
  moves per statement; `clock_timestamp()` moves on every call.
- Use `now()` for "when this change happened"; use `clock_timestamp()` for durations,
  per-row times in a long batch, and lease checks after a long wait.
- Sequences are not transactional: a rolled-back `nextval` is never reused, and
  `ON CONFLICT` consumes values even when it inserts nothing. Never use one for gapless
  numbers such as invoice numbers; take those from a counter row, which serialises.

## Triggers

- Appropriate: invariants that must hold for every writer, including scripts and other
  services; audit rows; keeping a derived column in step. A trigger runs in the caller's
  transaction and commits or rolls back with it.
- A trap: business logic nobody sees in the application; a trigger that turns each
  insert into an update of one summary row, serialising all writers; triggers that fire
  triggers. Prefer a `CHECK`, a generated column or a constraint where one fits.
- Row-level triggers run once per row. Statement-level `AFTER` triggers with transition
  tables (`REFERENCING NEW TABLE AS ...`) see all changed rows at once and suit set-based
  audit; they take one event each, and the row-level form is not allowed on partitions.
- A `SECURITY DEFINER` trigger function must pin its search path
  (`SET search_path = pg_catalog, pg_temp`) and schema-qualify every name.
- Same-event triggers fire in name order. Write `EXECUTE FUNCTION`, not `EXECUTE PROCEDURE`.
- Test triggers in a script that runs `BEGIN`, creates the objects, writes sample rows,
  selects the outcome, then `ROLLBACK`. Benchmark write paths with the trigger on.

## Caching with views

- A view stores nothing: one shared definition, always current, recomputed per read.
- A materialized view is a cache, and its refresh policy is its invalidation rule. Write
  down the staleness allowed and who refreshes, and measure that a refresh fits.
- `REFRESH MATERIALIZED VIEW CONCURRENTLY` keeps readers unblocked. It needs a populated
  view and a unique index on plain columns with no `WHERE`. Only one refresh runs at a
  time; a plain refresh is cheaper for large changes but blocks readers.
- A materialized view holds rows computed with its owner's rights; base-table row
  security does not filter its readers. Grant it as narrowly as the data needs.

## Concurrency review checklist

- [ ] Each multi-statement use case runs in one transaction with a stated level.
- [ ] Retries: 40P01 always, 40001 at higher levels; bounded; whole transaction replayed.
- [ ] No read-then-write in separate statements without a lock, a guard or a constraint.
- [ ] Locks use the weakest sufficient mode, a consistent order and a `lock_timeout`.
- [ ] Advisory locks are transaction-scoped, or the connection is not pooled.
- [ ] Every insert-if-missing is `ON CONFLICT` on a unique index, input aggregated by key.
- [ ] Uniqueness, one-active-row and non-overlap rules are constraints.
- [ ] No hot row is updated by every request or by a trigger on every insert.
- [ ] Queues: `SKIP LOCKED` with a limit, leases, attempt caps, dead letters, idempotency.
- [ ] Events go to an outbox in the state change's transaction; `NOTIFY` only wakes.
- [ ] No network call inside a transaction; idle and transaction timeouts set per role.
- [ ] `now()` versus `clock_timestamp()` is deliberate; nothing relies on gapless sequences.
- [ ] Triggers are visible, set-based where possible, pinned if definer, and tested.
- [ ] Each materialized view has a refresh policy, a unique index and narrow grants.

## Sources
- PostgreSQL 17 documentation, 13.2 Transaction Isolation: https://www.postgresql.org/docs/17/transaction-iso.html
- PostgreSQL 17 documentation, 13.3 Explicit Locking: https://www.postgresql.org/docs/17/explicit-locking.html
- PostgreSQL 17 documentation, SELECT, the locking clause: https://www.postgresql.org/docs/17/sql-select.html
- PostgreSQL 17 documentation, INSERT, ON CONFLICT: https://www.postgresql.org/docs/17/sql-insert.html
- PostgreSQL 17 documentation, 13.4 Serialization Failure Handling: https://www.postgresql.org/docs/17/mvcc-serialization-failure-handling.html
- PostgreSQL 17 documentation, Date/Time Functions: https://www.postgresql.org/docs/17/functions-datetime.html
- PostgreSQL 17 documentation, NOTIFY, sequence functions, MERGE, REFRESH MATERIALIZED VIEW, CREATE TRIGGER, client connection defaults, and the release notes for 17.
- Dimitri Fontaine, The Art of PostgreSQL, Parts II to III and VII to VIII.
- supabase/agent-skills, skill supabase-postgres-best-practices (MIT), commit c9be0e9.
- timescale/pg-aiguide, skills design-postgres-tables and postgres-database-migration (Apache-2.0), commit 1aef6e4.
- planetscale/database-skills, skill postgres (MIT), commit f6ed002.

Rules adapted from these sources are rewritten in our own words and extended; see ../NOTICE.md.

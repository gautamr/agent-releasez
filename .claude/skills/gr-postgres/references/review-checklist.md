# Database review checklist

Read this when you review a change that touches a migration, a table, a policy, a grant, a
function, a trigger or a query that matters for speed or correctness. It sets the order of a
review and the evidence each step needs. The items are a summary for the review pass: the topic
references hold the rules and their reasons, and win where this summary is shorter.

## Contents
- How to run a review
- 1. Scope and risk
- 2. Schema
- 3. Privileges and row-level security
- 4. Migration safety
- 5. Concurrency
- 6. Queries and indexes
- 7. Operations
- 8. Tests
- Reporting findings

## How to run a review

- Read the change, its task and the contract it implements before the code. Separate what the
  contract requires, what the code does and what you would propose.
- Gather evidence instead of reasoning about it: run `scripts/lint-migration.sh` on every new
  migration, run `scripts/catalog-audit.sql` through `scripts/pg-readonly.sh` on a database the
  migration has been applied to (a local or test database, or dev with the read-only role), and
  run `EXPLAIN` for each query whose speed matters, through the same runner. Never run anything
  that writes against a shared database, and never against production.
- Apply the profiles first: a client or repository `docs/standards/postgres.md` names the schema,
  the roles, the context settings and the migration workflow, and overrides this skill.
- Work through the steps in order and stop early only for a BLOCKER that makes later steps moot.

## 1. Scope and risk

- [ ] List every object the change creates, alters, drops, grants or reads, and every new query.
- [ ] Classify the risk: personal data or location (privacy), authorisation (security), money,
      data loss, a large or hot table (availability), or none.
- [ ] Personal data, a policy, a grant or a SECURITY DEFINER function also goes to security review.

## 2. Schema

See [schema-design.md](schema-design.md).
- [ ] Each column has the narrowest correct type: `timestamptz` for instants, exact numerics or
      integer minor units for money, `uuid` for UUIDs, `text` with a CHECK rather than
      `varchar(n)` as a business rule, a range type where periods must not overlap.
- [ ] NOT NULL is the default; every nullable column has a reason.
- [ ] Business rules are constraints: natural keys UNIQUE, CHECKs for value rules, exclusion
      constraints for overlaps, foreign keys with a deliberate ON DELETE action.
- [ ] Every foreign key's referencing columns lead some index.
- [ ] No named anti-pattern: EAV, several values in one column, polymorphic foreign keys, a
      soft-delete flag without a partial unique index, a mutable natural key used as a key.
- [ ] Deleting a subject's data is possible: cascades, tombstones or erasure jobs are designed,
      and nothing personal survives in derived tables, materialized views or logs.

## 3. Privileges and row-level security

See [rls-and-privileges.md](rls-and-privileges.md), "Review checklist".
- [ ] The application role owns nothing, is not superuser or BYPASSRLS, and gets only the
      commands the code uses, per table; nothing is granted to PUBLIC.
- [ ] Every new table in an application schema has RLS enabled and a policy per command it
      allows, in the same migration as the table.
- [ ] Grants to the runtime or worker roles are made per table, in the migration that enables RLS
      on it; no default privileges grant DML on future tables (a table created without RLS would
      then be open).
- [ ] Policies target the application role, use USING and WITH CHECK where both apply, and fail
      closed: an unset or empty context (`NULLIF(current_setting(..., true), '')`) matches no row.
- [ ] Context reads are wrapped in a scalar subselect, helpers are STABLE (never IMMUTABLE), and
      the columns policies filter on are indexed.
- [ ] Every SECURITY DEFINER function pins `search_path` with `pg_temp` last, revokes EXECUTE
      from PUBLIC, grants it to the one role that needs it, checks its caller, and returns no
      more than the caller may see.
- [ ] Views over protected tables use `security_invoker = true`; materialized views over them are
      justified, since they never apply RLS.
- [ ] Evidence: the catalog audit's `rls_coverage`, `policy`, `table_privilege`,
      `security_definer` and `view` rows for the touched objects.

## 4. Migration safety

See [migrations-and-locking.md](migrations-and-locking.md), "Pre-merge migration review checklist".
- [ ] squawk reports nothing that the migration does not justify in a comment.
- [ ] Each statement's lock level and rewrite behaviour is known; ACCESS EXCLUSIVE work runs under
      a short `lock_timeout` and is brief.
- [ ] Indexes on existing tables build CONCURRENTLY, in a file the runner does not wrap in a
      transaction; constraints are added NOT VALID, then validated.
- [ ] Breaking changes use expand and contract; a backfill is batched, restartable, keeps old and
      new columns in sync, and verifies its counts.
- [ ] The migration is additive where the project requires it, never edits an applied migration,
      and has a forward plan for rolling back.

## 5. Concurrency

See [transactions-and-concurrency.md](transactions-and-concurrency.md), "Concurrency review checklist".
- [ ] Multi-statement work runs in one transaction at a chosen isolation level, and the code
      retries serialization failures and deadlocks by replaying the whole transaction.
- [ ] Check-then-act is replaced by a constraint, an upsert or a lock; lock order is consistent.
- [ ] Queue and outbox consumers claim with `FOR UPDATE SKIP LOCKED` in short transactions and
      are idempotent.
- [ ] No network call or user wait happens inside a transaction.
- [ ] Triggers enforce invariants for every writer and hide no business logic.

## 6. Queries and indexes

See [indexes-and-queries.md](indexes-and-queries.md).
- [ ] Each new hot query has a plan from `EXPLAIN (ANALYZE, BUFFERS)` on realistic data, run read
      only (DML inside `BEGIN ... ROLLBACK`, or through the runner, which refuses it).
- [ ] Each new index names the query it serves and is not a duplicate of an existing one.
- [ ] No correctness trap: NOT IN over a nullable set, an outer-join filter in WHERE, `<>` used for
      change detection, integer division, OFFSET pagination on a deep list, `SELECT *` in code.
- [ ] Queries are set-based and parameterised; no SQL is built from strings.

## 7. Operations

See [connections-and-operations.md](connections-and-operations.md), "Operations review checklist".
- [ ] Session state works with the pooler: transaction-local settings only, no session advisory
      locks or LISTEN behind a transaction-mode pooler.
- [ ] Role timeouts cover the new work; long jobs have their own role or explicit timeouts.
- [ ] Retention, vacuum and growth are considered for new large or append-only tables.

## 8. Tests

- [ ] A regression test named after the guarantee fails before the change and passes after.
- [ ] RLS is tested as the application role, never a superuser: own row visible; another user's
      row unreadable, unchangeable and undeletable; a row in another user's name rejected; no
      context sees nothing (`scripts/rls-cross-user-test.sql` is a template).
- [ ] A catalog guard test pins that every application table has RLS and that the SECURITY
      DEFINER inventory is the expected one.
- [ ] Concurrency claims have a two-connection test, not a mocked call order.

## Reporting findings

Use the delivery-protocol review format: one finding per entry,
`[BLOCKER | SHOULD | NOTE] file:line`, then what is wrong, why it matters and the fix, with the
evidence (squawk output, an audit row, a plan line). BLOCKER is reserved for a defect that would
ship data loss, a privacy or security breach, a lock that would take down traffic, or a change
that cannot be rolled forward. End with a one-line verdict. Say which checks you could not run
and why; never imply a check ran when it did not.

## Sources

- The topic references in this folder and their sources; see ../NOTICE.md.

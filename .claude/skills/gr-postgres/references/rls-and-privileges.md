# Row-level security, roles and privileges

Read this when you design or review a role, a grant, a row-level security policy, a view
over protected tables, a SECURITY DEFINER function, or the code that sets the request
identity on a connection. Baseline is PostgreSQL 15 to 17; later features carry their version.

## Contents
- Role model and grants
- Policies
- Application-set context
- Policy performance
- SECURITY DEFINER functions
- Views, materialized views and partitions
- Platforms that expose database roles over HTTP
- Testing
- Review checklist
- Sources

## Role model and grants

Keep four roles apart: the **owner** `app_owner` owns the objects and runs migrations only; the
**runtime** `app_runtime`, the web or API login, owns nothing, is NOSUPERUSER and NOBYPASSRLS
and holds explicit grants only; the **worker** `app_worker` is a separate login built the same
way for background jobs and service work; the **review** role `app_review` reads.
- Never let the application connect as a table owner. Superusers and BYPASSRLS roles always
  skip RLS; owners skip it unless the table has FORCE ROW LEVEL SECURITY.
- Never make the runtime or worker role a member of the owner: a member that inherits its
  privileges skips RLS too. BYPASSRLS is not inherited, but a member that may `SET ROLE` to
  such a role can leave RLS at will.
- Give the review role SELECT on approved objects, a statement timeout and
  `default_transaction_read_only = on`; a session can undo that default, so withhold write grants.
- Withhold `pg_read_all_stats` (and `pg_monitor`, which includes it) from the review role: it
  shows every session's query text in `pg_stat_activity` and `pg_stat_statements`, with literals,
  personal data and role DDL PASSWORDs in clear. Grant it only for a slow-query investigation, or
  expose a SECURITY DEFINER function, owned by a role holding it, that omits the query text.

Refuse to start when the runtime or worker role can escape RLS. Pass the application schemas
as `$1` and exit if any column is true; `'MEMBER'` also catches NOINHERIT memberships. On PG 15
a CREATEROLE role can grant itself `app_owner`, and a REPLICATION role can read every row
through logical decoding, regardless of grants and RLS. This list is the minimum: also refuse
membership in `pg_execute_server_program` and the server-file roles.

```sql
SELECT r.rolsuper, r.rolbypassrls, r.rolcreaterole, r.rolreplication,
       EXISTS (SELECT 1 FROM pg_roles b
               WHERE (b.rolsuper OR b.rolbypassrls OR b.rolcreaterole OR b.rolreplication)
                 AND b.oid <> r.oid AND pg_has_role(r.oid, b.oid, 'MEMBER')) AS can_become_privileged,
       EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
               WHERE n.nspname = ANY ($1::text[])
                 AND pg_has_role(r.oid, c.relowner, 'MEMBER')) AS owns_tables
FROM pg_roles r WHERE r.rolname = current_user;
```

- Revoke what PUBLIC gets for free: EXECUTE on new functions, CONNECT and TEMPORARY on
  databases. Schema `public` gives PUBLIC only USAGE on clusters created on PG 15+, but an
  upgraded cluster may still give it CREATE.
- Grant USAGE on each schema the runtime role needs, since without it the role cannot look up
  anything inside; never grant it CREATE there. Freeze identity columns with column grants: a
  table-level grant covers every column, and a later column REVOKE leaves it in force.

```sql
REVOKE ALL ON DATABASE appdb FROM PUBLIC;
GRANT CONNECT ON DATABASE appdb TO app_runtime;
REVOKE CREATE ON SCHEMA public FROM PUBLIC;                   -- matters on upgraded clusters
GRANT USAGE ON SCHEMA app TO app_runtime;
GRANT SELECT, INSERT ON app.documents TO app_runtime;
GRANT UPDATE (title, body) ON app.documents TO app_runtime;   -- owner_id stays fixed
```

- Never set default DML grants on tables for `app_runtime` or `app_worker`: a table or partition
  created later without RLS is then readable at once, failing open. Grant per table, in the
  migration that enables and forces RLS and creates its policies; the guard under Testing fails
  on any grant to those roles on a table without RLS.
- Use default privileges only where they cannot expose rows: USAGE on sequences (no row data;
  `serial` defaults need it, identity columns do not) and revoking EXECUTE from PUBLIC:

```sql
ALTER DEFAULT PRIVILEGES FOR ROLE app_owner IN SCHEMA app GRANT USAGE ON SEQUENCES TO app_runtime;
ALTER DEFAULT PRIVILEGES FOR ROLE app_owner REVOKE EXECUTE ON FUNCTIONS FROM PUBLIC;
```

- Default privileges bind to the creating role; objects another role creates get none. Write
  the EXECUTE revoke without IN SCHEMA: per-schema entries only add to the global defaults.

## Policies

- WITH CHECK tests only the new row. If a USING branch lets a user reach another user's row (a
  bypass on a role setting, a broad service branch), that user can also take the row by setting the
  owner column to themselves, and WITH CHECK passes. Freeze owner columns with column-level UPDATE
  grants, and test the takeover.

- ENABLE applies RLS to everyone but the owner, superusers and BYPASSRLS roles; FORCE adds the
  owner. Enable it on every table with user data, and FORCE it by default as defence in depth (a
  profile may override); a data migration run as the owner then silently updates zero rows (see
  migrations-and-locking.md).
- An RLS table with no policy for the role and command denies everything: safe, but it looks like an outage.
- Write one policy per command rather than FOR ALL, always `TO` a named role. Without TO the
  policy applies to PUBLIC, every role including later ones. TO only picks whom it filters, so
  every policy still needs a row predicate.
- USING filters existing rows silently: a failing row is invisible, and UPDATE or DELETE skip
  it, even when SELECT shows it. WITH CHECK tests the new row of an INSERT or UPDATE and raises
  SQLSTATE 42501 when it fails. NULL counts as false in both.
- UPDATE needs three parts. USING picks the rows a user may target. WITH CHECK says what a row
  may become; omitted, it defaults to USING, so a row can move anywhere USING matches, such as
  another account the user belongs to. And a SELECT policy on the same rows: when the UPDATE
  reads columns (WHERE, RETURNING, a SET expression), SELECT policies apply too, and without
  one `UPDATE ... WHERE id = $1` affects zero rows, silently.
- Per command and role, at least one permissive policy must pass (ORed) and every restrictive
  one must pass (ANDed); restrictive policies alone grant nothing. Grant with permissive
  policies, and add a restrictive guard that later permissive policies cannot widen:

```sql
CREATE POLICY documents_select ON app.documents FOR SELECT TO app_runtime
  USING (owner_id = (SELECT app.current_user_id()));
CREATE POLICY documents_update ON app.documents FOR UPDATE TO app_runtime
  USING (owner_id = (SELECT app.current_user_id()))
  WITH CHECK (owner_id = (SELECT app.current_user_id()));
CREATE POLICY documents_need_actor ON app.documents AS RESTRICTIVE FOR ALL TO app_runtime
  USING ((SELECT app.current_user_id()) IS NOT NULL)
  WITH CHECK ((SELECT app.current_user_id()) IS NOT NULL);
```

- RLS does not cover TRUNCATE, so never grant it to the runtime role. Unique and foreign key checks
  bypass RLS, so their errors can reveal a hidden row; avoid cross-tenant uniqueness on secrets.

## Application-set context

One runtime role serves every request. The application verifies the caller (for example a
signed token) and sets the identity as transaction-local settings, in the same transaction:

```sql
BEGIN;
SELECT set_config('app.user_id', $1, true), set_config('app.actor_type', 'user', true);
-- the request's queries
COMMIT;
```

- Use `set_config(name, $1, true)`: SET and SET LOCAL take no bind parameters, which invites
  interpolating the id into SQL text. Local values end at COMMIT or ROLLBACK, so they suit
  transaction-mode poolers. A session value (plain SET, or `set_config(..., false)`) stays on
  the connection, and the next client acts as the last user.
- Run set_config and the queries on one client in one explicit transaction. Outside a
  transaction block a local value lasts one statement, and the next query has no context.

**Fail closed.** `current_setting(name, true)` returns NULL in a session that never set the
name, but `''` for the rest of the session once a local value has expired; a pooled connection
shows both. Without `missing_ok` it errors in the first state and returns `''` in the second,
so it guards nothing. Read the context through one STABLE helper: a missing value becomes NULL
and matches no row, and a malformed one fails the cast.

```sql
CREATE FUNCTION app.current_user_id() RETURNS uuid LANGUAGE sql STABLE
AS $$ SELECT NULLIF(current_setting('app.user_id', true), '')::uuid $$;

-- WRONG: after an earlier request on the connection, '' matches every row whose owner_ref is ''
USING (owner_ref = current_setting('app.user_id', true))
-- WRONG: '' <> 'user' is true, so an expired context takes the non-user branch
USING (current_setting('app.actor_type', true) <> 'user')
```

- Compare a typed value with `=`. Never use `<>`, `NOT IN`, `IS NOT DISTINCT FROM` (it matches
  NULL owners) or `coalesce(setting, owner_id)`, which turns no context into "match all".
- Test the no-context case on a connection that already served a request, not only a fresh one.

**Actor types.** Put the actor kind in `app.actor_type` (`user`, `device`) and its id in a
matching setting, each read through a NULLIF helper and tested with `=` in every policy that
admits it. Service work that reads across users runs as `app_worker`, under policies `TO
app_worker` that name the worker (`app.service = 'outbox_dispatcher'`). A policy `TO
app_runtime` never has a service branch: any SQL injection in the web runtime could take it.

**The residual risk, and the main weakness of this design.** The runtime role can call set_config
itself, so a SQL injection or code bug that sets another id acts as that user. Revoking EXECUTE
on set_config does not help, since SET LOCAL still works. Defend:
- Bind every value; build no SQL from strings; no dynamic SQL in functions (`format('%I')`
  for identifiers if unavoidable). One module sets the context, and a lint fails on any other.
- Optionally verify the context: pass the signed token, or an HMAC over the id, `pg_backend_pid()`
  and `transaction_timestamp()` (fixed for the transaction), that a SECURITY DEFINER helper checks
  with a key only it can read, returning NULL on failure. That stops an injection, not a
  compromised application. Not `txid_current()`: it burns an ID per request and fails on replicas.

## Policy performance

- Wrap the context lookup in a scalar subselect: `owner_id = (SELECT app.current_user_id())`.
  An uncorrelated subselect becomes an InitPlan, run once per statement, and its value can drive
  an index scan. A bare call in a filter may run once per row.
- It works only when nothing inside refers to the row: `(SELECT app.is_member(account_id))` is
  a correlated SubPlan, run per row. Move the column out: `account_id IN (SELECT
  app.my_account_ids())` runs once and hashes the result.
- Mark helpers STABLE: they read state and write nothing. IMMUTABLE lets the planner fold one
  request's value into a cached plan. Index every column a policy filters on, and on hot paths
  the policy column together with the query column.
- Policy conditions run before the query's own, unless those are LEAKPROOF. An index condition
  runs before the policy, so under RLS only leakproof operators can use an index. Equality on
  integers, text and uuid is leakproof; `LIKE` and jsonb `@>` are not, so a GIN index for
  `body @> $1` goes unused. Check `pg_proc.proleakproof`. Only a superuser can mark a function
  LEAKPROOF; do so only when it has no side effects and no input-dependent errors.
- Read plans as the runtime role with a context set (`SET ROLE`, set_config, EXPLAIN, ROLLBACK);
  a superuser or owner sees a plan without the policy. EXPLAIN ANALYZE executes the statement.

## SECURITY DEFINER functions

A definer function runs with its owner's privileges and RLS exemptions. Use one only where the
caller must not hold the privilege itself, such as a membership lookup many policies share.

```sql
BEGIN;
CREATE FUNCTION app_private.my_account_ids() RETURNS SETOF uuid
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, pg_temp
AS $$ SELECT m.account_id FROM app.memberships m WHERE m.user_id = app.current_user_id() $$;
ALTER FUNCTION app_private.my_account_ids() OWNER TO app_definer;  -- needs CREATE on the schema
REVOKE ALL ON FUNCTION app_private.my_account_ids() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION app_private.my_account_ids() TO app_runtime;
COMMIT;
```

- Pin search_path, or the caller's path decides what the body resolves, and the temporary
  schema, which any role with TEMP can fill, is searched first for tables. List trusted schemas
  with `pg_temp` last, or use `''` and qualify every name: an empty path still searches pg_temp.
- Give it a dedicated NOLOGIN owner with only the grants the body needs: never a superuser, and
  preferably not the table owner, which skips RLS on all its tables. If that owner is subject
  to RLS, give it policies `TO app_definer`.
- Create, revoke and grant in one transaction, since PUBLIC can execute a new function until the
  revoke. Grant EXECUTE to every caller, including the role whose policy calls it: a policy runs
  with the querying role's rights, so without EXECUTE every query on the table fails.
- Check the caller inside, taking the actor from the context, never from arguments. When the
  function takes an id, `RAISE EXCEPTION ... USING ERRCODE = '42501'` unless a membership row
  links that id to `app.current_user_id()`.
- Never return more rows or columns than the caller could read directly: a helper that returns
  any account's members unguarded defeats every policy. Called from a policy, it reads other
  tables unlimited by their RLS, so return booleans or the actor's own ids, never data. Keep
  them few and small, in a schema the API does not expose, and pin the inventory in a test.

## Views, materialized views and partitions

- A view reads its base tables with its owner's privileges and policies, so a view owned by the
  table owner shows every row to anyone who may select from it. Since PG 15, create views over
  RLS tables `WITH (security_invoker = true)` so the caller's grants and policies apply. A
  deliberate definer view must filter rows itself, be `security_barrier` so the caller's
  non-leakproof conditions cannot run before its filter, and be documented.
- Materialized views have no RLS: ENABLE ROW LEVEL SECURITY fails on them, and they hold what
  their owner could read at REFRESH, visible to anyone with SELECT. Keep them away from the
  runtime role, or serve them only through a filtering function or view.
- A query on a partitioned table checks grants and policies on the parent only; a query on a
  partition uses the partition's own grants and RLS, off by default. Grant the application
  roles only on the parent: a partition grant without RLS shows every row (the guard fails).

## Platforms that expose database roles over HTTP

Some platforms put a gateway in front of the database (for example a PostgREST-style REST API)
that maps callers to roles such as `anon` and `authenticated`. What they reach is public.
- Grant them nothing in private schemas: no USAGE, table or function grants, and no default
  privileges (`pg_default_acl`) that would add some later. Assert this in a test.
- In exposed schemas: RLS on every table, security_invoker on every view, no definer functions.
- Never put a service key, or any credential that maps to an owner or BYPASSRLS role, in a
  client (browser, mobile app, device). Treat it as a superuser password.
- Never base a policy on a claim the user can edit, such as JWT user metadata, which the
  platform's auth API lets the user change. Use server-set claims (app metadata) or a table.

## Testing

Run RLS tests as the runtime role, and as `app_worker` for its policies, by logging in or by
`SET ROLE` in the harness; a superuser or the owner skips the policies under test. Cover each
table and command:

| Context | SELECT | INSERT | UPDATE | DELETE |
| --- | --- | --- | --- | --- |
| Row's owner | sees it | allowed | allowed; changing owner rejected | allowed |
| Another user | zero rows | rejected (42501) | zero rows affected | zero rows affected |
| No context, fresh and reused connection | zero rows | rejected | zero rows affected | zero rows affected |

- Test every setting the policies read, not only the user id: a bypass branch on a role or actor
  setting passes a test that varies only the user. Set each unset and empty, as on a pooled
  connection that already served a request. `scripts/rls-cross-user-test.sql` lists them from the
  policies and refuses to run until each has a value.

- Add a row per actor type the table admits. Assert results, not the absence of errors, and
  assert that the context is gone after COMMIT on the same connection.
- A catalog guard in CI must return no rows: any table, partitions included, that the
  application roles reach by a table or column grant (PUBLIC's too) without RLS and a policy.
  A second check requires RLS and a policy on every table with `NOT c.relispartition`.

```sql
SELECT c.oid::regclass AS "table", r.rolname
FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
CROSS JOIN pg_roles r
WHERE n.nspname = ANY ('{app}') AND c.relkind IN ('r', 'p')
  AND r.rolname IN ('app_runtime', 'app_worker')
  AND (has_any_column_privilege(r.oid, c.oid, 'SELECT, INSERT, UPDATE, REFERENCES')
       OR has_table_privilege(r.oid, c.oid, 'DELETE, TRUNCATE, TRIGGER'))
  AND (NOT c.relrowsecurity OR NOT EXISTS (SELECT 1 FROM pg_policy p WHERE p.polrelid = c.oid));
```

- Also fail on a policy with `polroles = '{0}'` (PUBLIC) or a runtime grant outside a list. Pin
  the SECURITY DEFINER inventory: compare `prosecdef` functions with owner, `proconfig` and
  `proacl` to a checked-in list; a new one, no search_path, or NULL `proacl` (PUBLIC) fails.

## Review checklist

- [ ] The runtime and worker roles own nothing, are not and cannot become SUPERUSER, BYPASSRLS, CREATEROLE, REPLICATION or the owner, and the application checks this at startup.
- [ ] Each new table has RLS enabled and forced (unless a profile overrides), per-command policies `TO` the runtime role, each with a row predicate, and its grants in the same migration; no default privileges grant DML on tables.
- [ ] The review role holds no `pg_read_all_stats` or `pg_monitor` outside an investigation.
- [ ] UPDATE has explicit USING and WITH CHECK, a SELECT policy covers the same rows, and identity columns are not updatable.
- [ ] Context is set by `set_config(..., true)` with a bound parameter, in the request's transaction, from one module; it is read through a NULLIF helper, compared by `=` with a typed value, inside `(SELECT ...)`.
- [ ] Service work runs as `app_worker`; no policy `TO app_runtime` has a service branch; context verification, if any, binds no `txid_current()`.
- [ ] Policy columns are indexed; plans were read as the runtime role; no index depends on a non-leakproof operator.
- [ ] PUBLIC is revoked, schema USAGE is explicit, the runtime role has no CREATE, and the owner's default privileges revoke EXECUTE from PUBLIC.
- [ ] Each definer function pins search_path, has a dedicated owner, is granted only to its callers, guards the caller, and is inventoried.
- [ ] Views are security_invoker or documented; no materialized view exposes other users' rows; partitions carry no grants of their own.
- [ ] API gateway roles have no grants in private schemas, no client holds a bypass key, and no policy reads a user-editable claim.
- [ ] Tests cover the context matrix as the runtime role; the guard test (grants without RLS, partitions included) and the definer inventory are updated.

## Sources
- PostgreSQL 17 docs: Row Security Policies; CREATE POLICY; CREATE FUNCTION (Writing SECURITY
  DEFINER Functions Safely); GRANT and Privileges; ALTER DEFAULT PRIVILEGES; CREATE VIEW.
- PostgreSQL 17 docs: System Administration Functions (set_config, current_setting, replication
  management); Predefined Roles; pg_stat_statements; Hot Standby.
- PostgreSQL 15 docs: CREATE ROLE (CREATEROLE). Supabase docs: Row Level Security (user metadata).
- supabase/agent-skills, `supabase-postgres-best-practices` and `supabase`, commit c9be0e9 (MIT): security rules.
- timescale/pg-aiguide, `schema-exploration`, commit 1aef6e4 (Apache-2.0): security and routines.
- planetscale/database-skills, skill `postgres`, commit f6ed002 (MIT): transaction pooling.
- Checked on PostgreSQL 17.11 in a scratch database: context states, policies, plans, partition
  grants, decoding past RLS, query text, txid_current on a standby; CREATEROLE on 15.20.

Rules adapted from these sources are rewritten in our own words and extended; see ../NOTICE.md.

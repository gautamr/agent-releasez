-- gr-postgres catalog audit. Read-only; run it through the read-only runner:
--   scripts/pg-readonly.sh -f scripts/catalog-audit.sql
-- Each query is one check and names itself in the first column. Rows are findings to judge,
-- not verdicts: read them with references/rls-and-privileges.md and the review checklist.
-- Every query skips system schemas and the schemas common managed platforms create for
-- themselves (the `ex` list at the top of each query). Add your platform's schemas there.
-- Queries read the catalogs only: no table data, no query text from other sessions.

-- 0. Excluded schemas that exist here: every check below skips them. On a database that is not
--    the managed platform these names come from, a schema named like this is skipped by mistake;
--    remove it from the lists.
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'excluded_schema' as check, n.nspname as schema
from pg_namespace n
where n.nspname in (select s from ex) and n.nspname not in ('pg_catalog', 'information_schema', 'pg_toast')
order by 2;

-- 1. Tables and their row-level security. Tables without RLS sort first.
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'rls_coverage' as check, n.nspname as schema, c.relname as "table", c.relrowsecurity as rls_enabled,
       c.relforcerowsecurity as rls_forced, (select count(*) from pg_policy p where p.polrelid = c.oid) as policies,
       pg_get_userbyid(c.relowner) as owner
from pg_class c join pg_namespace n on n.oid = c.relnamespace
where c.relkind in ('r', 'p') and n.nspname not in (select s from ex) and n.nspname not like 'pg_temp%'
order by c.relrowsecurity, policies, 2, 3;

-- 2. Policies, with flags for the usual mistakes:
--    to_public: the policy applies to every role.
--    inline_context_not_fail_closed: a current_setting() call in the policy text is not wrapped
--      in NULLIF(..., ''), so an expired transaction-local value ('') may compare true or raise.
--    inline_context_per_row: a current_setting() call in the policy text is not inside a scalar
--      subselect, so it runs once per row.
--    Both look at the policy text only: a policy that calls a helper function shows false here;
--    check 2b checks the helpers.
--    insert_without_check: an INSERT policy with no WITH CHECK (ALL reuses USING for new rows).
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'policy' as check, p.schemaname as schema, p.tablename as "table", p.policyname as policy, p.cmd, p.permissive,
       array_to_string(p.roles, ',') as roles,
       ('public' = any (p.roles)) as to_public,
       (regexp_count(lower(coalesce(p.qual, '') || ' ' || coalesce(p.with_check, '')), 'current_setting[(]')
        > regexp_count(lower(coalesce(p.qual, '') || ' ' || coalesce(p.with_check, '')), 'nullif[(](pg_catalog[.])?current_setting[(]'))
         as inline_context_not_fail_closed,
       (regexp_count(lower(coalesce(p.qual, '') || ' ' || coalesce(p.with_check, '')), 'current_setting[(]')
        > regexp_count(lower(coalesce(p.qual, '') || ' ' || coalesce(p.with_check, '')), 'select [(]*(nullif[(])?(pg_catalog[.])?current_setting[(]'))
         as inline_context_per_row,
       (p.cmd = 'INSERT' and p.with_check is null) as insert_without_check,
       p.qual as using_expr, p.with_check as check_expr
from pg_policies p
where p.schemaname not in (select s from ex)
order by 2, 3, 4;

-- 2b. Functions that read a request setting (the helpers policies call). A helper must be
--     STABLE, never IMMUTABLE (an IMMUTABLE one can be folded into a cached plan with the first
--     caller's value), and must turn an empty setting into NULL.
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'context_helper' as check, n.nspname as schema, p.proname as function,
       case p.provolatile when 'i' then 'IMMUTABLE' when 's' then 'STABLE' else 'VOLATILE' end as volatility,
       (p.provolatile = 'i') as immutable_helper,
       (regexp_count(lower(p.prosrc), 'current_setting[(]') > regexp_count(lower(p.prosrc), 'nullif[(](pg_catalog[.])?current_setting[(]'))
         as not_fail_closed,
       p.prosecdef as security_definer
from pg_proc p join pg_namespace n on n.oid = p.pronamespace
where n.nspname not in (select s from ex) and lower(p.prosrc) like '%current_setting(%'
order by immutable_helper desc, not_fail_closed desc, 2, 3;

-- 3. Table privileges held by roles other than the owner. grantee '-' is PUBLIC.
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'table_privilege' as check, n.nspname as schema, c.relname as "table",
       case when a.grantee = 0 then '-' else pg_get_userbyid(a.grantee) end as grantee,
       string_agg(a.privilege_type, ',' order by a.privilege_type) as privileges
from pg_class c join pg_namespace n on n.oid = c.relnamespace
cross join lateral aclexplode(coalesce(c.relacl, acldefault('r', c.relowner))) a
where c.relkind in ('r', 'p', 'v', 'm') and n.nspname not in (select s from ex) and a.grantee <> c.relowner
group by 2, 3, 4
order by 2, 3, 4;

-- 3b. Column-level privileges, which add to (never narrow) any table-level grant above.
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'column_privilege' as check, n.nspname as schema, c.relname as "table", a.attname as "column",
       case when x.grantee = 0 then '-' else pg_get_userbyid(x.grantee) end as grantee,
       string_agg(x.privilege_type, ',' order by x.privilege_type) as privileges
from pg_attribute a join pg_class c on c.oid = a.attrelid join pg_namespace n on n.oid = c.relnamespace
cross join lateral aclexplode(a.attacl) x
where a.attacl is not null and not a.attisdropped and n.nspname not in (select s from ex)
group by 2, 3, 4, 5
order by 2, 3, 4, 5;

-- 4. Roles that can log in or skip security. Look for application roles that are superuser,
--    BYPASSRLS, REPLICATION (logical decoding reads every row), CREATEROLE, or own the tables
--    they serve (compare with the owners in check 1).
select 'role' as check, r.rolname as role, r.rolcanlogin as can_login, r.rolsuper as superuser,
       r.rolbypassrls as bypass_rls, r.rolreplication as replication, r.rolcreaterole as create_role,
       r.rolcreatedb as create_db,
       (select string_agg(s, ', ') from pg_db_role_setting d, unnest(d.setconfig) s
         where d.setrole = r.oid and (s like '%timeout%' or s like '%read_only%' or s like 'search_path%')) as role_settings
from pg_roles r
where r.rolname !~ '^pg_'
order by r.rolsuper desc, r.rolbypassrls desc, r.rolname;

-- 5. SECURITY DEFINER functions: each must pin search_path, must not be executable by PUBLIC,
--    and must check its caller inside. A finding: pins_search_path false, pg_temp_last false (an
--    unlisted pg_temp is searched first), or public_execute true. Also check by hand that no schema
--    in the path is writable by roles other than the owner. search_path="" also shows
--    pg_temp_last false: that is safe only if every name in the body is schema-qualified.
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'security_definer' as check, n.nspname as schema, p.proname as function, pg_get_function_identity_arguments(p.oid) as args,
       pg_get_userbyid(p.proowner) as owner,
       coalesce((select s from unnest(p.proconfig) s where s like 'search_path=%'), '') as search_path,
       exists (select 1 from unnest(p.proconfig) s where s like 'search_path=%') as pins_search_path,
       exists (select 1 from unnest(p.proconfig) s
               where s like 'search_path=%' and regexp_replace(lower(s), '[ "]', '', 'g') ~ '(^search_path=|,)pg_temp$') as pg_temp_last,
       exists (select 1 from aclexplode(coalesce(p.proacl, acldefault('f', p.proowner))) a
               where a.grantee = 0 and a.privilege_type = 'EXECUTE') as public_execute,
       (select string_agg(pg_get_userbyid(a.grantee), ',') from aclexplode(coalesce(p.proacl, acldefault('f', p.proowner))) a
         where a.grantee <> 0 and a.privilege_type = 'EXECUTE') as execute_roles
from pg_proc p join pg_namespace n on n.oid = p.pronamespace
where p.prosecdef and n.nspname not in (select s from ex)
order by pins_search_path, pg_temp_last, public_execute desc, 2, 3;

-- 6. Views that run as their owner (no security_invoker), and materialized views, which never
--    apply the row-level security of the tables they read.
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'view' as check, n.nspname as schema, c.relname as view,
       case c.relkind when 'm' then 'materialized' else 'view' end as kind,
       coalesce(array_to_string(c.reloptions, ','), '') as options,
       (c.relkind = 'v' and not exists (select 1 from unnest(coalesce(c.reloptions, '{}')) o
          where lower(o) in ('security_invoker=true', 'security_invoker=on', 'security_invoker=1', 'security_invoker=yes')))
         as runs_as_owner
from pg_class c join pg_namespace n on n.oid = c.relnamespace
where c.relkind in ('v', 'm') and n.nspname not in (select s from ex)
order by 2, 3;

-- 7. Default privileges: what future tables, sequences and functions will grant.
select 'default_privilege' as check, pg_get_userbyid(d.defaclrole) as for_role,
       coalesce(n.nspname, '(all schemas)') as schema,
       case d.defaclobjtype when 'r' then 'tables' when 'S' then 'sequences' when 'f' then 'functions'
            when 'T' then 'types' when 'n' then 'schemas' end as objects,
       array_to_string(d.defaclacl, ',') as acl
from pg_default_acl d left join pg_namespace n on n.oid = d.defaclnamespace
order by 2, 3, 4;

-- 8. Foreign keys with no index whose leading columns are the key's columns. Deletes and key
--    updates on the parent then scan the child.
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'fk_without_index' as check, n.nspname as schema, c.conrelid::regclass::text as "table", c.conname as constraint_name,
       (select string_agg(a.attname, ',' order by k.ord) from unnest(c.conkey) with ordinality k(attnum, ord)
          join pg_attribute a on a.attrelid = c.conrelid and a.attnum = k.attnum) as columns
from pg_constraint c join pg_namespace n on n.oid = c.connamespace
where c.contype = 'f' and n.nspname not in (select s from ex)
  and not exists (
    select 1 from pg_index i
    where i.indrelid = c.conrelid
      and (string_to_array(i.indkey::text, ' ')::int2[])[1:cardinality(c.conkey)] @> c.conkey
      and (string_to_array(i.indkey::text, ' ')::int2[])[1:cardinality(c.conkey)] <@ c.conkey)
order by 2, 3, 4;

-- 9. Tables without a primary key.
with ex(s) as (values ('pg_catalog'), ('information_schema'), ('pg_toast'), ('auth'), ('storage'), ('realtime'),
  ('_realtime'), ('extensions'), ('graphql'), ('graphql_public'), ('vault'), ('net'), ('pgsodium'), ('pgsodium_masks'),
  ('supabase_functions'), ('supabase_migrations'), ('cron'), ('pgbouncer'), ('topology'), ('tiger'), ('tiger_data'))
select 'table_without_pk' as check, n.nspname as schema, c.relname as "table"
from pg_class c join pg_namespace n on n.oid = c.relnamespace
where c.relkind in ('r', 'p') and n.nspname not in (select s from ex)
  and not exists (select 1 from pg_constraint k where k.conrelid = c.oid and k.contype = 'p')
order by 2, 3;

-- 10. Indexes never scanned since statistics were last reset (not unique, not a constraint).
--     Check the reset time and replicas before dropping any.
select 'unused_index' as check, s.schemaname as schema, s.relname as "table", s.indexrelname as index,
       pg_size_pretty(pg_relation_size(s.indexrelid)) as size, s.idx_scan as scans
from pg_stat_user_indexes s join pg_index i on i.indexrelid = s.indexrelid
where s.idx_scan = 0 and not i.indisunique and not i.indisprimary
  and not exists (select 1 from pg_constraint c where c.conindid = s.indexrelid)
order by pg_relation_size(s.indexrelid) desc;

-- 11. Duplicate indexes: same table, columns, operator classes, expressions and predicate.
select 'duplicate_index' as check, i.indrelid::regclass::text as "table",
       string_agg(i.indexrelid::regclass::text, ' = ' order by i.indexrelid::regclass::text) as indexes
from pg_index i join pg_class c on c.oid = i.indrelid join pg_namespace n on n.oid = c.relnamespace
where n.nspname not in ('pg_catalog', 'information_schema', 'pg_toast')
group by i.indrelid, i.indkey::text, i.indclass::text, coalesce(pg_get_expr(i.indexprs, i.indrelid), ''),
         coalesce(pg_get_expr(i.indpred, i.indrelid), '')
having count(*) > 1;

-- 12. Extensions and the schema each lives in.
select 'extension' as check, e.extname as extension, e.extversion as version, n.nspname as schema
from pg_extension e join pg_namespace n on n.oid = e.extnamespace
order by 2;

-- 13. Sessions by role and state, the oldest open transaction, and anything idle in a transaction.
--     No query text is read.
select 'sessions' as check, coalesce(a.usename, '(background)') as role, coalesce(a.state, '-') as state, count(*) as sessions,
       max(now() - a.xact_start) as oldest_transaction
from pg_stat_activity a
where a.pid <> pg_backend_pid()
group by 2, 3
order by oldest_transaction desc nulls last;

-- 14. Transaction ID age per database; plan a freeze well before 1 billion.
select 'xid_age' as check, d.datname as database, age(d.datfrozenxid) as xid_age,
       round(100.0 * age(d.datfrozenxid) / 2147483648, 1) as percent_of_limit
from pg_database d
order by 3 desc;

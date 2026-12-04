-- Cross-user row-level security test, as a template. Copy it next to your tests, replace the
-- names in the first block, and run it on a fresh connection to a throwaway or test database,
-- never a shared one: it writes rows and always rolls them back.
--   psql -X -v ON_ERROR_STOP=1 -f rls-cross-user-test.sql "$TEST_DATABASE_URL"
-- Run it as a role that is a member of the application role (SET ROLE needs that), usually
-- app_owner (the migration role) or a superuser of the throwaway database. Every check runs as the application
-- role, so the policies really apply, FORCE ROW LEVEL SECURITY included.
-- It raises an exception at the first broken guarantee. See references/rls-and-privileges.md,
-- "Testing". A refusal counts whether it is silent (0 rows), a policy error (42501) or a
-- column-privilege error (also 42501).

begin;

create temporary table rls_test_config on commit drop as
select
  'app'::text         as schema_name,   -- schema of the table under test
  'documents'::text   as table_name,    -- table under test
  'owner_id'::text    as owner_column,  -- column the policies compare with the context
  'body'::text        as update_column, -- a column the application role may UPDATE (with column
                                        -- grants, a granted one); it must have a default or allow
                                        -- NULL, since the checks set it to DEFAULT
  'app_runtime'::text as app_role,      -- the role the application connects as
  'app.user_id'::text as context_name,  -- the transaction-local setting the policies read
  '{}'::text[]        as extra_settings, -- every other setting a normal request sets, as
                                        -- 'name=value', for example '{app.role=user}'; each is
                                        -- also tested unset and empty
  gen_random_uuid()   as user_a,
  gen_random_uuid()   as user_b;
grant select on rls_test_config to public;

do $$
declare
  c record;
  t text;
  n bigint;
  refused boolean;
  kv text;
  -- Extra columns the table needs on INSERT, as ", col1, col2" and ", 'v1', 'v2'"; empty if none.
  extra_cols text := '';
  extra_vals text := '';
begin
  select * into c from rls_test_config;
  t := format('%I.%I', c.schema_name, c.table_name);

  -- Every setting the table's policies read must be listed (the user id, or extra_settings), so
  -- none is left untested. Policies that read settings only through helper functions are not
  -- seen here: list those settings by hand.
  for kv in
    select distinct m[1] from pg_policies p,
      regexp_matches(coalesce(p.qual, '') || ' ' || coalesce(p.with_check, ''), 'current_setting[(]''([^'']+)''', 'g') m
    where p.schemaname = c.schema_name and p.tablename = c.table_name
  loop
    if kv <> c.context_name and not exists (select 1 from unnest(c.extra_settings) e where split_part(e, '=', 1) = kv) then
      raise exception 'SETUP: the policies on % read %; add it to extra_settings with the value a normal request sets', t, kv;
    end if;
  end loop;
  execute format('set local role %I', c.app_role);

  -- 1. No context, never set on this connection (current_setting(..., true) is NULL): nothing is
  --    visible and nothing can be written. Needs a fresh connection with no role or database
  --    default for the setting.
  foreach kv in array c.extra_settings loop
    if current_setting(split_part(kv, '=', 1), true) is not null then
      raise exception 'SETUP: % is already set on this connection; use a fresh connection', split_part(kv, '=', 1);
    end if;
  end loop;
  if current_setting(c.context_name, true) is not null then
    raise exception 'SETUP: % is already set on this connection; use a fresh connection', c.context_name;
  end if;
  execute format('select count(*) from %s', t) into n;
  if n <> 0 then raise exception 'FAIL 1: a never-set context sees % rows', n; end if;
  refused := false;
  begin
    execute format('insert into %s (%I%s) values ($1%s)', t, c.owner_column, extra_cols, extra_vals) using c.user_a;
  exception when insufficient_privilege or check_violation or invalid_text_representation then refused := true;
  end;
  if not refused then raise exception 'FAIL 2: a never-set context can insert a row'; end if;
  -- (UPDATE and DELETE with a never-set context are checked in step 6, once a row exists.)

  -- 2. User A inserts and sees their own row. This also seeds the row (as the application role,
  --    so it works under FORCE). If the application never inserts into this table, seed it as a
  --    superuser or BYPASSRLS role instead and drop this check.
  perform set_config(c.context_name, c.user_a::text, true);
  foreach kv in array c.extra_settings loop
    perform set_config(split_part(kv, '=', 1), substr(kv, length(split_part(kv, '=', 1)) + 2), true);
  end loop;
  execute format('insert into %s (%I%s) values ($1%s)', t, c.owner_column, extra_cols, extra_vals) using c.user_a;
  execute format('select count(*) from %s where %I = $1', t, c.owner_column) into n using c.user_a;
  if n <> 1 then raise exception 'FAIL 3: the owner cannot see their own row (% rows)', n; end if;

  -- 3. User A cannot give the row to user B (WITH CHECK on UPDATE, or no UPDATE on the column).
  refused := false;
  begin
    execute format('update %s set %I = $2 where %I = $1', t, c.owner_column, c.owner_column) using c.user_a, c.user_b;
    get diagnostics n = row_count;
    refused := (n = 0);
  exception when insufficient_privilege or check_violation then refused := true;
  end;
  if not refused then raise exception 'FAIL 4: the owner can move their row to another user'; end if;

  -- 4. User B sees nothing of A's, and cannot change, delete or create rows in A's name.
  perform set_config(c.context_name, c.user_b::text, true);
  execute format('select count(*) from %s where %I = $1', t, c.owner_column) into n using c.user_a;
  if n <> 0 then raise exception 'FAIL 5: another user can read the row'; end if;
  refused := false;
  begin
    -- No WHERE and a constant value: the statement reads nothing, so only the UPDATE policy's
    -- USING decides which rows change, as for an attacker's blind UPDATE. Only user A's row exists.
    execute format('update %s set %I = default', t, c.update_column);
    get diagnostics n = row_count;
    refused := (n = 0);
  exception
    when not_null_violation then refused := false;   -- the row was reached
    when insufficient_privilege then
      if sqlerrm like 'new row violates row-level security%' then refused := true;   -- WITH CHECK refused it
      else raise exception 'SETUP: % cannot be updated by the application role (%); set update_column to a granted column', c.update_column, sqlerrm;
      end if;
  end;
  if not refused then raise exception 'FAIL 6: another user can update the row'; end if;
  -- Taking the row: WITH CHECK tests only the new row, so a policy whose USING lets B reach A's
  -- row also lets B rewrite the owner to B. It must change nothing or be refused.
  refused := false;
  begin
    execute format('update %s set %I = $1', t, c.owner_column) using c.user_b;   -- blind: no WHERE, so SELECT policies do not hide A's row
    get diagnostics n = row_count;
    refused := (n = 0);
  exception when insufficient_privilege or check_violation then refused := true;
  end;
  if not refused then raise exception 'FAIL 6b: another user can take the row by setting the owner to themselves'; end if;
  refused := false;
  begin
    execute format('delete from %s where %I = $1', t, c.owner_column) using c.user_a;
    get diagnostics n = row_count;
    refused := (n = 0);
  exception when insufficient_privilege then refused := true;
  end;
  if not refused then raise exception 'FAIL 7: another user can delete the row'; end if;
  refused := false;
  begin
    execute format('insert into %s (%I%s) values ($1%s)', t, c.owner_column, extra_cols, extra_vals) using c.user_a;
  exception when insufficient_privilege or check_violation then refused := true;
  end;
  if not refused then raise exception 'FAIL 8: another user can insert a row owned by the first'; end if;

  -- 4b. User B on a reused connection where only the user id was set: every other setting reads
  --     as an empty string. A bypass branch on a role or actor setting shows up here.
  foreach kv in array c.extra_settings loop
    perform set_config(split_part(kv, '=', 1), '', true);
    execute format('select count(*) from %s where %I = $1', t, c.owner_column) into n using c.user_a;
    if n <> 0 then raise exception 'FAIL 8b: another user with % empty can read the row', split_part(kv, '=', 1); end if;
    refused := false;
    begin
      execute format('update %s set %I = $1', t, c.owner_column) using c.user_b;
      get diagnostics n = row_count;
      refused := (n = 0);
    exception when insufficient_privilege or check_violation then refused := true;
    end;
    if not refused then raise exception 'FAIL 8c: another user with % empty can take the row', split_part(kv, '=', 1); end if;
    perform set_config(split_part(kv, '=', 1), substr(kv, length(split_part(kv, '=', 1)) + 2), true);
  end loop;

  -- 5. An empty context (what an expired transaction-local value reads as) sees and changes nothing.
  perform set_config(c.context_name, '', true);
  foreach kv in array c.extra_settings loop perform set_config(split_part(kv, '=', 1), '', true); end loop;
  begin
    execute format('select count(*) from %s', t) into n;
  exception when invalid_text_representation then n := 0;   -- a strict cast also fails closed
  end;
  if n <> 0 then raise exception 'FAIL 9: an empty context sees % rows', n; end if;
  begin
    execute format('update %s set %I = default', t, c.update_column);
    get diagnostics n = row_count;
  exception when invalid_text_representation then n := 0;   -- a strict cast fails closed
            when not_null_violation then n := 1;            -- the row was reached
            when insufficient_privilege then
              if sqlerrm like 'new row violates row-level security%' then n := 0; else raise; end if;
  end;
  if n <> 0 then raise exception 'FAIL 10: an empty context can update % rows', n; end if;
  begin
    execute format('delete from %s', t);
    get diagnostics n = row_count;
  exception when insufficient_privilege or invalid_text_representation then n := 0;
  end;
  if n <> 0 then raise exception 'FAIL 11: an empty context can delete % rows', n; end if;
  refused := false;
  begin
    execute format('insert into %s (%I%s) values ($1%s)', t, c.owner_column, extra_cols, extra_vals) using c.user_a;
  exception when insufficient_privilege or check_violation or invalid_text_representation then refused := true;
  end;
  if not refused then raise exception 'FAIL 12: an empty context can insert a row'; end if;

  -- 6. A never-set context cannot change or delete the existing row. RESET makes the setting
  --    read as NULL again, as on a fresh connection.
  execute format('reset %s', c.context_name);
  foreach kv in array c.extra_settings loop execute format('reset %s', split_part(kv, '=', 1)); end loop;
  if current_setting(c.context_name, true) is not null and current_setting(c.context_name, true) <> '' then
    raise exception 'SETUP: cannot clear %', c.context_name;
  end if;
  begin
    execute format('update %s set %I = default', t, c.update_column);
    get diagnostics n = row_count;
  exception when invalid_text_representation then n := 0;
            when not_null_violation then n := 1;
            when insufficient_privilege then
              if sqlerrm like 'new row violates row-level security%' then n := 0; else raise; end if;
  end;
  if n <> 0 then raise exception 'FAIL 13: a never-set context can update % rows', n; end if;
  begin
    execute format('delete from %s', t);
    get diagnostics n = row_count;
  exception when invalid_text_representation then n := 0;
  end;
  if n <> 0 then raise exception 'FAIL 14: a never-set context can delete % rows', n; end if;

  execute 'reset role';
  raise notice 'PASS: % (never-set and empty context: no read, insert, update or delete; own row visible; ownership change refused; cross-user read, update, take, delete and insert refused)', t;
end $$;

rollback;

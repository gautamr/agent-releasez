# Indexes and queries

Read this when a change adds or alters an index or a query on a hot path, when a query is
slow, or when you review SQL for correctness. The baseline is PostgreSQL 15 to 17; anything
that needs a later version says so.

## Contents
- Choosing indexes
- What indexes cost
- Reading EXPLAIN
- Query correctness traps
- Query patterns
- Text and similarity search
- Workflow

## Choosing indexes

Justify every index by a named query and the latency it must meet. An index never changes a
result, only the access path, so it belongs to whoever writes the query (AoP: Indexing
Strategy).

| Method | Serves | Notes |
| --- | --- | --- |
| B-tree (default) | `=`, `<`, `>`, `BETWEEN`, `IN`, `IS NULL`, ORDER BY, anchored `LIKE 'ab%'` | Only method with UNIQUE. In a non-C collation, `LIKE 'ab%'` needs `text_pattern_ops`. |
| GIN | Elements inside a value: arrays (`@>`, `&&`), `jsonb` (`@>`, `?`), `tsvector` (`@@`), trigrams | `jsonb_path_ops` is smaller and serves `@>`, `@?`, `@@` but not the `?` key operators. No ordering, no index-only scans. |
| GiST | Ranges and geometry (`&&`, `@>`), exclusion constraints, nearest neighbour (`ORDER BY x <-> $1`) | Use it for "no overlapping bookings" and kNN. |
| SP-GiST | Unbalanced partitioned data: points (quad-tree, k-d tree), prefixes (tries), `inet` | Pick it over GiST only when measurements say so. |
| BRIN | Very large tables whose column tracks physical order (append-only `created_at`) | Tiny; useless unless `pg_stats.correlation` is near 1 or -1. |
| Hash | `=` only | Single column, no UNIQUE, no ordering. Rarely beats B-tree; consider it for long values queried only by equality. |

- **Composite order:** put equality columns first, then the one range or sort column. The
  scan is bounded by the equalities on leading columns plus the first inequality; later
  columns are only checked, not used to narrow it. A query that skips the leading column
  cannot use the index efficiently before PG 18 (skip scan).
- **Partial:** index the hot subset (`WHERE status = 'pending'`) when most rows never
  match. The planner must prove at plan time that the query predicate implies the index
  predicate, so write that predicate as a literal in the query, never as a bind parameter.
- **Covering (INCLUDE):** add payload columns so a hot read becomes an index-only scan.
  INCLUDE columns are never search keys and bloat the index; it only pays when the table is
  mostly all-visible (well vacuumed). B-tree, GiST and SP-GiST support INCLUDE.
- **Expression:** when queries filter on `lower(email)` or `(payload->>'sku')`, index that
  exact expression; the query must repeat it as written. Functions in it must be
  IMMUTABLE. Run ANALYZE afterwards so the planner has statistics for the expression.
- **ORDER BY ... LIMIT:** an index whose keys match the equality prefix and then the sort
  order, including direction and NULLS placement, lets the plan read only N entries. The
  plan should show Limit over an index scan, with no Sort node.

```sql
-- where status = $1 and placed_at >= $2 ... and: where customer_id = $1 order by placed_at desc limit 20
create index orders_status_placed_idx   on orders (status, placed_at);
create index orders_customer_recent_idx on orders (customer_id, placed_at desc) include (total);
create index orders_pending_idx         on orders (placed_at) where status = 'pending';
create unique index accounts_email_idx  on accounts (lower(email)) where deleted_at is null;
```

## What indexes cost

- Every index is maintained in the writing transaction: more WAL, more I/O and more space
  on each insert, update and delete. An update that changes an indexed column also loses
  the HOT optimisation. Audit any table with many indexes.
- Index the referencing columns of every foreign key; the rule and its one exception are in
  schema-design.md.
- Find unused indexes from `pg_stat_user_indexes` (`idx_scan = 0`; `last_idx_scan` from
  PG 16). Counters are per server and reset with `pg_stat_reset()`, so check every
  replica and the stats age first. Skip indexes that back a primary key, unique or
  exclusion constraint. Flag candidates; a human approves each drop.
- Find duplicates (same table, keys, operator classes, expression and predicate),
  prefix-redundant indexes (`(a)` beside `(a, b)`, unless unique) and invalid ones
  (`pg_index.indisvalid = false`, left by a failed concurrent build).
- Build and drop indexes on live tables with `CREATE INDEX CONCURRENTLY` and
  `DROP INDEX CONCURRENTLY`. Neither runs inside a transaction block. See
  migrations-and-locking.md for locks, retries and invalid-index recovery.

```sql
select s.relname, s.indexrelname, s.idx_scan, s.last_idx_scan,   -- last_idx_scan: PG 16+
       pg_size_pretty(pg_relation_size(s.indexrelid)) as size
  from pg_stat_user_indexes s
  join pg_index i using (indexrelid)
 where s.idx_scan = 0 and not i.indisunique and not i.indisprimary
   and not exists (select 1 from pg_constraint c where c.conindid = s.indexrelid)
 order by pg_relation_size(s.indexrelid) desc;
```

## Reading EXPLAIN

Use `EXPLAIN (ANALYZE, BUFFERS)`; PG 18 includes BUFFERS by default. PG 17 adds `SERIALIZE`
(output conversion cost) and `MEMORY` (planner memory); PG 16 adds `GENERIC_PLAN`.

- **ANALYZE runs the statement.** Wrap any DML in `BEGIN; EXPLAIN (ANALYZE, BUFFERS) ...;
  ROLLBACK;`, and never run it on a statement you have not read.
- **Estimated against actual rows** is the first check. A gap of 10x or more on a node
  means bad statistics or correlated predicates, and every node above it inherits the
  error.
- **Loops:** with `loops > 1`, actual time and rows are per-loop averages. Multiply by
  loops to get the node's real cost.
- **Buffers:** `shared read` is disk or OS cache, `hit` is shared buffers; `temp
  read/written` means a sort or hash spilled past `work_mem`.
- Under a Limit, child estimates are shown as if run to completion; that gap is not a
  misestimate.

| Node | Look for |
| --- | --- |
| Seq Scan | `Rows Removed by Filter` far above rows returned: the step an index can remove. |
| Index Scan / Index Only Scan | `Heap Fetches` high on an index-only scan: vacuum lags the visibility map. |
| Bitmap Index + Bitmap Heap Scan | Medium selectivity, or several indexes combined (BitmapAnd/Or); lossy pages force a recheck. |
| Nested Loop | Fine for few outer rows with an indexed inner side; bad when a misestimate hides many loops. |
| Hash Join / Merge Join | Large inputs; a hash that spills shows batches above 1. |
| Sort, HashAggregate | `external merge` or disk use: raise `work_mem` for that query, or index the order. |
| Memoize | A cached inner side of a nested loop; check its hit and miss counts. |

**Why the planner skips an index.** Usually it is right: the predicate matches a large
share of rows, or the table is small. Otherwise look for these causes: the column is
wrapped in a function or cast, or compared with a different type; the leading column is
not constrained; `LIKE '%x'` or a non-C collation; a partial-index predicate the query does
not imply; `<>`, `IS DISTINCT FROM` or an `OR` across columns; or stale statistics. Use
`SET enable_seqscan = off` only in a diagnostic session, never as a fix.

**Statistics.** ANALYZE samples each column (most common values, histogram, distinct
count, correlation); `default_statistics_target` is 100. Run ANALYZE after bulk loads,
after creating an expression index and after `CREATE STATISTICS`. Autovacuum never
analyzes temporary tables or the parent of a partitioned table, so analyze those yourself.
Raise one column's target (`ALTER TABLE ... ALTER COLUMN ... SET STATISTICS 1000`) for
skewed data. When predicates on several columns are correlated, create extended statistics
(`dependencies`, `ndistinct`, `mcv`, also on expressions). The planner does not use them
for join selectivity.

```sql
create statistics addresses_city_postcode (dependencies, mcv) on city, postcode from addresses;
analyze addresses;
```

## Query correctness traps

| Trap | Why it is wrong | Write instead |
| --- | --- | --- |
| `id not in (select order_id from refunds)` | One NULL in the subquery makes every row unknown: no rows return. | `not exists (select 1 from refunds r where r.order_id = o.id)` |
| `left join invoices i on ... where i.status = 'paid'` | A WHERE filter on the optional side drops unmatched rows and makes it an inner join. | Put the filter in `ON` (AoP: Select, From, Where). |
| `count(col)` for a row count | It skips NULLs; only `count(*)` counts rows. | `count(*)`, or `count(col)` deliberately. |
| `sum(amount)` over no rows | Returns NULL, not 0 (so do `avg`, `max`). | `coalesce(sum(amount), 0)` |
| `paid / total` on integers | Integer division truncates: `3 / 4 = 0`. | `paid::numeric / nullif(total, 0)` |
| `distinct on (customer_id)` without ORDER BY | Which row survives is arbitrary. | `order by customer_id, placed_at desc, id desc` |
| `union` by habit | It sorts or hashes to remove duplicates you may want. | `union all` unless you mean deduplication. |
| `where old.email <> new.email` | NULL against a value is unknown, so the change is missed. | `is distinct from` |
| `where status <> 'cancelled'` | Silently skips rows where `status` is NULL. | `status is distinct from 'cancelled'`, or make the column NOT NULL. |
| `select *` in application code | The result shape changes with the table, exposes new columns and reads unneeded TOAST data. | An explicit column list (AoP: Select, From, Where). |
| Relying on CTE, subquery or index order; `limit` over a non-unique sort | Only the outermost ORDER BY defines order, and LIMIT cuts ties arbitrarily. | A final ORDER BY ending in a unique column. |

## Query patterns

**Keyset pagination.** Never use OFFSET for deep pages: the server builds and discards
every skipped row, and rows shift between pages as data changes (AoP: Order By, Limit, No
Offset). Order by a unique key: append the primary key as a tiebreaker. Return the last
row's sort values as an opaque cursor, and back the order with a matching index.

```sql
-- all columns descending: a row-value comparison, served by (placed_at, id) scanned backwards
select id, placed_at, total from orders
 where (placed_at, id) < ($1, $2)
 order by placed_at desc, id desc
 limit 50;
-- mixed directions: expand the predicate; index (total desc, id)
select id, total from orders
 where total < $1 or (total = $1 and id > $2)
 order by total desc, id
 limit 50;
```

A row comparison only works when every column sorts in the same direction. It yields
NULL when it reaches a NULL pair, so nullable sort columns drop rows. Make sort columns
NOT NULL, or page the NULL group as a separate branch.

**Top-N per group.** Drive from the groups with LATERAL. The correlation sits inside the
subquery, hence `on true`, and `left` keeps groups with no rows. Index
`(customer_id, placed_at desc)`.

```sql
select c.id, recent.id as order_id, recent.placed_at
  from customers c
  left join lateral (select o.id, o.placed_at from orders o
                      where o.customer_id = c.id
                      order by o.placed_at desc, o.id desc limit 3) recent on true;
```

**Window functions** replace self-joins and correlated subqueries for running totals,
ranks, shares of a total and `lag`/`lead` deltas, in one pass. With `ORDER BY` and no frame
clause, the frame is `RANGE BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW`, which includes
every peer that ties on the sort key. Write `ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT
ROW` for strict row-by-row accumulation. Windows see only rows that survived WHERE, so
filter outside a subquery when the total must cover hidden rows.

```sql
select id, placed_at, total,
       sum(total) over (partition by customer_id order by placed_at, id
                        rows between unbounded preceding and current row) as running_total
  from orders;
```

**FILTER** computes conditional aggregates in one scan, in place of `sum(case ...)`:
`count(*) filter (where status = 'refunded')` beside `count(*)`.

**CTEs.** Since PG 12 a non-recursive, side-effect-free CTE that is referenced once is
inlined, so it no longer blocks predicate pushdown. Add `MATERIALIZED` to force a single
evaluation, for example an expensive CTE that several references reuse. Add
`NOT MATERIALIZED` to inline a CTE referenced more than once.

**Set-based work.** Replace N+1 lookups and row-by-row loops, in code or PL/pgSQL, with
one statement: a join, `where id = any($1::bigint[])`, `INSERT ... SELECT`, or an update
from a VALUES list. Aggregate and limit in SQL rather than shipping rows to the
application (AoP: Indexing Strategy).

**Bind parameters.** Send every value as a parameter (`$1`), never formatted into the SQL
string; the server then never parses a value as SQL. Give parameters explicit types
(`$1::date`). Pass lists as one array parameter. Choose identifiers from an allow-list in
code, or quote them with `format('%I', ...)` (AoP: Structured Query Language).

**Regression-test a rewrite.** Run the old and the new query over the same fixture and
compare both ways; both results must be empty. Use `EXCEPT ALL` so duplicate counts
count (AoP: Group By, Having, With, Union All).

```sql
(select * from new_version except all select * from old_version)
union all
(select * from old_version except all select * from new_version);
```

## Text and similarity search

- **Full text:** store a generated `tsvector` column built with an explicit configuration
  (`to_tsvector('english', ...)`), index it with GIN, and parse user input with
  `websearch_to_tsquery` or `plainto_tsquery`, because `to_tsquery` raises an error on free
  text.
- **Fuzzy and substring:** `pg_trgm` with a GIN `gin_trgm_ops` index serves `LIKE` and
  `ILIKE '%x%'`, regex and `%` similarity. Use GiST `gist_trgm_ops` for "closest match"
  ordering (`order by name <-> $1 limit 5`), which GIN cannot serve. The more trigrams a
  pattern holds, the better the index narrows; a one- or two-character substring yields
  none and degrades to a full index scan (AoP: Using Trigrams For Typos).

## Workflow

1. Find the queries that matter in `pg_stat_statements` (it needs
   `shared_preload_libraries` and a restart). Rank them by `total_exec_time`, then look at
   `calls` and `mean_exec_time` against the path's latency budget.
2. Run `EXPLAIN (ANALYZE, BUFFERS)` on representative parameters. Find the node that
   dominates time or buffers; fixing a step that takes 10% saves at most 10%.
3. Change one thing: an index, a rewrite or statistics. Then measure again on
   production-like volumes and distributions, because a tiny development dataset can
   produce plans that prove nothing.
4. Prove that a rewrite returns the same rows (EXCEPT both ways). Record the index and the
   query it serves together in the change.

## Sources
- Dimitri Fontaine, *The Art of PostgreSQL* (AoP), chapters cited inline.
- supabase/agent-skills, skill `supabase-postgres-best-practices`, MIT, commit c9be0e9.
- timescale/pg-aiguide, Apache-2.0, commit 1aef6e4.
- planetscale/database-skills, skill `postgres`, MIT, commit f6ed002.
- PostgreSQL 17 documentation, https://www.postgresql.org/docs/17/ (16 and 18 release notes for version marks).

Rules adapted from these sources are rewritten in our own words and extended; see ../NOTICE.md.

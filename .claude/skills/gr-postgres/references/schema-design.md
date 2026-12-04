# Schema design: types, keys, constraints and patterns

Read this when you design or review a table, a column type, a key or constraint, a
history, event or idempotency table, a tenant boundary, a geospatial column, or a
partitioning plan. Baseline is PostgreSQL 15 to 17; later features carry their version.

## Contents
- Types
- Keys and constraints as business rules
- Normalisation and denormalisation
- Named anti-patterns
- Common patterns
- Geospatial columns
- Partitioning
- Sources

## Types

Store each attribute in the type that defines its valid values, because the type is the
first constraint and brings its operators and indexes (AoP: PostgreSQL Data Types).

| Need | Use | Avoid, and why |
| --- | --- | --- |
| A point in time | `timestamptz` | `timestamp`: it drops any offset in the input silently |
| A calendar day (due date, birthday) | `date` | a midnight timestamp, which shifts across zones |
| A duration | `interval` | integer seconds with the unit in the column name only |
| Money, exact decimals | `numeric(p,s)` or `bigint` minor units, plus a currency column | `real`, `double precision`, `money` (locale-bound, one currency) |
| A string | `text`, with a named CHECK when the length is a business rule | `char(n)` (pads); `varchar(n)` as a guess at a limit |
| A generated surrogate key | `bigint generated always as identity` | `serial`: legacy, and 4-byte `serial` runs out near 2.1 billion |
| An opaque or distributed id | `uuid` | UUIDs in `text`: twice the size, no validation |
| An IP address or network | `inet`, `cidr` | text, which cannot be validated or searched by subnet |
| A period of validity | `tstzrange`, `daterange` with `[)` bounds | two columns with no rule tying them together |
| Unspecified extra attributes | one `jsonb` column beside real columns | `json`, which keeps text and has no containment |

Time:
- `timestamptz` stores a UTC instant and drops the zone it was given: store the IANA zone
  name in its own column when local time or the local day matters. For a future local
  appointment, store local `timestamp` plus zone name, as zone rules can change before then.
- Select periods as half-open ranges, `at >= $1 and at < $2`, never `between`, which
  includes both ends and needs a "last instant" (AoP: PostgreSQL Data Types).
- `now()` is the transaction start time; use `clock_timestamp()` when rows written in one
  transaction need distinct, real times.

Money: keep the currency beside every amount, because an amount alone is not a fact; with
minor units, record each currency's exponent, since not all have two decimals.

UUIDs:
- `gen_random_uuid()` (v4) scatters inserts across a B-tree. `uuidv7()` (PG 18) is
  time-ordered and keeps them local; on 15 to 17 generate v7 in the application or with an
  extension. A v7 value reveals its creation time, so avoid it where that is confidential.
- A UUID minted by the database is a surrogate, not a natural key: it never stops a
  business duplicate (AoP: Modelization Anti-Patterns). It becomes a business key only when
  an outside party assigns it (a client creating records offline, a provider's reference);
  then give it a UNIQUE constraint of its own.

Closed value sets:

| Choice | Fits when | Cost |
| --- | --- | --- |
| `boolean not null` | two states for good; nullable only if unknown is a real state | a third state means a migration |
| `text` plus CHECK (`status in (...)`) | a short list that grows | the list lives in DDL |
| `enum` type | a short, stable list, ordered as declared | values can be added and renamed, never removed; a value added in a transaction is unusable until commit |
| Lookup table plus foreign key | values need labels, order, flags or an owner | one join, usually cheap |

Other types:
- `jsonb`: real columns for known attributes, one `jsonb` for the rare and unspecified
  (AoP: Denormalized Data Types), shaped by `check (jsonb_typeof(extra) = 'object')`.
  Promote a key once code filters or joins on it or a rule binds it: jsonb has no types.
- Arrays fit a list read and written whole, such as tags. Use a child table when elements
  need their own attributes, foreign keys or updates, or when the list grows without bound.
- `bytea` holds at most 1 GB per value, and a select reads the whole value. Keep media in
  object storage and store the key, size, checksum and content type.
- `inet`: index subnet searches with `using gist (addr inet_ops)`, naming the class because
  it is not the default.
- `generated always as (...) stored` keeps a derived value consistent with its row; the
  expression is immutable and reads only the row's plain columns. PG 18 adds virtual
  columns as the default; they cannot be indexed and allow only built-in functions, so
  write `stored` explicitly when you need either.

## Keys and constraints as business rules

Put every rule that must hold for all writers into the schema, because application checks
race against concurrent writers and miss other clients (AoP: Normalization).

- Give every table a declared primary key; a unique index alone is not one.
- Default shape: a narrow surrogate primary key for references, plus `unique` on the natural
  key, because a surrogate alone lets two rows differ only by their generated id.
- Choose the natural key with the domain owner: "unique per account" and "unique per account
  per day" are different rules and different constraints.
- Declare `not null` unless absence has a meaning you can name. A default is not a
  constraint: an explicit null still goes in.
- Narrow a type with CHECK, across columns of one row if needed
  (`check (discount <= gross)`). A CHECK passes when it evaluates to null, so pair it with
  `not null` for required values. It cannot read other rows or tables.
- Define a `domain` when the same rule recurs across tables (a positive amount, a currency
  code), so the rule is written once.
- Use an exclusion constraint for "no overlap per key"; `=` on a scalar inside GiST needs
  `btree_gist`. PG 18 adds `without overlaps` on primary and unique keys.
- Use `unique nulls not distinct` (PG 15) only when null means one shared "none" value. By
  default nulls are distinct, which is right when null means "not applicable".
- Match foreign key and target types exactly, so lookups and joins use the indexes.
- Index the referencing columns of every foreign key: they lead some index (a composite index
  or the primary key counts). PostgreSQL indexes only the referenced side, and each parent
  delete or key update otherwise scans the child, as does a join from parent to child. Skip
  the index only when the parent row is never deleted and its key never updated and the child
  is never joined from the parent; say so in the review.
- Name constraints (`<table>_<columns>_<kind>`, at most 63 bytes), because the application
  maps names in errors to domain errors and migrations refer to them.

Referential actions:

| Action | Use for |
| --- | --- |
| `no action` (default) | most references; deferrable when declared so |
| `restrict` | as `no action`, but checked at once even when deferred |
| `cascade` | parts owned by the parent, such as order lines of an order |
| `set null`, `set null (col)` | optional references; the column list (PG 15, on delete only) keeps a tenant column intact |

CASCADE is dangerous when one delete fans out over levels, reaches money or audit records,
or locks many rows: record each one as a domain decision. Never patch a mutable key with it.

Deferrable: only UNIQUE, PRIMARY KEY, EXCLUDE and foreign keys; NOT NULL and CHECK never.
Defer to swap unique positions inside one transaction. A deferrable constraint cannot be an
`on conflict` arbiter, and circular foreign keys are better avoided than deferred.

## Normalisation and denormalisation

Normalise to 3NF or BCNF before writing application queries, because the exercise exposes
the domain (AoP: Normalization). Use the forms as questions:

| Form | Ask |
| --- | --- |
| 1NF | One value per cell? Can two rows be business duplicates? |
| 2NF | Does any column depend on only part of a composite key? |
| 3NF and BCNF | Does any column depend on a non-key column (a code and its name)? |
| 4NF | Does one table hold two independent lists about the same key? |

Probe a design with the three anomalies; each one means a split:
- update: the same fact sits on several rows and can diverge;
- insertion: a fact cannot be stored without an unrelated one;
- deletion: removing one fact erases another.

On live data, `group by` suspect columns: values that always repeat together need a table.

Denormalise only with all of these, because a copy is a cache (AoP: Denormalization):
- a measurement on production-like data that the tuned normalised query misses its budget;
- one documented source of truth for each copied value;
- a tested procedure that rebuilds the copy from that source;
- an analysis of the extra write work and contention.

A counter many writers bump is a single-row queue; record each action as an inserted row
and derive the count (AoP: Isolation and Locking).

## Named anti-patterns

| Anti-pattern | Symptom in review | Fix |
| --- | --- | --- |
| Entity-attribute-value | `(entity, attribute, value text)` rows | typed columns, plus one `jsonb` for the truly open set |
| Several values in one column | delimited text, `like '%,x,%'` | association table; an array only for whole-list use |
| Polymorphic foreign key | `(target_type, target_id)` with no FK possible | one FK column per target with `check (num_nonnulls(a_id, b_id) = 1)`, or a shared supertype table |
| Soft-delete flag without a partial unique index | deleted rows block reuse, or live duplicates appear | `unique ... where deleted_at is null` |
| Mutable natural key as primary key | email or code as PK, `on update cascade` | surrogate PK, natural key `unique` |
| Timestamp in a unique key to make rows unique | spurious violations under concurrent load | a real business key, or none |

## Common patterns

Deletion and erasure:

| Approach | Fits | Erasure |
| --- | --- | --- |
| Hard delete | data with no retention duty | rows survive in dead tuples, WAL and backups until those expire |
| Soft delete (`deleted_at`) | undo, short grace periods | does not erase; needs a later purge, partial unique indexes and a live-rows view |
| Tombstone | others must learn the id is gone | keep id, deletion time and reason; delete or null the personal columns |

Plan erasure: set backup retention, and consider encrypting personal fields with a
per-subject key you can destroy.

Multi-tenant keys: put `account_id not null` on every tenant-owned table, lead its unique
constraints and indexes with it, and reference parents by `(account_id, parent_id)`, so a
row can never point into another tenant. Row-level security is a second guard only.

```sql
create table invoice (
  account_id bigint not null references account,
  invoice_id bigint generated always as identity,
  number     text   not null,
  constraint invoice_pkey primary key (account_id, invoice_id),
  constraint invoice_account_number_key unique (account_id, number)
);
-- child: foreign key (account_id, invoice_id) references invoice
--        on delete set null (invoice_id)   -- PG 15: keeps account_id
```

Idempotency keys: insert the key in the effect's transaction, scoped to its caller, with
a request fingerprint, so a replay with a different payload is rejected, not served. Purge
expired keys on a schedule, and state the window in the API contract.

```sql
create table idempotency_key (
  account_id   bigint      not null references account,
  key          text        not null,
  request_hash bytea       not null,
  response     jsonb,
  created_at   timestamptz not null default now(),
  constraint idempotency_key_pkey primary key (account_id, key)
);
-- on conflict do nothing returning: no row back means a replay; compare request_hash
```

Audit and history: its own table and key, with actor, action, time and `jsonb` before and
after images, and no foreign keys to live rows that may change or vanish (AoP:
Denormalization). Keep it append-only through grants; a trigger that writes it pins
`search_path`. Images hold personal data, so set readers and retention. For prices and
rates, keep versions with a validity range and an exclusion constraint, and join each fact
to the version valid at its own time.

Append-only events: an identity key, the aggregate id, a constrained event type, both
`occurred_at` and `recorded_at`, and a payload with a schema version. Add
`unique (aggregate_id, seq)` when per-aggregate order matters. Revoke UPDATE and DELETE
from the application role, and use BRIN on `recorded_at` or time partitions for retention.

## Geospatial columns

- With PostGIS, use `geography(Point, 4326)` for longitude and latitude anywhere on Earth,
  measured in metres. Use `geometry` in a local projected SRID for heavy work over a small
  area, because geography has fewer functions and costs more CPU. Always declare the SRID in
  the type modifier, so mixed or missing SRIDs are rejected.
- Store one spatial value, not two floats, because the index needs the composed type.
  Points are (longitude, latitude); swapped values run silently, so test a known place.
- Index with GiST. Filter a radius with `ST_DWithin`, which uses the index, not
  `ST_Distance(...) < n`, which reads every row.
- GPS tracks: keep one row per fix (track id, fix time, point, accuracy) as the source of
  truth when time and per-fix attributes matter. Derive a linestring for display and length
  by aggregating points in time order, and keep the derivation rebuildable.
- Precise positions are personal data; keep them out of logs and broad-read views.

## Partitioning

Partition when the table outgrows server memory, retention drops whole time ranges, or
nearly every query filters on the partition key; otherwise one indexed table is simpler.
- Primary and unique keys must include every partition key column, so uniqueness on other
  columns alone cannot be enforced across partitions.
- Foreign keys from a partitioned table work since PG 11, and foreign keys to one since
  PG 12; the referenced key includes the partition key, so children carry it too.
- Identity columns on partitioned tables need PG 17 (on 15 and 16, a sequence default), as
  do exclusion constraints, which must compare the partition key with `=`.
- Pruning uses partition bounds, not CHECK constraints, and only works when the query
  constrains the partition key. Many partitions slow planning.
- Create partitions ahead of need; drop or detach old ones instead of deleting rows. `detach
  ... concurrently` cannot run in a transaction block or with a default partition present.

## Sources

- The Art of PostgreSQL, Dimitri Fontaine: types, keys, normal forms, anti-patterns,
  denormalisation, history and contention.
- PostgreSQL 17 docs, the 11, 12, 15, 17 and 18 release notes, and the PG 18 docs: versions.
- PostGIS documentation, "Data Management": geography versus geometry, SRID 4326, GiST.
- supabase/agent-skills@c9be0e9 (MIT): identity keys, data types, foreign key indexes.
- timescale/pg-aiguide@1aef6e4 (Apache-2.0): UUIDs, nulls, ranges, jsonb, partitioning.
- planetscale/database-skills@f6ed002 (MIT): explicit delete actions, not-null defaults.

Rules adapted from these sources are rewritten in our own words and extended; see ../NOTICE.md.

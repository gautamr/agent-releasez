# Notices and sources for gr-postgres

The text of this skill is written in our own words. Its rule selection and structure draw on the
sources below, and some SQL shapes resemble theirs because PostgreSQL leaves one sensible way to
write them. No source file, table or example is copied. Claims were checked against the
PostgreSQL documentation, and where the documentation is silent, measured on PostgreSQL 17.

## Changes made to adapted material

Every file in `references/` that draws on the sources below was rewritten in our own words,
reorganised by topic, corrected for PostgreSQL 15 to 17 where a source was wrong or out of date,
and extended with rules the sources do not contain. Corrections include, among others: a
SECURITY DEFINER example that revoked EXECUTE from the very role whose policy calls the function;
a "cached" policy subselect that referenced a row column and so ran per row; foreign keys from
partitioned tables described as unsupported; two DDL lock levels; a backfill loop that stopped at
the first gap in ids; a column swap that lost writes made during the backfill; examples using
reserved words as table names; and the default window frame, which is RANGE, not ROWS.

## PostgreSQL documentation

The PostgreSQL 17 and 18 documentation, https://www.postgresql.org/docs/, under the PostgreSQL
Licence. Cited by page in each reference.

## The Art of PostgreSQL

Dimitri Fontaine, *The Art of PostgreSQL*, second edition. Read from the owner's own copy. Its
ideas are restated in our own words and cited by chapter, for example "(AoP: Normalization)".
No passage, listing or dataset from the book is reproduced, and the book is not redistributed.

## supabase/agent-skills (MIT)

Portions of this skill are adapted from supabase/agent-skills
(skills/supabase-postgres-best-practices and skills/supabase, commit
c9be0e931b7930f7d02126d04774d904c381e7d7, https://github.com/supabase/agent-skills).

    MIT License

    Copyright (c) 2026 Supabase

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.

## planetscale/database-skills (MIT)

Portions of this skill are adapted from planetscale/database-skills (skills/postgres, commit
f6ed002d03084cb39c01d1d58904d47a36f5322a, https://github.com/planetscale/database-skills).

    MIT License

    Copyright (c) 2026 PlanetScale

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.

## timescale/pg-aiguide (Apache-2.0)

This skill contains material adapted from pg-aiguide (https://github.com/timescale/pg-aiguide,
commit 1aef6e452b97fae580d57677a807fd0d601ddc7b), skills design-postgres-tables,
postgres-database-migration and schema-exploration. The full licence text is in
`licenses/Apache-2.0.txt`. The project's NOTICE reads:

    Copyright 2025 Timescale, Inc., d/b/a Tiger Data

    Licensed under the Apache License, Version 2.0 (the "License");
    you may not use this file except in compliance with the License.
    You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

    Unless required by applicable law or agreed to in writing, software
    distributed under the License is distributed on an "AS IS" BASIS,
    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
    See the License for the specific language governing permissions and
    limitations under the License.

Changes: see "Changes made to adapted material" above. The names of the source projects and
their owners appear here only to say where material came from. Elsewhere the skill names common
tools, drivers and hosting platforms (for example in its description and in the audit's list of
platform schemas) only as examples of where it applies, not as endorsements.

## squawk

`scripts/lint-migration.sh` runs squawk (https://github.com/sbdchd/squawk, Apache-2.0) as an
external tool at a pinned version. No squawk code is included in this skill.

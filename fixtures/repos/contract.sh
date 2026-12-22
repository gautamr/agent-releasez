#!/bin/sh
# A component with an API contract, migrations and a path hint (SPEC §3.2, §4.1; ARZ-5): between
# v1.0.0 and v1.1.0 the OpenAPI file gains a compatible endpoint, loses a path (breaking, oasdiff
# ERR) and a query parameter (may break, WARN), and a schema in a file it references changes; a
# migration is added and a hinted configuration file changes. The OpenAPI file is gone at v1.2.0,
# and broken-1 and broken-2 hold one that does not load. A hostile .oasdiff.yaml asks oasdiff for
# text output and must be ignored.
# Usage: sh fixtures/repos/contract.sh <new directory>
set -eu
. "$(dirname "$0")/lib.sh"
init "$1"

write .arz.toml 'version = 1
audiences = ["engineering", "operations", "integrators"]

[components.api]
openapi = "api/openapi.yaml"
migrations = ["db/migrations/**"]

[[components.api.hints]]
name = "config-keys"
paths = ["config/*.toml"]
action = "Add the new configuration keys before deploying."
audiences = ["operations"]'
write .oasdiff.yaml 'format: text
fetch: true'
write README.md '# api'
write config/app.toml 'limit = 10'
write db/migrations/0001_init.sql 'create table things (id text);'
write api/schemas.yaml 'Item:
  type: object
  properties:
    id: {type: string}'
write api/openapi.yaml 'openapi: 3.0.3
info: {title: items, version: "1"}
paths:
  /v1/items:
    get:
      parameters:
        - {name: q, in: query, required: false, schema: {type: string}}
        - {name: legacy, in: query, required: false, schema: {type: string}}
      responses:
        "200":
          description: ok
          content:
            application/json:
              schema: {$ref: "./schemas.yaml#/Item"}
  /v1/old:
    get:
      responses:
        "200": {description: ok}'
commit "chore: start"
tag v1.0.0

write api/openapi.yaml 'openapi: 3.0.3
info: {title: items, version: "1"}
paths:
  /v1/items:
    get:
      parameters:
        - {name: q, in: query, required: false, schema: {type: string}}
        - {name: legacy, in: query, required: false, schema: {type: string}}
      responses:
        "200":
          description: ok
          content:
            application/json:
              schema: {$ref: "./schemas.yaml#/Item"}
    post:
      responses:
        "201": {description: created}
  /v1/old:
    get:
      responses:
        "200": {description: ok}'
commit "feat(api): add POST /v1/items"
write api/openapi.yaml 'openapi: 3.0.3
info: {title: items, version: "1"}
paths:
  /v1/items:
    get:
      parameters:
        - {name: q, in: query, required: false, schema: {type: string}}
        - {name: legacy, in: query, required: false, schema: {type: string}}
      responses:
        "200":
          description: ok
          content:
            application/json:
              schema: {$ref: "./schemas.yaml#/Item"}
    post:
      responses:
        "201": {description: created}'
commit "feat(api)!: remove /v1/old"
write api/openapi.yaml 'openapi: 3.0.3
info: {title: items, version: "1"}
paths:
  /v1/items:
    get:
      parameters:
        - {name: q, in: query, required: false, schema: {type: string}}
      responses:
        "200":
          description: ok
          content:
            application/json:
              schema: {$ref: "./schemas.yaml#/Item"}
    post:
      responses:
        "201": {description: created}'
commit "refactor(api): drop the legacy parameter"
write api/schemas.yaml 'Item:
  type: object
  properties:
    id: {type: string}
    name: {type: string}'
commit "feat(api): name each item"
write db/migrations/0002_items.sql 'create table items (id text, name text);'
write db/seed.sql 'insert into items values (1);'
commit "feat(db): add the items table"
write config/app.toml 'limit = 10
page_size = 50'
commit "feat(config): add the page size"
write README.md '# api, with items'
commit "docs: describe the items"
tag v1.1.0

git rm -q api/openapi.yaml api/schemas.yaml
commit "chore(api): move the contract to its own repository"
tag v1.2.0

write api/openapi.yaml 'openapi: [this is not'
commit "chore(api): bring back a broken contract"
tag broken-1
write README.md '# api, broken'
commit "docs: note the breakage"
tag broken-2

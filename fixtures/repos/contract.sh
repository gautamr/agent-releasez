#!/bin/sh
# A component with an API contract in several OpenAPI files, migrations and a path hint
# (SPEC §3.2, §4.1; ARZ-5, ARZ-28). Between v1.0.0 and v1.1.0 api/openapi.yaml gains a compatible
# endpoint, loses a path (breaking, oasdiff ERR) and a query parameter (may break, WARN), and a
# schema in a file it references changes; the JSON spec api/admin.json gains an endpoint; a
# migration is added and a hinted configuration file changes. Between v1.1.0 and v1.2.0
# api/openapi.yaml is removed and api/partner.yaml added. At broken-1 api/openapi.yaml does not
# load, and at broken-2 api/admin.json does not either. A hostile .oasdiff.yaml asks oasdiff for
# text output and must be ignored.
# Usage: sh fixtures/repos/contract.sh <new directory>
set -eu
. "$(dirname "$0")/lib.sh"
init "$1"

write .arz.toml 'version = 1
audiences = ["engineering", "operations", "integrators"]

[components.api]
openapi = ["api/openapi.yaml", "api/admin.json", "api/partner.yaml"]
migrations = ["db/migrations/**"]

[[components.api.hints]]
name = "config-keys"
paths = ["config/*.toml"]
action = "Add the new configuration keys before deploying."
audiences = ["operations"]'
write .oasdiff.yaml 'format: text
fetch: true'
write README.md '# api'
write api/admin.json '{"openapi": "3.0.3", "info": {"title": "admin", "version": "1"}, "paths": {"/admin/users": {"get": {"responses": {"200": {"description": "ok"}}}}}}'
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
write api/admin.json '{"openapi": "3.0.3", "info": {"title": "admin", "version": "1"}, "paths": {"/admin/users": {"get": {"responses": {"200": {"description": "ok"}}}, "post": {"responses": {"201": {"description": "created"}}}}}}'
commit "feat(admin): add POST /admin/users"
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
write api/partner.yaml 'openapi: 3.0.3
info: {title: partner, version: "1"}
paths:
  /partner/orders:
    get:
      responses:
        "200": {description: ok}'
commit "feat(partner): publish the partner API"
tag v1.2.0

write api/openapi.yaml 'openapi: [this is not'
commit "chore(api): bring back a broken contract"
tag broken-1
write api/admin.json '{"openapi": [this is not'
commit "chore(admin): break the admin contract too"
tag broken-2

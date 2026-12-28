#!/bin/sh
# Writes api/openapi.yml from the Axum routes, then the TypeScript client in src/api from it.
# Usage: scripts/gen-api.sh            regenerates both
#        scripts/gen-api.sh --check    regenerates both and fails when git sees a change
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

(cd api && cargo run -q --locked -p plan-trip-server --bin openapi) > api/openapi.yml
npx -y -p typescript@6.0.3 -p @hey-api/openapi-ts@0.99.0 openapi-ts -i ./api/openapi.yml -o src/api > /dev/null

if [ "${1:-}" = "--check" ]; then
  stale=$(git diff --name-only -- api/openapi.yml src/api; git ls-files --others --exclude-standard -- api/openapi.yml src/api)
  [ -z "$stale" ] || { echo "$stale"; echo "api/openapi.yml or src/api is stale. Run npm run gen:api and commit the result." >&2; exit 1; }
fi

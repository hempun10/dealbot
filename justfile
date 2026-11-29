set shell := ["bash", "-eu", "-o", "pipefail", "-c"]
set dotenv-load
set dotenv-filename := ".env.local"

sprite := env("SPRITE", "dealbot")

default:
    @just --list

setup:
    cargo --version
    just --version
    bun --version
    bun install --frozen-lockfile
    just web-build
    cargo build --workspace

# Server on 127.0.0.1:3002 and the dashboard with hot reload on http://127.0.0.1:3003/dashboard/ (proxies /api).
dev:
    #!/usr/bin/env bash
    set -euo pipefail
    trap 'kill 0' EXIT
    cargo run -p dealbot-server &
    (cd apps/web && bun run dev) &
    wait

# Build the dashboard into apps/web/dist; the server embeds it at compile time.
web-build:
    cd apps/web && bun run build

test:
    cargo test --workspace
    cd apps/web && bun run test

check:
    just web-build
    cd apps/web && bun run lint
    cd apps/web && bun run test
    just api-check
    cargo fmt --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

# Regenerate the dashboard's typed API client from the server's OpenAPI description.
api:
    cargo run -q -p dealbot-server -- openapi > apps/web/src/api/openapi.json
    cd apps/web && bun run api:generate

# Fails when the committed OpenAPI file or generated client is out of date (run `just api`).
api-check:
    #!/usr/bin/env bash
    set -euo pipefail
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    cargo run -q -p dealbot-server -- openapi > "$tmp/openapi.json"
    diff -u apps/web/src/api/openapi.json "$tmp/openapi.json"
    (cd apps/web && bun run scripts/generate-api.ts "$tmp/openapi.json" "$tmp/generated")
    diff -ru apps/web/src/api/generated "$tmp/generated"

fmt:
    cargo fmt

# New migration with a UTC timestamp version, so parallel branches do not collide.
new-migration name:
    #!/usr/bin/env bash
    set -euo pipefail
    path="crates/platform/migrations/$(date -u +%Y%m%d%H%M%S)_{{name}}.sql"
    printf -- '-- {{name}}\n' > "$path"
    echo "$path"

# Apply scripts/seed.sql to the local database (start the server once first so the schema exists).
seed:
    sqlite3 "${DEALBOT_DATABASE_PATH:-data/dealbot.sqlite}" < scripts/seed.sql

# Development only: delete the local database.
db-reset:
    rm -f "${DEALBOT_DATABASE_PATH:-data/dealbot.sqlite}"{,-wal,-shm}

change *args:
    scripts/change.sh {{args}}

deploy:
    SPRITE={{sprite}} deploy/deploy.sh

smoke:
    SPRITE={{sprite}} deploy/smoke.sh

# Set DEALBOT_* values in ~/dealbot/.env on the Sprite (not in git) and restart the service.
sprite-env +pairs:
    sprite exec -s {{sprite}} --no-stdin --file deploy/remote.sh:/tmp/dealbot-remote.sh -- bash /tmp/dealbot-remote.sh set-env {{pairs}}
    sprite exec -s {{sprite}} --no-stdin -- sprite-env services restart app --no-stream

# Point the Telegram bot's webhook at this Sprite and create the webhook secret.
# connector: the id of your Telegram Custom API connector (from its gateway URL, see docs/operations.md).
telegram-webhook connector:
    sprite exec -s {{sprite}} --no-stdin --file deploy/remote.sh:/tmp/dealbot-remote.sh -- bash /tmp/dealbot-remote.sh telegram-webhook "https://api.sprites.dev/v1/gateway/custom_api/{{connector}}" "$(sprite info -s {{sprite}} | sed -n 's/^URL: //p')"

# Create DEALBOT_TICK_TOKEN on the Sprite if missing (it stays there), then restart.
sprite-tick-token:
    sprite exec -s {{sprite}} --no-stdin --file deploy/remote.sh:/tmp/dealbot-remote.sh -- bash /tmp/dealbot-remote.sh ensure-secret DEALBOT_TICK_TOKEN
    sprite exec -s {{sprite}} --no-stdin -- sprite-env services restart app --no-stream

# Create DEALBOT_DASHBOARD_TOKEN on the Sprite if missing (it stays there), then restart.
sprite-dashboard-token:
    sprite exec -s {{sprite}} --no-stdin --file deploy/remote.sh:/tmp/dealbot-remote.sh -- bash /tmp/dealbot-remote.sh ensure-secret DEALBOT_DASHBOARD_TOKEN
    sprite exec -s {{sprite}} --no-stdin -- sprite-env services restart app --no-stream

# Open the Sprite's dashboard signed in (the token rides in the URL fragment, which never reaches a server).
dashboard:
    open "$(sprite info -s {{sprite}} | sed -n 's/^URL: //p')/dashboard/#token=$(sprite exec -s {{sprite}} --no-stdin -- sed -n 's/^DEALBOT_DASHBOARD_TOKEN=//p' /home/sprite/dealbot/.env)"

# Run scheduled work now (holds, follow-ups), from the Sprite with its own token.
tick:
    sprite exec -s {{sprite}} --no-stdin -- bash -c 'curl -s -X POST localhost:8080/tick -H "Authorization: Bearer $(sed -n s/^DEALBOT_TICK_TOKEN=//p ~/dealbot/.env)"; echo'

# Apply scripts/seed.sql to the Sprite's database.
sprite-seed:
    sprite exec -s {{sprite}} --stdin -- sqlite3 /home/sprite/dealbot/data/dealbot.sqlite < scripts/seed.sql

logs:
    sprite exec -s {{sprite}} -- tail -f /.sprite/logs/services/app.log

checkpoint:
    sprite checkpoint create -s {{sprite}}

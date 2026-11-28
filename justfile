set shell := ["bash", "-eu", "-o", "pipefail", "-c"]
set dotenv-load
set dotenv-filename := ".env.local"

sprite := env("SPRITE", "dealbot")

default:
    @just --list

setup:
    cargo --version
    just --version
    cargo build --workspace

# Run the server on 127.0.0.1:3002 (DEALBOT_LISTEN overrides it).
dev:
    cargo run -p dealbot-server

test:
    cargo test --workspace

check:
    cargo fmt --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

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

# Point the Telegram bot's webhook at this Sprite and create the webhook secret (connector id: docs/operations.md).
telegram-webhook connector="KOkkRYoIA9OkGvPwjb744A":
    sprite exec -s {{sprite}} --no-stdin --file deploy/remote.sh:/tmp/dealbot-remote.sh -- bash /tmp/dealbot-remote.sh telegram-webhook "https://api.sprites.dev/v1/gateway/custom_api/{{connector}}" "$(sprite info -s {{sprite}} | sed -n 's/^URL: //p')"

# Create DEALBOT_TICK_TOKEN on the Sprite if missing (it stays there), then restart.
sprite-tick-token:
    sprite exec -s {{sprite}} --no-stdin --file deploy/remote.sh:/tmp/dealbot-remote.sh -- bash /tmp/dealbot-remote.sh ensure-secret DEALBOT_TICK_TOKEN
    sprite exec -s {{sprite}} --no-stdin -- sprite-env services restart app --no-stream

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

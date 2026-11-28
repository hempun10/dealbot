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

logs:
    sprite exec -s {{sprite}} -- tail -f /.sprite/logs/services/app.log

checkpoint:
    sprite checkpoint create -s {{sprite}}

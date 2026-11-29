#!/usr/bin/env bash
# One-time Sprite setup. Safe to run again: each step skips what exists.
#   deploy/sprite-setup.sh            (SPRITE=<name> to use another Sprite than "dealbot")
# Layout on the Sprite: ~/dealbot/app (source, replaced on every deploy), ~/dealbot/target (build cache),
# ~/dealbot/data (SQLite, kept).
set -euo pipefail
cd "$(dirname "$0")/.."
name=${SPRITE:-dealbot}
toolchain=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
run() { sprite exec -s "$name" --no-stdin -- bash -lc "$1"; }

sprite list | grep -qx "$name" || sprite create "$name"
run "command -v cargo >/dev/null || curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain $toolchain"
run 'command -v bun >/dev/null || [ -x ~/.bun/bin/bun ] || curl -fsSL https://bun.sh/install | bash'
run 'mkdir -p ~/dealbot/data'
run 'sprite-env services get app >/dev/null 2>&1 || sprite-env services create app --no-stream \
  --cmd "$HOME/dealbot/target/release/dealbot" --dir "$HOME/dealbot" \
  --env "DEALBOT_LISTEN=0.0.0.0:8080,DEALBOT_DATABASE_PATH=$HOME/dealbot/data/dealbot.sqlite,RUST_LOG=info" \
  --http-port 8080'
sprite config update -s "$name" --url-auth public
SPRITE="$name" deploy/deploy.sh

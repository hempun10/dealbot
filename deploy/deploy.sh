#!/usr/bin/env bash
# Ships the committed HEAD to the Sprite (no git credentials needed there), builds it, restarts the service.
# Migrations run at startup. Uncommitted changes are not deployed.
set -euo pipefail
cd "$(dirname "$0")/.."
name=${SPRITE:-dealbot}

[ -z "$(git status --porcelain)" ] || echo "warning: uncommitted changes are not deployed" >&2
echo "deploying $(git rev-parse --short HEAD) to $name"
git archive --format=tar HEAD |
	sprite exec -s "$name" --stdin -- bash -lc 'rm -rf ~/dealbot/app && mkdir -p ~/dealbot/app && tar -x -C ~/dealbot/app'
# The dashboard is built first: the binary embeds apps/web/dist.
sprite exec -s "$name" --no-stdin -- bash -lc 'export PATH=$HOME/.bun/bin:$PATH
  command -v bun >/dev/null || curl -fsSL https://bun.sh/install | bash
  cd ~/dealbot/app && bun install --frozen-lockfile && bun run --cwd apps/web build'
sprite exec -s "$name" --no-stdin -- bash -lc 'cd ~/dealbot/app && CARGO_TARGET_DIR=~/dealbot/target cargo build --release'
sprite exec -s "$name" --no-stdin -- bash -lc 'sprite-env services get app >/dev/null 2>&1 && sprite-env services restart app --no-stream || true'
SPRITE="$name" deploy/smoke.sh

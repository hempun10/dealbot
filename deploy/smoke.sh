#!/usr/bin/env bash
# Checks a deployed Dealbot: liveness and readiness (database open, migrations applied).
#   deploy/smoke.sh [https://dealbot-xxxx.sprites.app]
set -euo pipefail
url=${1:-$(sprite info -s "${SPRITE:-dealbot}" | sed -n 's/^URL: //p')}
[ -n "$url" ] || { echo "no Sprite URL found; pass it as the first argument" >&2; exit 1; }
for path in /health/live /health/ready; do
	code=$(curl -f --retry 5 --retry-delay 2 --retry-all-errors --max-time 15 -s -o /dev/null -w '%{http_code}' "$url$path" || true)
	[ "$code" = 200 ] || { echo "$path returned $code" >&2; exit 1; }
done
echo "ok: $url"

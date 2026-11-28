#!/usr/bin/env bash
# Runs ON the Sprite (the just recipes upload it). Edits ~/dealbot/.env (not in git, mode 600, kept across deploys)
# and registers the Telegram webhook through the Sprites gateway.
#   remote.sh set-env KEY=VALUE…
#   remote.sh ensure-secret KEY
#   remote.sh telegram-webhook <gateway base URL> <public Sprite URL>
set -euo pipefail
env_file=$HOME/dealbot/.env
mkdir -p "$(dirname "$env_file")"
touch "$env_file"
chmod 600 "$env_file"

set_env() {
	local key=${1%%=*}
	case "$key" in DEALBOT_* | RUST_LOG) ;; *) echo "refusing '$key': only DEALBOT_* and RUST_LOG" >&2; exit 1 ;; esac
	{ grep -v "^$key=" "$env_file" || true; printf '%s\n' "$1"; } > "$env_file.tmp"
	mv "$env_file.tmp" "$env_file"
	chmod 600 "$env_file"
}
get_env() { sed -n "s/^$1=//p" "$env_file"; }

case "${1:-}" in
	ensure-secret)
		# Generates a random value on the Sprite if KEY is not set yet (the value never leaves the Sprite).
		key=${2:?KEY}
		[ -n "$(get_env "$key")" ] || set_env "$key=$(od -An -tx1 -N24 /dev/urandom | tr -d ' \n')"
		;;
	set-env)
		shift
		for pair in "$@"; do set_env "$pair"; done
		;;
	telegram-webhook)
		base=${2:?gateway base URL}
		url=${3:?public Sprite URL}
		set_env "DEALBOT_TELEGRAM_BASE=$base"
		[ -n "$(get_env DEALBOT_TELEGRAM_WEBHOOK_SECRET)" ] ||
			set_env "DEALBOT_TELEGRAM_WEBHOOK_SECRET=$(od -An -tx1 -N32 /dev/urandom | tr -d ' \n')"
		sprite-env services restart app --no-stream > /dev/null
		body=$(printf '{"url":"%s/webhook/telegram","secret_token":"%s","allowed_updates":["message","callback_query"],"drop_pending_updates":true}' \
			"$url" "$(get_env DEALBOT_TELEGRAM_WEBHOOK_SECRET)")
		curl -fsS -X POST "$base/setWebhook" -H 'Content-Type: application/json' -d "$body"
		echo
		curl -fsS "$base/getWebhookInfo"
		echo
		;;
	*)
		echo "usage: remote.sh set-env KEY=VALUE… | telegram-webhook <gateway base URL> <public Sprite URL>" >&2
		exit 1
		;;
esac

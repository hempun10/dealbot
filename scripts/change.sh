#!/usr/bin/env bash
# Writes one change file in .changes/ (format and wording: AGENTS.md#change-files).
#   scripts/change.sh --type fixed --summary 'Lost the hold when a buyer sent a photo' [--detail '…']…
#   scripts/change.sh --notes      # the entries of the next release, grouped by type
set -euo pipefail
cd "$(dirname "$0")/.."

types="added changed deprecated removed fixed security maintenance"
kind='' summary='' notes='' details=()
while [ $# -gt 0 ]; do
	case "$1" in
		--type) kind=${2:?--type needs a value}; shift ;;
		--summary) summary=${2:?--summary needs a value}; shift ;;
		--detail) details+=("${2:?--detail needs a value}"); shift ;;
		--notes) notes=1 ;;
		*) echo "'$1' is not an option, expected --type, --summary, --detail or --notes" >&2; exit 1 ;;
	esac
	shift
done

if [ -n "$notes" ]; then
	for type in $types; do
		files=$(grep -lx "type: $type" .changes/*.md 2>/dev/null || true)
		[ -n "$files" ] || continue
		printf '### %s\n\n' "$(printf '%s' "$type" | awk '{ print toupper(substr($0, 1, 1)) substr($0, 2) }')"
		for f in $files; do sed -n '4p' "$f" | sed 's/^/- /'; done
		printf '\n'
	done
	exit 0
fi

case " $types " in *" $kind "*) ;; *) echo "--type is '$kind', expected one of: $types" >&2; exit 1 ;; esac
[ -n "$summary" ] || { echo "--summary is required: one sentence after its heading, no period" >&2; exit 1; }
case "$summary" in *.) echo "the summary ends with a period, remove it" >&2; exit 1 ;; esac

slug=$(printf '%s' "$summary" | tr '[:upper:]' '[:lower:]' | tr -cs 'a-z0-9' '-' | cut -c1-48 | sed 's/^-//; s/-$//')
path=".changes/$slug.md"
[ ! -e "$path" ] || { echo "$path exists: edit it instead of adding a second file" >&2; exit 1; }
{
	printf -- '---\ntype: %s\n---\n%s\n' "$kind" "$summary"
	if [ ${#details[@]} -gt 0 ]; then
		printf '\n'
		for detail in "${details[@]}"; do printf -- '- %s\n' "$detail"; done
	fi
} > "$path"
echo "wrote $path"

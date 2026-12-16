#!/usr/bin/env bash
# Deploy Loop Engineer cron jobs to Hermes Agent.
# Run from the repository root. Override the working directory with
# PEQUI_WORKDIR if the repo lives somewhere else.

set -euo pipefail

LOOPS_FILE="loop-engineer/loops.json"
HERMES_CMD="${HERMES_CMD:-hermes}"
PEQUI_WORKDIR="${PEQUI_WORKDIR:-$PWD}"

command -v jq >/dev/null 2>&1 || { echo "jq is required" >&2; exit 1; }
command -v "$HERMES_CMD" >/dev/null 2>&1 || { echo "hermes CLI not found (set HERMES_CMD)" >&2; exit 1; }
[ -f "$LOOPS_FILE" ] || { echo "Run from the repo root: $LOOPS_FILE not found" >&2; exit 1; }
[[ "$PEQUI_WORKDIR" = /* ]] || { echo "PEQUI_WORKDIR must be an absolute path: $PEQUI_WORKDIR" >&2; exit 1; }

# Keep loops.json, loop folders and README frontmatter domains coherent.
for domain in $(jq -r '.loops[].domain' "$LOOPS_FILE"); do
    readme="loop-engineer/loops/$domain/README.md"
    [ -f "$readme" ] || { echo "Missing loop folder for domain '$domain': $readme" >&2; exit 1; }
    grep -qx "domain: $domain" "$readme" || { echo "Frontmatter domain mismatch in $readme (expected 'domain: $domain')" >&2; exit 1; }
done

echo "📋 Reading loop config from $LOOPS_FILE..."

# Parse JSON and create cron jobs
jq -c '.loops[]' "$LOOPS_FILE" | while IFS= read -r loop; do
    name=$(jq -r '.name' <<<"$loop")
    domain=$(jq -r '.domain' <<<"$loop")
    schedule=$(jq -r '.schedule' <<<"$loop")
    timezone=$(jq -r '.timezone // empty' <<<"$loop")
    prompt=$(jq -r '.prompt' <<<"$loop")
    workdir=$(jq -r '.workdir' <<<"$loop")
    # loops.json carries a placeholder, never a machine path
    workdir="${workdir//\$\{PEQUI_WORKDIR\}/$PEQUI_WORKDIR}"

    args=(cron create "$schedule" "$prompt" --name "$name" --workdir "$workdir" --deliver local)
    if [ -n "$timezone" ]; then
        args+=(--timezone "$timezone")
    fi
    while IFS= read -r skill; do
        if [ -n "$skill" ]; then
            args+=(--skill "$skill")
        fi
    done < <(jq -r '(.skills // [])[]' <<<"$loop")

    echo "🔧 Creating cron job: $name ($domain, $schedule, ${timezone:-inherited tz})"

    "$HERMES_CMD" "${args[@]}"

    echo "✅ Created: $name"
done

echo ""
echo "📋 Current cron jobs:"
"$HERMES_CMD" cron list

echo ""
echo "🎯 To run a loop manually (get the id from 'hermes cron list'):"
echo "  hermes cron run <job-id>"
echo ""
echo "📊 To check artifacts after run:"
echo "  ls loop-engineer/artifacts/signals/"
echo "  ls loop-engineer/artifacts/tickets/"
echo "  ls loop-engineer/artifacts/tasks/"

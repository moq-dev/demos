#!/usr/bin/env bash
# Upload a Worker version that takes no traffic, then print `version_id=` and `preview_url=` lines for $GITHUB_OUTPUT.
# Arguments go to `wrangler versions upload`. Fails unless Wrangler reports both values.
set -euo pipefail

output=$(mktemp)
trap 'rm -f "$output"' EXIT

WRANGLER_OUTPUT_FILE_PATH=$output wrangler versions upload "$@" >&2

# Wrangler omits the preview URL while a Worker's preview URLs are off, which `wrangler triggers deploy` fixes.
jq -er 'select(.type == "version-upload")
	| if (.version_id | type == "string" and length > 0) and (.preview_url | type == "string" and length > 0) then "version_id=\(.version_id)\npreview_url=\(.preview_url)"
	else error("Wrangler reported no version ID or preview URL; is `preview_urls` applied?") end' "$output"

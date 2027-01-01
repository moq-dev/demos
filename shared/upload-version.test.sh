#!/usr/bin/env bash
# Check upload-version.sh against a stand-in Wrangler.
set -euo pipefail
cd "$(dirname "$0")"

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cat >"$dir/wrangler" <<'SH'
#!/usr/bin/env bash
echo "args: $*"
printf '%s\n' '{"type":"wrangler-session","version":1}' "$ENTRY" >"$WRANGLER_OUTPUT_FILE_PATH"
exit "${STATUS:-0}"
SH
chmod +x "$dir/wrangler"
export PATH="$dir:$PATH"

good='{"type":"version-upload","version_id":"abc","preview_url":"https://abc.example"}'
got=$(ENTRY=$good ./upload-version.sh --env live 2>"$dir/log")
[[ "$got" == $'version_id=abc\npreview_url=https://abc.example' ]] || { echo "unexpected output: $got" >&2; exit 1; }
grep -qx 'args: versions upload --env live' "$dir/log"

refuse() {
	if got=$(./upload-version.sh 2>/dev/null) || [[ -n "$got" ]]; then
		echo "accepted $1: $got" >&2
		exit 1
	fi
}
ENTRY='{"type":"version-upload","version_id":"abc"}' refuse "an upload without a preview URL"
for field in version_id preview_url; do
    for value in '""' true 1; do
        ENTRY=$(jq --arg key "$field" --argjson value "$value" '.[$key] = $value' <<< "$good") refuse "invalid $field"
    done
done
ENTRY='' refuse "an upload Wrangler did not report"
ENTRY=$good STATUS=1 refuse "a failed upload"
echo "upload-version tests passed"

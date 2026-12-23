#!/usr/bin/env bash
# Starts the images with the same compose file that the server uses, and tries them out.
#   SITE_TAG=test LIVE_TAG=test bash tools/check-container.sh
set -uo pipefail
cd "$(dirname "$0")/.."
export PORT="${PORT:-18080}"
compose() { docker compose -p gw2rpc-check "$@"; }
url="http://127.0.0.1:$PORT" errors=0
trap 'compose down --timeout 2 >/dev/null 2>&1' EXIT

compose up -d --pull never || exit 1
for _ in $(seq 20); do curl -fsS -o /dev/null "$url/api/live/health" 2>/dev/null && break; sleep 0.5; done

# expect <status> <content type> <path> [curl options]
expect() {
  local status="$1" type="$2" path="$3"; shift 3
  local actual; actual="$(curl -s -o /dev/null -w '%{http_code} %{content_type}' "$@" "$url$path")"
  [[ "$actual" == "$status $type"* || ( $status == 50 && "$actual" == 50* ) ]] || { echo "ERROR: $path answered \"$actual\" instead of \"$status $type\"" >&2; errors=$((errors + 1)); }
}
position='{"id":"00112233445566778899aabbccddeeff","map":15,"x":44000,"y":29000,"profession":1}'
json=(-H 'Content-Type: application/json')

expect 200 text/html /
expect 200 text/html /changelog/
expect 200 text/html /privacy/
expect 301 text/html '/copy-paste?chat_code=x'
expect 200 text/html '/copy-paste?chat_code=x' -L
expect 200 text/html /map/
for name in registry build support; do
  expect 200 application/json "/api/v2/$name"
  expect 200 application/json "/api/v2/$name.json"
done
expect 200 image/png /static/img/professions/prof_guardian.png
expect 200 image/webp /static/art/deimos.webp
expect 200 font/woff2 /static/fonts/alegreya-700-900-latin.woff2
expect 200 text/css /static/css/site.css
expect 404 text/html /does-not-exist
expect 404 text/html /api/v2/does-not-exist
expect 200 application/json /api/live/players
expect 204 '' /api/live/position "${json[@]}" -d "$position"
expect 422 '' /api/live/position "${json[@]}" -d "${position/15/38}"
expect 204 '' /api/live/leave "${json[@]}" -d '{"id":"00112233445566778899aabbccddeeff"}'

location="$(curl -s -o /dev/null -w '%{redirect_url}' "$url/copy-paste?chat_code=%5B%26BA%3D%5D")"
[[ "$location" == *'/copy-paste/?chat_code=%5B%26BA%3D%5D' ]] || { echo "ERROR: the redirect loses the query: $location" >&2; errors=$((errors + 1)); }

compose logs site 2>/dev/null | grep -qE 'GET /copy-paste|POST /api/live/' && { echo 'ERROR: requests with positions or names are logged' >&2; errors=$((errors + 1)); }

# The website has to keep working without the service.
compose stop live >/dev/null 2>&1
expect 200 text/html /
expect 50 '' /api/live/players

[ "$errors" -eq 0 ] && echo 'The containers work.' || { compose logs --tail 20; exit 1; }

#!/usr/bin/env bash
# End-to-end smoke test of the Rust server against a fresh PostgreSQL database.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
COMPOSE="$ROOT/docker-compose.yml"
DB="ros_smoke"
PORT="3011"
BASE="http://127.0.0.1:${PORT}"
COOKIES="$(mktemp)"
SERVER_LOG="$ROOT/target/smoke-server.log"

export PATH="$HOME/.cargo/bin:$PATH"
export HTTPS_PROXY="${HTTPS_PROXY:-http://127.0.0.1:8899}"
export HTTP_PROXY="${HTTP_PROXY:-http://127.0.0.1:8899}"
export RUSTUP_USE_CURL=1

cleanup() {
  if [[ -n "${SERVER_PID:-}" ]]; then kill "$SERVER_PID" 2>/dev/null || true; fi
  rm -f "$COOKIES"
}
trap cleanup EXIT

mkdir -p "$ROOT/target"
docker compose -f "$COMPOSE" exec -T postgres psql -U ros -d postgres -v ON_ERROR_STOP=1 -c "DROP DATABASE IF EXISTS $DB" >/dev/null
docker compose -f "$COMPOSE" exec -T postgres psql -U ros -d postgres -v ON_ERROR_STOP=1 -c "CREATE DATABASE $DB" >/dev/null

SESSION_KEY="$(printf 'ab%.0s' {1..64})"
DATABASE_URL="postgres://ros:ros@127.0.0.1:5433/$DB" \
BIND_ADDR="127.0.0.1:$PORT" \
SESSION_KEY="$SESSION_KEY" \
  cargo run --manifest-path "$ROOT/Cargo.toml" -p ros-server >"$SERVER_LOG" 2>&1 &
SERVER_PID=$!

for _ in $(seq 1 80); do
  if curl -fsS "$BASE/health" >/dev/null 2>&1; then break; fi
  sleep 0.5
done
curl -fsS "$BASE/health" | grep -q '"db":"up"'

STATUS=""
BODY=""
post() {
  local uri="$1" data="$2"
  local out
  out="$(curl -sS -b "$COOKIES" -c "$COOKIES" -H 'Content-Type: application/json' \
    -d "$data" -w $'\n%{http_code}' "$BASE$uri")"
  STATUS="${out##*$'\n'}"
  BODY="${out%$'\n'*}"
}

field() {
  printf '%s' "$BODY" | python3 -c 'import json,sys; print(json.load(sys.stdin)[sys.argv[1]])' "$1"
}

expect() {
  if [[ "$STATUS" != "$1" ]]; then
    echo "smoke failed: $2 expected $1 got $STATUS: $BODY" >&2
    exit 1
  fi
}

post /setup '{"restaurant_name":"Smoke House","branch_name":"Main","owner_name":"Owner","pin":"1234"}'
expect 201 setup
post /auth/login '{"pin":"1234"}'
expect 200 login

post /setup '{"restaurant_name":"Again","branch_name":"Main","owner_name":"Owner","pin":"1234"}'
expect 409 duplicate setup

post /catalog/items '{"name":"Coffee","price_cents":1250}'
expect 201 create item
ITEM="$(field id)"

post /orders "{\"lines\":[{\"item_id\":\"$ITEM\",\"quantity\":2}]}"
expect 201 create order
ORDER="$(field id)"
TOTAL="$(field total_cents)"
[[ "$TOTAL" == "2500" ]] || { echo "bad total: $TOTAL" >&2; exit 1; }

post "/orders/$ORDER/submit" '{}'
expect 200 submit

QUEUE_BODY="$(curl -fsS -b "$COOKIES" "$BASE/kitchen/queue?station=main")"
QUEUE="$(printf '%s' "$QUEUE_BODY" | python3 -c 'import json,sys; print(json.load(sys.stdin)[0]["id"])')"

post "/kitchen/$QUEUE/fire" '{}'
expect 200 fire
post "/kitchen/$QUEUE/complete" '{}'
expect 200 complete
post "/orders/$ORDER/pay" '{}'
expect 200 pay
[[ "$(field status)" == "paid" ]] || { echo "order not paid" >&2; exit 1; }
post "/orders/$ORDER/pay" '{}'
expect 409 duplicate payment

echo "SMOKE_OK"

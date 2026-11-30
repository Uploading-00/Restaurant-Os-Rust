#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ "${ROS_USE_DOH_PROXY:-0}" == "1" ]]; then
  export HTTPS_PROXY="${HTTPS_PROXY:-http://127.0.0.1:8899}"
  export HTTP_PROXY="${HTTP_PROXY:-http://127.0.0.1:8899}"
fi

docker compose up -d postgres
export DATABASE_URL="${DATABASE_URL:-postgres://ros:ros@127.0.0.1:5433/ros}"
cargo run -p ros-server

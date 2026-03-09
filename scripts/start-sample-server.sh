#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
STATE_DIR="${ROOT_DIR}/.mise/state"
PID_FILE="${STATE_DIR}/sample-server.pid"
LOG_FILE="${STATE_DIR}/sample-server.log"
PORT="${KURT_SAMPLE_PORT:-3000}"

mkdir -p "${STATE_DIR}"

if [[ -f "${PID_FILE}" ]]; then
  PID="$(cat "${PID_FILE}")"
  if kill -0 "${PID}" 2>/dev/null; then
    exit 0
  fi
  rm -f "${PID_FILE}"
fi

OCCUPIED_PID="$(lsof -ti tcp:${PORT} 2>/dev/null || true)"
if [[ -n "${OCCUPIED_PID}" ]]; then
  echo "port ${PORT} is already in use by pid ${OCCUPIED_PID}" >&2
  echo "free the port or run mise run stop if a previous dev session left the sample server behind" >&2
  exit 1
fi

(
  cd "${ROOT_DIR}/example/server"
  cargo run >"${LOG_FILE}" 2>&1
) &

echo "$!" >"${PID_FILE}"

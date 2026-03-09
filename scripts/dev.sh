#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SERVER_URL="http://127.0.0.1:${KURT_SAMPLE_PORT:-3000}"
SERVER_LOG="${ROOT_DIR}/.mise/state/sample-server.log"

cleanup() {
  bash "${ROOT_DIR}/scripts/stop-sample-server.sh" >/dev/null 2>&1 || true
}

cd "${ROOT_DIR}"
bash "${ROOT_DIR}/scripts/start-sample-server.sh"
trap cleanup EXIT INT TERM

ready=0
for _ in $(seq 1 50); do
  if curl -fsS "${SERVER_URL}" >/dev/null 2>&1; then
    ready=1
    break
  fi
  sleep 0.2
done

if [[ "${ready}" -ne 1 ]]; then
  echo "sample server did not become ready at ${SERVER_URL}" >&2
  if [[ -f "${SERVER_LOG}" ]]; then
    echo "recent server log:" >&2
    tail -n 50 "${SERVER_LOG}" >&2
  fi
  exit 1
fi

cargo run

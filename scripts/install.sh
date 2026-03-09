#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
INSTALL_DIR="${KURT_INSTALL_DIR:-/usr/local/bin}"

cd "${ROOT_DIR}"
cargo build --release
install -d "${INSTALL_DIR}"
install -m 0755 "${ROOT_DIR}/target/release/kurt" "${INSTALL_DIR}/kurt"

#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

echo '==> Checking formatting'
cargo +stable fmt --all -- --check

echo '==> Running Clippy'
cargo +stable clippy --locked --all-targets -- -D warnings

echo '==> Running tests'
cargo +stable test --locked

echo '==> Building release'
cargo +stable build --release --locked

echo '==> All CI checks passed'

#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

cargo +stable metadata --locked --no-deps --format-version 1 |
  jq -er '.packages[] | select(.name == "caffeinateui") | .version'

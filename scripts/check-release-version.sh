#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

: "${RELEASE_TAG:?Set RELEASE_TAG to the release tag}"

if [[ ! "$RELEASE_TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Expected a tag in the form vMAJOR.MINOR.PATCH" >&2
  exit 1
fi

cargo_version=$(./scripts/cargo-version.sh)

if [[ "${RELEASE_TAG#v}" != "$cargo_version" ]]; then
  echo "Version mismatch: tag=$RELEASE_TAG, Cargo=$cargo_version" >&2
  exit 1
fi

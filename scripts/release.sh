#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [[ -n "$(git status --porcelain)" ]]; then
  echo "Commit or remove working tree changes before releasing." >&2
  exit 1
fi

version=$(./scripts/cargo-version.sh)
tag="v$version"
version_pattern='^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$'
if [[ ! "$tag" =~ $version_pattern ]]; then
  echo "Expected a version in the form MAJOR.MINOR.PATCH: $version" >&2
  exit 1
fi

# Compare against tags from the release remote as well as local tags.
git fetch origin --tags

is_newer_version() {
  local candidate=$1 previous=$2 i
  local -a candidate_parts previous_parts
  IFS=. read -r -a candidate_parts <<< "${candidate#v}"
  IFS=. read -r -a previous_parts <<< "${previous#v}"
  for i in 0 1 2; do
    if (( 10#${candidate_parts[i]} > 10#${previous_parts[i]} )); then
      return 0
    elif (( 10#${candidate_parts[i]} < 10#${previous_parts[i]} )); then
      return 1
    fi
  done
  return 1
}

while IFS= read -r existing_tag; do
  [[ "$existing_tag" =~ $version_pattern ]] || continue
  if ! is_newer_version "$tag" "$existing_tag"; then
    echo "$tag is not newer than $existing_tag. No tag created." >&2
    exit 1
  fi
done < <(git tag --list 'v*')

git tag "$tag"
git push origin "refs/tags/$tag"
echo "Pushed $tag. GitHub Actions will build and publish the DMG."

#!/usr/bin/env bash
# Writes the version badge the READMEs show. The release workflow runs it with the published tag:
# scripts/version-badge.sh v1.2.3
set -euo pipefail
version="${1#v}"
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
  echo "Not a version: $1" >&2
  exit 1
fi
label=63
value=$((7 * ${#version} + 14))
centre=$((label + value / 2))
printf '<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="20" role="img" aria-label="version: %s"><rect width="%d" height="20" fill="#3f3f46"/><rect x="%d" width="%d" height="20" fill="#be123c"/><g fill="#fff" font-family="monospace" font-size="11" text-anchor="middle"><text x="31.5" y="14">version</text><text x="%d.5" y="14">%s</text></g></svg>\n' \
  "$((label + value))" "$version" "$label" "$label" "$value" "$centre" "$version" \
  >"$(dirname "$0")/../docs/assets/badge-version.svg"

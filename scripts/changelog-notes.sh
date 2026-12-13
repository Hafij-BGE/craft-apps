#!/usr/bin/env bash
# Prints the release notes for a version: its CHANGELOG.md entry and the two entries before it.
# Usage: scripts/changelog-notes.sh 1.2   (a leading v is fine)
set -euo pipefail
cd "$(dirname "$0")/.."
v="${1:?usage: scripts/changelog-notes.sh <version>}"
v="${v#v}"
awk -v v="$v" '
  /^## / { if (started) n++; if ($2 == v) started = 1 }
  started && n < 3 { print }
' CHANGELOG.md

#!/usr/bin/env bash
# One step: asks for the font repository's read-only token (typed hidden), scrambles it and stores the
# result as the GitHub secret CRAFT_FONT_SOURCE_SEALED, so the next build has the token inside.
# The token is never written to a file. Run it again with a new token to replace it.
set -euo pipefail
cd "$(dirname "$0")/.."
REPO="${CRAFT_APPS_REPO:-Hafij-BGE/craft-apps}"
export GH_TOKEN="${GH_TOKEN:-$(gh auth token -u Hafij-BGE)}"
sealed="$(python3 scripts/seal-font-token.py)"
gh secret set CRAFT_FONT_SOURCE_SEALED --repo "$REPO" --body "$sealed"
echo "Done: the next build carries the font token."

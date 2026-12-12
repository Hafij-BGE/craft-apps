#!/usr/bin/env bash
# Run once: asks for the font repository's read-only token (typed hidden), scrambles it and keeps the
# result in ~/.config/craft-apps/font-token.sealed (outside the repository, readable only by you).
# Every later build (scripts/release.sh, packaging/build-*.sh) picks it up by itself.
# Run it again with a new token to replace it.
set -euo pipefail
cd "$(dirname "$0")/.."
FILE="${CRAFT_FONT_TOKEN_FILE:-$HOME/.config/craft-apps/font-token.sealed}"
mkdir -p "$(dirname "$FILE")"
umask 077
python3 scripts/seal-font-token.py > "$FILE"
chmod 600 "$FILE"
echo "Saved to $FILE. The next build carries the font token."

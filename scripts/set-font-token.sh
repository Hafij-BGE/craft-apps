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
if [ "${1:-}" = "--dialog" ]; then
  # A small window with a hidden field: paste works there.
  token="$(zenity --entry --hide-text --title "Font source token" --text "Paste the read-only token, then OK:" --width 460)" || { echo "Cancelled."; exit 1; }
elif [ "${1:-}" = "--clipboard" ]; then
  # Copy the token first (in the browser); this reads it from the clipboard, no typing or pasting here.
  if command -v wl-paste >/dev/null; then token="$(wl-paste -n)"; elif command -v xclip >/dev/null; then token="$(xclip -o -selection clipboard)"; else echo "No wl-paste or xclip."; exit 1; fi
else
  IFS= read -rsp "Read-only token (paste it, nothing shows, then Enter): " token
  echo
fi
[ -n "$token" ] || { echo "No token entered."; rm -f "$FILE"; exit 1; }
printf '%s' "$token" | python3 scripts/seal-font-token.py > "$FILE"
unset token
chmod 600 "$FILE"
echo "Saved to $FILE. The next build carries the font token."

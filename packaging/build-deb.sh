#!/usr/bin/env bash
# Builds the .deb packages into $DIST (default: dist/):
#   craft-apps-fonts_<v>_all.deb   the fonts all three apps map from /usr/share/craft-apps/fonts
#   craft-word_<v>_<arch>.deb  craft-powerpoint_...  craft-excel_...
# Usage: packaging/build-deb.sh [--skip-build] [word|powerpoint|excel|fonts ...]   (default: all)
# Env: CARGO_TARGET_DIR (default ~/.cache/ca-target), DIST, CRAFT_APPS_VERSION.
set -euo pipefail
export GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0="*" GIT_CONFIG_KEY_1=core.fileMode GIT_CONFIG_VALUE_1=false
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
HERE="$ROOT/packaging"
. "$HERE/lib.sh"
. "$HERE/apps.sh"
FONTS_SHARED=/usr/share/craft-apps/fonts
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/ca-target}"
DIST="${DIST:-$ROOT/dist}"; mkdir -p "$DIST"
ARCH="$(dpkg --print-architecture)"
MAINTAINER="${CRAFT_APPS_MAINTAINER:-Md. Hafijur Rahman <craft-apps@localhost>}"
SKIP_BUILD=0; TARGETS=()
for a in "$@"; do case "$a" in --skip-build) SKIP_BUILD=1;; word|powerpoint|excel|fonts) TARGETS+=("$a");; *) echo "unknown: $a" >&2; exit 2;; esac; done
[ ${#TARGETS[@]} = 0 ] && TARGETS=(word powerpoint excel)
export PKG_CONFIG_PATH="${PKG_CONFIG_PATH:-$HOME/.local/opt/webkit-dev/usr/lib/x86_64-linux-gnu/pkgconfig:$HOME/.local/opt/webkit-dev/usr/share/pkgconfig}"
fontpin() { case "$1" in word) fonts_ref wordcraft;; *) fonts_ref deckcraft;; esac; }
FILE_VERSION="${VERSION//+/-}"

build_app() {
  local app="$1" up; up="$(app_up "$app")"
  if [ "$SKIP_BUILD" = 0 ]; then
    echo "==> build craft-$app"
    (cd "$ROOT/apps/$app" && env WORDCRAFT_BUILD_SHA="$(upstream_commit wordcraft)" \
      CRAFT_FONTS_DIR="$(fonts_dir "$(fontpin "$app")")/fonts" CRAFT_FONTS_SHARED="$FONTS_SHARED" \
      cargo build --release -j "${JOBS:-9}")
  fi
  local STAGE="${STAGE_ROOT:-/tmp/craft-apps-stage}/craft-$app"; rm -rf "$STAGE"; mkdir -p "$STAGE/DEBIAN"
  install -Dm755 "$CARGO_TARGET_DIR/release/craft-$app" "$STAGE/usr/bin/craft-$app"
  strip "$STAGE/usr/bin/craft-$app" 2>/dev/null || true
  local icon; icon="$(app_icon "$app")"
  for f in "$ROOT"/assets/hicolor/*/apps/craft-suite-$icon.*; do
    d="$(dirname "$f")"; install -Dm644 "$f" "$STAGE/usr/share/icons/hicolor/${d#"$ROOT/assets/hicolor/"}/craft-$app.${f##*.}"
  done
  install -Dm644 "$ROOT/upstream/$up/packaging/linux/ai.storyteller.$up.mime.xml" "$STAGE/usr/share/mime/packages/craft-apps-$up.xml"
  mkdir -p "$STAGE/usr/share/applications"
  cat >"$STAGE/usr/share/applications/craft-$app.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=$(app_name "$app")
GenericName=$(app_generic "$app")
Comment=$(app_desc "$app")
Keywords=$(app_keywords "$app")
Exec=craft-$app %F
TryExec=craft-$app
Icon=craft-$app
Terminal=false
StartupNotify=true
StartupWMClass=craft-$app
Categories=$(app_cats "$app")
MimeType=$(app_mime "$app")
EOF
  local DOC="$STAGE/usr/share/doc/craft-$app"; mkdir -p "$DOC"
  cp "$ROOT/README.md" "$DOC/" 2>/dev/null || true
  for f in LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md; do [ -f "$ROOT/upstream/$up/$f" ] && cp "$ROOT/upstream/$up/$f" "$DOC/$up-$f"; done
  printf 'Upstream-Name: craft-%s\nComment: %s by ArtCraft (https://github.com/storytold/%s)\nFiles: *\nLicense: MIT or Apache-2.0\n' "$app" "$up" "$up" >"$DOC/copyright"
  # Bundle shared fonts in a one-shot archive installed into /usr/share/craft-apps/fonts by postinst.
  local FSTAGE="$STAGE.fonts"; rm -rf "$FSTAGE"; mkdir -p "$FSTAGE"
  declare -A FONT_SRC=()
  for ref in $(fonts_ref wordcraft) $(fonts_ref deckcraft); do
    dir="$(cd "$(fonts_dir "$ref")" && pwd -P)"
    while read -r file; do
      src="$(realpath -e "$dir/$file")"; rel="${src#"$dir"/}"
      [ -z "${FONT_SRC[$rel]:-}" ] && FONT_SRC[$rel]="$src"
    done < <(grep -hv '^[[:space:]]*\(#\|$\)' "$dir"/fonts/*manifest.txt | awk -F'|' '{gsub(/^[ \t]+|[ \t]+$/, "", $3); print $3}')
  done
  for rel in "${!FONT_SRC[@]}"; do install -Dm644 "${FONT_SRC[$rel]}" "$FSTAGE/$rel"; done
  printf '%s\n' "$VERSION" >"$FSTAGE/.version"
  mkdir -p "$STAGE/usr/share/craft-$app"
  tar -C "$FSTAGE" -cJf "$STAGE/usr/share/craft-$app/fonts.tar.xz" .
  rm -rf "$FSTAGE"
  local GLIBC SIZE
  GLIBC="$(objdump -T "$STAGE/usr/bin/craft-$app" 2>/dev/null | grep -o 'GLIBC_[0-9][0-9.]*' | sed 's/GLIBC_//' | sort -uV | tail -n1 || true)"
  GLIBC="${GLIBC:-2.35}"; SIZE="$(du -sk --exclude=DEBIAN "$STAGE" | cut -f1)"
  cat >"$STAGE/DEBIAN/control" <<EOF
Package: craft-$app
Version: $VERSION
Architecture: $ARCH
Maintainer: $MAINTAINER
Installed-Size: $SIZE
Depends: libc6 (>= $GLIBC), libgcc-s1, libxkbcommon0, libxkbcommon-x11-0, libasound2t64 | libasound2, libvulkan1 | libegl1, libwebkit2gtk-4.1-0, libgtk-3-0t64 | libgtk-3-0
Recommends: libwayland-client0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, mesa-vulkan-drivers, xdg-desktop-portal
Section: editors
Priority: optional
Description: $(app_name "$app") ($(app_desc "$app"))
 $(app_name "$app") is ArtCraft's $(echo "$up" | sed 's/./\U&/') with Ask AI (chat and web sign-in shared with the other Reefora office apps),
 the Craft right-click menu and one shared set of fonts. Earlier name: Craft $(app_old_name "$app").
 .
 Created by Md. Hafijur Rahman. Source: $up by ArtCraft (https://github.com/storytold).
EOF
  install -m755 "$HERE/postinst" "$STAGE/DEBIAN/postinst"; install -m755 "$HERE/postinst" "$STAGE/DEBIAN/postrm"
  local OUT="$DIST/craft-${app}_${FILE_VERSION}_${ARCH}.deb"
  dpkg-deb --root-owner-group -Zxz --build "$STAGE" "$OUT" >/dev/null; echo "==> wrote $OUT"
}

build_fonts() {
  local STAGE="${STAGE_ROOT:-/tmp/craft-apps-stage}/craft-apps-fonts"; rm -rf "$STAGE"; mkdir -p "$STAGE/DEBIAN"
  declare -A FONT_SRC=()
  for ref in $(fonts_ref wordcraft) $(fonts_ref deckcraft); do
    dir="$(cd "$(fonts_dir "$ref")" && pwd -P)"
    while read -r file; do
      src="$(realpath -e "$dir/$file")"; rel="${src#"$dir"/}"
      if [ -z "${FONT_SRC[$rel]:-}" ]; then FONT_SRC[$rel]="$src"
      elif ! cmp -s "$src" "${FONT_SRC[$rel]}"; then echo "error: craft-fonts $ref: $rel differs from another pin's copy" >&2; exit 1; fi
    done < <(grep -hv '^[[:space:]]*\(#\|$\)' "$dir"/fonts/*manifest.txt | awk -F'|' '{gsub(/^[ \t]+|[ \t]+$/, "", $3); print $3}')
  done
  for rel in "${!FONT_SRC[@]}"; do install -Dm644 "${FONT_SRC[$rel]}" "$STAGE$FONTS_SHARED/$rel"; done
  local DOC="$STAGE/usr/share/doc/craft-apps-fonts"; mkdir -p "$DOC"
  for d in "$ROOT"/build/craft-fonts-*/fonts/*/; do [ -f "$d/OFL.txt" ] && cp "$d/OFL.txt" "$DOC/OFL-$(basename "$d").txt"; done
  printf 'Upstream-Name: craft-fonts\nComment: https://github.com/storytold/craft-fonts\nFiles: *\nLicense: OFL-1.1\n' >"$DOC/copyright"
  SIZE="$(du -sk --exclude=DEBIAN "$STAGE" | cut -f1)"
  cat >"$STAGE/DEBIAN/control" <<EOF
Package: craft-apps-fonts
Version: $VERSION
Architecture: all
Maintainer: $MAINTAINER
Installed-Size: $SIZE
Section: fonts
Priority: optional
Description: Fonts shared by Reefora Writer, Slides and Sheets
 The craft-fonts the three apps map at run time from $FONTS_SHARED, held once.
EOF
  local OUT="$DIST/craft-apps-fonts_${FILE_VERSION}_all.deb"
  dpkg-deb --root-owner-group -Zxz --build "$STAGE" "$OUT" >/dev/null; echo "==> wrote $OUT"
}

for t in "${TARGETS[@]}"; do if [ "$t" = fonts ]; then build_fonts; else build_app "$t"; fi; done

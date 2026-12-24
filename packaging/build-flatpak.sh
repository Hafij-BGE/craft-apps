#!/usr/bin/env bash
# Builds self-contained Flatpak bundles (.flatpak) into $DIST (default: dist/):
#   craft-word_<v>_<arch>.flatpak  craft-powerpoint_...  craft-excel_...
# Usage: packaging/build-flatpak.sh [--skip-build] [word|powerpoint|excel ...]   (default: all)
# Env: CARGO_TARGET_DIR (default ~/.cache/ca-target), DIST, CRAFT_APPS_VERSION, FLATPAK_RUNTIME_VERSION (default 46).
set -euo pipefail
export GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0="*" GIT_CONFIG_KEY_1=core.fileMode GIT_CONFIG_VALUE_1=false
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
HERE="$ROOT/packaging"
. "$HERE/lib.sh"
. "$HERE/apps.sh"
FONTS_SHARED=/app/share/craft-apps/fonts
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/ca-target}"
DIST="${DIST:-$ROOT/dist}"; mkdir -p "$DIST"
ARCH="$(uname -m)"
FILE_VERSION="${VERSION//+/-}"
RUNTIME_VER="${FLATPAK_RUNTIME_VERSION:-46}"
SKIP_BUILD=0; TARGETS=()
for a in "$@"; do case "$a" in --skip-build) SKIP_BUILD=1;; word|powerpoint|excel) TARGETS+=("$a");; *) echo "unknown: $a" >&2; exit 2;; esac; done
[ ${#TARGETS[@]} = 0 ] && TARGETS=(word powerpoint excel)
fontpin() { case "$1" in word) fonts_ref wordcraft;; *) fonts_ref deckcraft;; esac; }
app_id() { case "$1" in word) echo io.github.hafij_bge.CraftWord;; powerpoint) echo io.github.hafij_bge.CraftPowerPoint;; excel) echo io.github.hafij_bge.CraftExcel;; esac; }

build_app() {
  local app="$1" up id; up="$(app_up "$app")"; id="$(app_id "$app")"
  if [ "$SKIP_BUILD" = 0 ]; then
    echo "==> build craft-$app (flatpak)"
    (cd "$ROOT/apps/$app" && env WORDCRAFT_BUILD_SHA="$(upstream_commit wordcraft)" \
      CRAFT_FONTS_DIR="$(fonts_dir "$(fontpin "$app")")/fonts" CRAFT_FONTS_SHARED="$FONTS_SHARED" \
      cargo build --release -j "${JOBS:-9}")
  fi
  local BUILD_DIR="${STAGE_ROOT:-/tmp/craft-apps-flatpak}/build-$app"
  local REPO_DIR="${STAGE_ROOT:-/tmp/craft-apps-flatpak}/repo-$app"
  rm -rf "$BUILD_DIR" "$REPO_DIR"
  mkdir -p "$BUILD_DIR/files" "$BUILD_DIR/var"
  cat >"$BUILD_DIR/metadata" <<EOF
[Application]
name=$id
runtime=org.gnome.Platform/$ARCH/$RUNTIME_VER
sdk=org.gnome.Sdk/$ARCH/$RUNTIME_VER
command=craft-$app
EOF
  install -Dm755 "$CARGO_TARGET_DIR/release/craft-$app" "$BUILD_DIR/files/bin/craft-$app"
  strip "$BUILD_DIR/files/bin/craft-$app" 2>/dev/null || true

  # Bundle the app's fonts into /app/share/craft-apps/fonts.
  local fdir; fdir="$(cd "$(fonts_dir "$(fontpin "$app")")" && pwd -P)"
  while read -r file; do
    src="$(realpath -e "$fdir/$file")"; rel="${src#"$fdir"/}"
    install -Dm644 "$src" "$BUILD_DIR/files/share/craft-apps/fonts/$rel"
  done < <(grep -hv '^[[:space:]]*\(#\|$\)' "$fdir"/fonts/*manifest.txt | awk -F'|' '{gsub(/^[ \t]+|[ \t]+$/, "", $3); print $3}')

  local icon; icon="$(app_icon "$app")"
  for f in "$ROOT"/assets/hicolor/*/apps/craft-suite-$icon.*; do
    d="$(dirname "$f")"; install -Dm644 "$f" "$BUILD_DIR/files/share/icons/hicolor/${d#"$ROOT/assets/hicolor/"}/$id.${f##*.}"
  done
  install -Dm644 "$ROOT/upstream/$up/packaging/linux/ai.storyteller.$up.mime.xml" "$BUILD_DIR/files/share/mime/packages/$id.xml"
  mkdir -p "$BUILD_DIR/files/share/applications"
  cat >"$BUILD_DIR/files/share/applications/$id.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=$(app_name "$app")
GenericName=$(app_generic "$app")
Comment=$(app_desc "$app")
Keywords=$(app_keywords "$app")
Exec=craft-$app %F
Icon=$id
Terminal=false
StartupNotify=true
StartupWMClass=craft-$app
Categories=$(app_cats "$app")
MimeType=$(app_mime "$app")
EOF
  flatpak build-finish "$BUILD_DIR" \
    --command="craft-$app" \
    --share=ipc \
    --share=network \
    --socket=fallback-x11 \
    --socket=wayland \
    --socket=pulseaudio \
    --device=dri \
    --filesystem=home
  flatpak build-export "$REPO_DIR" "$BUILD_DIR"
  local OUT="$DIST/craft-${app}_${FILE_VERSION}_${ARCH}.flatpak"
  flatpak build-bundle "$REPO_DIR" "$OUT" "$id" --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo
  echo "==> wrote $OUT"
}

for t in "${TARGETS[@]}"; do build_app "$t"; done

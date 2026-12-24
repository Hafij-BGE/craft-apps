#!/usr/bin/env bash
# Builds Fedora .rpm packages into $DIST (default: dist/):
#   craft-apps-fonts-<v>-1.noarch.rpm
#   craft-word-<v>-1.<arch>.rpm  craft-powerpoint-...  craft-excel-...
# Usage: packaging/build-rpm.sh [--skip-build] [word|powerpoint|excel|fonts ...]   (default: all)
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
RPM_ARCH="$(uname -m)"
RPM_VERSION="${VERSION//-/.}"
RPM_VERSION="${RPM_VERSION//+/\.}"
SKIP_BUILD=0; TARGETS=()
for a in "$@"; do case "$a" in --skip-build) SKIP_BUILD=1;; word|powerpoint|excel|fonts) TARGETS+=("$a");; *) echo "unknown: $a" >&2; exit 2;; esac; done
[ ${#TARGETS[@]} = 0 ] && TARGETS=(word powerpoint excel)
fontpin() { case "$1" in word) fonts_ref wordcraft;; *) fonts_ref deckcraft;; esac; }
TOPDIR="${STAGE_ROOT:-/tmp/craft-apps-rpmbuild}"

build_app() {
  local app="$1" up; up="$(app_up "$app")"
  if [ "$SKIP_BUILD" = 0 ]; then
    echo "==> build craft-$app (rpm)"
    (cd "$ROOT/apps/$app" && env WORDCRAFT_BUILD_SHA="$(upstream_commit wordcraft)" \
      CRAFT_FONTS_DIR="$(fonts_dir "$(fontpin "$app")")/fonts" CRAFT_FONTS_SHARED="$FONTS_SHARED" \
      cargo build --release -j "${JOBS:-9}")
  fi
  local STAGE="$TOPDIR/stage-craft-$app"; rm -rf "$STAGE"
  mkdir -p "$TOPDIR"/{BUILD,RPMS,SOURCES,SPECS,SRPMS} "$STAGE"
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
  # Bundle shared fonts in a one-shot archive installed into /usr/share/craft-apps/fonts by %post.
  local FSTAGE="$TOPDIR/fonts-stage-$app"; rm -rf "$FSTAGE"; mkdir -p "$FSTAGE"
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
  local SPEC="$TOPDIR/SPECS/craft-$app.spec"
  cat >"$SPEC" <<EOF
%global debug_package %{nil}
Name:           craft-$app
Version:        $RPM_VERSION
Release:        1
Summary:        $(app_name "$app") ($(app_desc "$app"))
License:        MIT OR Apache-2.0
URL:            https://github.com/Hafij-BGE/craft-apps
Requires:       gtk3, webkit2gtk4.1, libxkbcommon, libxkbcommon-x11, alsa-lib

%description
$(app_name "$app") is ArtCraft's $(echo "$up" | sed 's/./\U&/') with Ask AI (chat and web sign-in shared with the other Reefora office apps),
the Craft right-click menu and one shared set of fonts.

%install
cp -a "$STAGE"/* %{buildroot}/

%post
arc="/usr/share/craft-$app/fonts.tar.xz"
if [ -f "\$arc" ]; then
  ver="\$(tar -xJOf "\$arc" ./.version 2>/dev/null || true)"
  cur="\$(cat /usr/share/craft-apps/fonts/.version 2>/dev/null || true)"
  if [ ! -d /usr/share/craft-apps/fonts ] || [ -z "\$cur" ] || [ "\$cur" != "\$ver" ]; then
    mkdir -p /usr/share/craft-apps/fonts
    tar -xJf "\$arc" -C /usr/share/craft-apps/fonts
  fi
  rm -f "\$arc"
fi
update-desktop-database /usr/share/applications >/dev/null 2>&1 || true
update-mime-database /usr/share/mime >/dev/null 2>&1 || true
gtk-update-icon-cache -q /usr/share/icons/hicolor >/dev/null 2>&1 || true

%postun
if [ ! -x /usr/bin/craft-word ] && [ ! -x /usr/bin/craft-powerpoint ] && [ ! -x /usr/bin/craft-excel ]; then
  rm -rf /usr/share/craft-apps/fonts
fi
update-desktop-database /usr/share/applications >/dev/null 2>&1 || true
update-mime-database /usr/share/mime >/dev/null 2>&1 || true
gtk-update-icon-cache -q /usr/share/icons/hicolor >/dev/null 2>&1 || true

%files
/usr/bin/craft-$app
/usr/share/craft-$app/fonts.tar.xz
/usr/share/applications/craft-$app.desktop
/usr/share/icons/hicolor/*/apps/craft-$app.*
/usr/share/mime/packages/craft-apps-$up.xml
/usr/share/doc/craft-$app
EOF
  rpmbuild --define "_topdir $TOPDIR" --target "$RPM_ARCH" -bb "$SPEC" >/dev/null
  local OUT="$DIST/craft-${app}-${RPM_VERSION}-1.${RPM_ARCH}.rpm"
  cp "$TOPDIR/RPMS/$RPM_ARCH/craft-${app}-${RPM_VERSION}-1.${RPM_ARCH}.rpm" "$OUT"
  echo "==> wrote $OUT"
}

build_fonts() {
  local STAGE="$TOPDIR/stage-craft-apps-fonts"; rm -rf "$STAGE"
  mkdir -p "$TOPDIR"/{BUILD,RPMS,SOURCES,SPECS,SRPMS} "$STAGE"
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
  local SPEC="$TOPDIR/SPECS/craft-apps-fonts.spec"
  cat >"$SPEC" <<EOF
%global debug_package %{nil}
Name:           craft-apps-fonts
Version:        $RPM_VERSION
Release:        1
Summary:        Fonts shared by Reefora Writer, Slides and Sheets
License:        OFL-1.1
BuildArch:      noarch
URL:            https://github.com/Hafij-BGE/craft-apps

%description
The craft-fonts the three Reefora office apps map at run time from $FONTS_SHARED, held once.

%install
cp -a "$STAGE"/* %{buildroot}/

%files
$FONTS_SHARED
/usr/share/doc/craft-apps-fonts
EOF
  rpmbuild --define "_topdir $TOPDIR" -bb "$SPEC" >/dev/null
  local OUT="$DIST/craft-apps-fonts-${RPM_VERSION}-1.noarch.rpm"
  cp "$TOPDIR/RPMS/noarch/craft-apps-fonts-${RPM_VERSION}-1.noarch.rpm" "$OUT"
  echo "==> wrote $OUT"
}

for t in "${TARGETS[@]}"; do if [ "$t" = fonts ]; then build_fonts; else build_app "$t"; fi; done

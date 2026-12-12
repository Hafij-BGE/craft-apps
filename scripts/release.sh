#!/usr/bin/env bash
# One command to release: ./scripts/release.sh 1.1
# Writes VERSION, commits, tags v<version>, pushes, waits for the Linux .deb build (GitHub makes the
# release), then runs the Windows build and waits for it. Nothing heavy runs on this computer.
set -euo pipefail
cd "$(dirname "$0")/.."
v="${1:?usage: scripts/release.sh <version, like 1.1>}"
REPO="${CRAFT_APPS_REPO:-Hafij-BGE/craft-apps}"
export GH_TOKEN="${GH_TOKEN:-$(gh auth token -u Hafij-BGE)}"
# The font token: the scrambled copy kept outside the repository goes to GitHub's build secret.
TOKEN_FILE="${CRAFT_FONT_TOKEN_FILE:-$HOME/.config/craft-apps/font-token.sealed}"
if [ -s "$TOKEN_FILE" ]; then
  gh secret set CRAFT_FONT_SOURCE_SEALED --repo "$REPO" < "$TOKEN_FILE"
else
  echo "No font token yet (run scripts/set-font-token.sh): the apps build without the built-in token."
fi
[ "$(git branch --show-current)" = main ] || { echo "Run this on main."; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "Commit or stash your changes first."; exit 1; }
echo "$v" > VERSION
git add VERSION
git -c user.name=Hafij-BGE -c user.email=mdhafijur.rahman@ogr.deu.edu.tr commit -qm "Version $v"
git tag "v$v"
cred='credential.helper=!f() { echo username=Hafij-BGE; echo "password=$GH_TOKEN"; }; f'
git -c credential.helper= -c "$cred" push origin main "v$v"
sleep 15
run=$(gh run list --repo "$REPO" --workflow ci.yml --branch "v$v" --limit 1 --json databaseId -q '.[0].databaseId')
gh run watch "$run" --repo "$REPO" --exit-status
gh workflow run windows.yml --repo "$REPO" -f "tag=v$v"
sleep 15
win=$(gh run list --repo "$REPO" --workflow windows.yml --limit 1 --json databaseId -q '.[0].databaseId')
gh run watch "$win" --repo "$REPO" --exit-status
echo "Released v$v: https://github.com/$REPO/releases/tag/v$v"

#!/usr/bin/env bash
# One command to release: ./scripts/release.sh 1.1
# Writes VERSION, commits, tags v<version>, pushes, waits for the Linux .deb build (GitHub makes the
# release), then GitHub builds Linux and Windows and publishes. Nothing runs on this computer.
set -euo pipefail
cd "$(dirname "$0")/.."
v="${1:?usage: scripts/release.sh <version, like 1.1>}"
REPO="${CRAFT_APPS_REPO:-Hafij-BGE/craft-apps}"
export GH_TOKEN="${GH_TOKEN:-$(gh auth token -u Hafij-BGE)}"
[ "$(git branch --show-current)" = main ] || { echo "Run this on main."; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "Commit or stash your changes first."; exit 1; }
grep -Eq "^## $v( |\$)" CHANGELOG.md || { echo "Add a CHANGELOG.md entry for $v first."; exit 1; }
echo "$v" > VERSION
git add VERSION
git -c user.name=Hafij-BGE -c user.email=mdhafijur.rahman@ogr.deu.edu.tr commit -qm "Version $v"
git tag "v$v"
cred='credential.helper=!f() { echo username=Hafij-BGE; echo "password=$GH_TOKEN"; }; f'
git -c credential.helper= -c "$cred" push origin main "v$v"
echo "Pushed v$v. GitHub builds the Linux and Windows files and writes the notes: https://github.com/$REPO/actions"

#!/bin/bash
# Points packaging/homebrew/lyn.rb at a release (its version and the sha256 of its zip)
# and, with --publish, copies it into the theill/homebrew-lyn tap and pushes it.
# Usage: scripts/cask.sh 0.4.0 [dist/Lyn-macOS.zip] [--publish]
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:?version, such as 0.4.0}
zip=${2:-dist/Lyn-macOS.zip}
[[ "$zip" == --publish ]] && zip=dist/Lyn-macOS.zip
sum=$(shasum -a 256 "$zip" | cut -d' ' -f1)
sed -i '' -e "s/^  version \".*\"/  version \"$version\"/" -e "s/^  sha256 \".*\"/  sha256 \"$sum\"/" packaging/homebrew/lyn.rb
echo "lyn.rb: $version, $sum"
if [[ " $* " == *" --publish "* ]]; then
  tap=$(mktemp -d)
  trap 'rm -rf "$tap"' EXIT
  git clone -q https://github.com/theill/homebrew-lyn.git "$tap"
  cp packaging/homebrew/lyn.rb "$tap/Casks/lyn.rb"
  git -C "$tap" add Casks/lyn.rb
  if git -C "$tap" diff --cached --quiet; then echo "tap already at $version"; exit 0; fi
  git -C "$tap" commit -qm "Lyn $version"
  git -C "$tap" push -q origin HEAD
  echo "tap: theill/homebrew-lyn updated to $version"
fi

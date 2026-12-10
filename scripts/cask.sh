#!/bin/bash
# Points packaging/homebrew/lyn.rb at a release: its version and the sha256 of its zip.
# Usage: scripts/cask.sh 0.4.0 dist/Lyn-macOS.zip
set -euo pipefail
cd "$(dirname "$0")/.."
version=${1:?version, such as 0.4.0}
zip=${2:-dist/Lyn-macOS.zip}
sum=$(shasum -a 256 "$zip" | cut -d' ' -f1)
sed -i '' -e "s/^  version \".*\"/  version \"$version\"/" -e "s/^  sha256 \".*\"/  sha256 \"$sum\"/" packaging/homebrew/lyn.rb
echo "lyn.rb: $version, $sum"

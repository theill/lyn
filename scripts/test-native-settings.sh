#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
LYN_TEST_DIR=$(mktemp -d)
trap 'rm -rf "$LYN_TEST_DIR"' EXIT
xcrun swiftc -swift-version 5 -Onone native/Settings.swift native/CommandPalette.swift native/TabEditor.swift native/OutputViewer.swift native/Menu.swift native/ProgramIcons.swift native/tests/main.swift -o "$LYN_TEST_DIR/settings-tests"
"$LYN_TEST_DIR/settings-tests"

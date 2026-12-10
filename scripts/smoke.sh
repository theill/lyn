#!/bin/bash
# Starts a release build of Lyn in a throwaway home, drives it with a LYN_DRIVE script
# (split, move focus, switch tabs, type a command) and checks that every screenshot
# was taken. Needs a logged-in macOS session with a window server, as CI runners have.
set -euo pipefail
cd "$(dirname "$0")/.."
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/home"
cat > "$WORK/script.txt" <<SCRIPT
wait 2500
shot $WORK/1-start.png
key cmd+d
wait 600
shot $WORK/2-split.png
key cmd+alt+left
wait 400
key cmd+t
wait 600
text echo lyn-smoke
key return
wait 800
shot $WORK/3-typed.png
quit
SCRIPT
cargo build --release --bin lyn --bin lyn-host --locked
HOME="$WORK/home" LYN_DRIVE="$WORK/script.txt" ./target/release/lyn 2>"$WORK/log" &
PID=$!
for _ in $(seq 1 60); do
  kill -0 "$PID" 2>/dev/null || break
  sleep 1
done
kill "$PID" 2>/dev/null || true
cat "$WORK/log"
for shot in 1-start 2-split 3-typed; do
  if [[ ! -s "$WORK/$shot.png" ]]; then
    echo "smoke: $shot.png was not taken" >&2
    exit 1
  fi
done
echo "smoke: all screenshots taken"

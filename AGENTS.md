# Lyn — Agent Guidelines

## Build Version Number
- Whenever making a larger or user-visible change to the app, increment `CFBundleVersion` in `scripts/bundle.sh` by 1 (leave `CFBundleShortVersionString` and `Cargo.toml`'s `version` unchanged unless cutting a release).
- Settings (`native/Settings.swift`) displays both `CFBundleShortVersionString` and `CFBundleVersion` as `Lyn <version> (<build>)` so the running build can always be verified in-app.

## Build & Restart After App Changes
- After any code or UI change to Lyn, run `cargo test`, build the signed app bundle without notarization, atomically install it into `/Applications/Lyn.app`, and restart `Lyn` while leaving `lyn-host` running so open shells survive:

```bash
LYN_NOTARIZE=0 ./scripts/bundle.sh
rm -rf /Applications/Lyn.app.new /Applications/Lyn.app.old
ditto dist/Lyn.app /Applications/Lyn.app.new
mv /Applications/Lyn.app /Applications/Lyn.app.old
mv /Applications/Lyn.app.new /Applications/Lyn.app
rm -rf /Applications/Lyn.app.old
PID=$(pgrep -x Lyn || true)
if [[ -n "$PID" ]]; then
  kill -TERM $PID
  for _ in $(seq 1 25); do
    kill -0 $PID 2>/dev/null || break
    sleep 0.1
  done
fi
open /Applications/Lyn.app
```

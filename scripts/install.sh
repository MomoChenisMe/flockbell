#!/bin/sh
# Puts the app that `npm run build` made in /Applications, and opens it.
set -eu
cd "$(dirname "$0")/.."
from=src-tauri/target/release/bundle/macos/flockbell.app
to=/Applications/flockbell.app
[ -d "$from" ] || { echo "Build it first: npm run build" >&2; exit 1; }
if pgrep -x flockbell >/dev/null; then
	osascript -e 'quit app "flockbell"' || true
	sleep 1
fi
rm -rf "$to"
cp -R "$from" "$to"
open "$to"
echo "Installed $to"

#!/bin/sh
# Installs the newest flockbell, or updates to it:
#   curl -fsSL https://raw.githubusercontent.com/MomoChenisMe/flockbell/main/install.sh | sh
# Takes the app from the newest GitHub release, checks it against its checksum, puts it in /Applications (in
# ~/Applications when that is not yours to write) and opens it.
set -eu

main() {
	[ "$(uname -s)" = Darwin ] || fail "flockbell is for macOS."
	[ "$(sw_vers -productVersion | cut -d. -f1)" -ge 13 ] || fail "flockbell needs macOS 13 or later."
	from=https://github.com/MomoChenisMe/flockbell/releases/latest/download
	work=$(mktemp -d)
	trap 'rm -rf "$work"' EXIT
	cd "$work"

	echo "Downloading flockbell..."
	curl -fsSL -O "$from/flockbell-macos.zip" -O "$from/flockbell-macos.zip.sha256" || fail "The download did not work."
	shasum -a 256 -c flockbell-macos.zip.sha256 >/dev/null 2>&1 || fail "The download is not what was released."
	ditto -x -k flockbell-macos.zip .

	into=/Applications
	[ -w "$into" ] || { into="$HOME/Applications"; mkdir -p "$into"; }
	if pgrep -x flockbell >/dev/null; then
		osascript -e 'quit app "flockbell"' >/dev/null 2>&1 || true
		sleep 1
	fi
	rm -rf "$into/flockbell.app"
	mv flockbell.app "$into/"
	[ -n "${FLOCKBELL_NO_OPEN:-}" ] || open "$into/flockbell.app"

	echo "Installed flockbell $(defaults read "$into/flockbell.app/Contents/Info" CFBundleShortVersionString) in $into"
	command -v hc >/dev/null || echo "It shows the agents of herdr-core, which is not here yet: https://github.com/herdrdev/herdr-core"
}

fail() {
	echo "$1" >&2
	exit 1
}

main

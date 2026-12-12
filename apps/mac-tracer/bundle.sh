#!/bin/sh
set -eu
cd "$(dirname "$0")"
swift build "$@"
bin=$(swift build "$@" --show-bin-path)
app="$PWD/.build/Anteroom.app"
mkdir -p "$app/Contents/MacOS"
cp Info.plist "$app/Contents/"
cp "$bin/Anteroom" "$app/Contents/MacOS/"
codesign --force --sign - "$app"
echo "$app"

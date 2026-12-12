#!/bin/sh
# Start a native owner and keep it alive for the lifetime of this app instance.
set -eu
umask 077
cd "$(dirname "$0")/../.."
if [ "$#" -lt 1 ]; then
    echo 'Usage: apps/mac-tracer/run.sh /absolute/core-dir [--agents roster.json] [--axi /absolute/read-guard]' >&2
    exit 2
fi
dir=$1
shift
case "$dir" in /*) ;; *) echo 'Use an absolute core directory.' >&2; exit 2 ;; esac
app=apps/mac-tracer/.build/Anteroom.app
[ -d "$app" ] || apps/mac-tracer/bundle.sh
reader="$PWD/scripts/app-live-guard.sh"
for arg in "$@"; do
    if [ "$arg" = --axi ]; then reader=; fi
done
if [ -n "$reader" ]; then set -- --axi "$reader" "$@"; fi
target/debug/anteroom-core screens --dir "$dir" --allow-actions "$@" &
owner=$!
trap 'kill "$owner" 2>/dev/null || true; wait "$owner" 2>/dev/null || true' EXIT
trap 'exit 1' HUP INT TERM
until target/debug/anteroom --dir "$dir" ready "$owner" >/dev/null 2>&1; do
    kill -0 "$owner" || exit 1
    sleep 0.2
done
open -W -n "$app" --args "$dir"

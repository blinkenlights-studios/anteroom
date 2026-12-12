#!/bin/sh
# Run after building the desktop binaries in the repository's development shell.
set -eu
umask 077
usage() {
    echo 'Usage: scripts/live-mac.sh --axi /absolute/guard [--hermes PORT [--hermes-cookie-file PATH]] [--seconds N] [--hermes-sessions | --allow-sends [--send-hermes ID | --agents /absolute/roster.json]]' >&2
    exit 2
}
axi=
port=
jar=
action=
session=
agents=
seconds=15
mode=--read-only
while [ "$#" -gt 0 ]; do
    case $1 in
        --axi) [ "$#" -ge 2 ] || usage; axi=$2; shift 2 ;;
        --hermes) [ "$#" -ge 2 ] || usage; port=$2; shift 2 ;;
        --hermes-cookie-file)
            [ "$#" -ge 2 ] && [ -n "$2" ] && [ -z "$jar" ] || usage
            case $2 in /*) jar=$2 ;; *) jar=$PWD/$2 ;; esac
            shift 2 ;;
        --hermes-sessions) [ -z "$action" ] || usage; action=$1; shift ;;
        --send-hermes)
            [ "$#" -ge 2 ] && [ -n "$2" ] && [ -z "$action" ] || usage
            action=$1; session=$2; shift 2 ;;
        --seconds) [ "$#" -ge 2 ] || usage; seconds=$2; shift 2 ;;
        --allow-sends) mode=--allow-sends; shift ;;
        --agents) [ "$#" -ge 2 ] || usage; agents=$2; shift 2 ;;
        *) usage ;;
    esac
done
case $axi in /*) [ -x "$axi" ] || usage ;; *) usage ;; esac
case $seconds in ''|*[!0-9]*) usage ;; esac
[ "$seconds" -gt 0 ] || usage
[ -z "$jar" ] || [ -n "$port" ] || usage
case $port in *[!0-9]*) usage ;; esac
if [ -n "$action" ]; then
    [ -n "$port" ] && [ -z "$agents" ] || usage
    [ "$action" != --send-hermes ] || [ "$mode" = --allow-sends ] || usage
fi
if [ -n "$agents" ]; then
    [ "$mode" = --allow-sends ] || usage
    case $agents in /*) [ -f "$agents" ] || usage ;; *) usage ;; esac
fi
cd "$(dirname "$0")/.."
bin=${CARGO_TARGET_DIR:-target}/debug
if [ ! -x "$bin/anteroom-core" ] || [ ! -x "$bin/anteroom" ]; then
    echo 'Build first with cargo build --locked -p anteroom-tracer --bins' >&2
    exit 1
fi
dir=$(mktemp -d /tmp/anteroom.XXXXXX)
pid=
cleanup() {
    if [ -n "$pid" ]; then
        kill "$pid" 2>/dev/null || :
        wait "$pid" 2>/dev/null || :
    fi
    rm -rf "$dir"
}
trap cleanup 0
trap 'exit 1' HUP INT TERM
set -- screens --dir "$dir" --axi "$axi" "$mode"
if [ -n "$port" ]; then set -- "$@" --hermes "$port"; fi
if [ -n "$jar" ]; then set -- "$@" --hermes-cookie-file "$jar"; fi
if [ -n "$agents" ]; then set -- "$@" --agents "$agents"; fi
if [ -n "$action" ]; then
    set -- "$@" "$action"
    if [ -n "$session" ]; then set -- "$@" "$session"; fi
    "$bin/anteroom-core" "$@"
    exit 0
fi
"$bin/anteroom-core" "$@" &
pid=$!
client() { "$bin/anteroom" --dir "$dir" "$@"; }
attempt=0
until client ready "$pid" >/dev/null; do
    kill -0 "$pid" 2>/dev/null || exit 1
    attempt=$((attempt + 1))
    [ "$attempt" -lt 900 ] || { echo 'Owner readiness timed out' >&2; exit 1; }
    sleep 0.1
done
echo "Owner ready ($mode)"
if [ "$mode" = --allow-sends ]; then echo "Private owner directory $dir"; fi
sample() {
    client watch
    client sources
    # Do not print card IDs, titles, commands or watch summaries.
    client list | node -e '
        const {items} = JSON.parse(require("node:fs").readFileSync(0,"utf8"));
        const count = k => items.filter(i => i.kind === k).length;
        console.log(JSON.stringify({asks:count("ask"),notes:count("note")}));
    '
}
sample
sleep "$seconds"
sample

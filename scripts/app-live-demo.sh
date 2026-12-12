#!/bin/sh
set -eu
umask 077
cd "$(dirname "$0")/.."
case ${1-} in
  '') app=scripts/app-live.mjs ;;
  --proof) app=scripts/app-live-proof.mjs ;;
  *) echo 'Usage: sh scripts/app-live-demo.sh [--proof]' >&2; exit 2 ;;
esac
cargo build --locked --offline -p anteroom-tracer --bins
bin=${CARGO_TARGET_DIR:-target}/debug
fixtures=crates/anteroom-tracer/tests/fixtures
dir=$(mktemp -d /tmp/anteroom.XXXXXX)
cleanup() {
    if [ -n "${bridge-}" ]; then kill "$bridge" 2>/dev/null || :; fi
    if [ -n "${owner-}" ]; then kill "$owner" 2>/dev/null || :; wait "$owner" || :; fi
    rm -rf "$dir"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
cp "$fixtures/work-axi.cjs" "$dir/axi"
cp "$fixtures/work.json" "$dir/work.json"
chmod 700 "$dir/axi"
node - "$fixtures/agents.json" > "$dir/roster.json" <<'JS'
const roster = JSON.parse(require('node:fs').readFileSync(process.argv[2]));
roster.goals.winter = {...roster.goals.atlas, until:'2020-01-01T00:00:00Z'};
console.log(JSON.stringify(roster));
JS
"$bin/anteroom-core" screens --dir "$dir" --agents "$dir/roster.json" --axi "$dir/axi" &
owner=$!
cli() { "$bin/anteroom" --dir "$dir" "$@"; }
until cli ready "$owner" >/dev/null; do kill -0 "$owner"; sleep 0.1; done
agent() { cli agent --binding "$dir/bindings/$1" "$2" "$3" >/dev/null; }

agent crew send_message '{"goalId":"atlas","id":"trail","to":{"agent":"reviewer"},"kind":"request","urgency":"normal","expiresAt":"2030-01-01T00:00:00Z","body":"Which trail is shorter?"}'
agent reviewer read_thread '{"goalId":"atlas"}'
agent reviewer send_message '{"goalId":"atlas","id":"finding","to":{"agent":"crew"},"replyTo":"trail","kind":"finding","urgency":"normal","expiresAt":"2030-01-01T00:00:00Z","body":"The north trail is two miles shorter."}'
agent crew read_thread '{"goalId":"atlas"}'
agent mate send_message '{"goalId":"atlas","id":"bridge","to":{"agent":"crew"},"kind":"commission","urgency":"normal","expiresAt":"2030-01-01T00:00:00Z","body":"Check the footbridge before we set out."}'
agent crew ask_president '{"goalId":"atlas","id":"choose","expiresAt":"2030-01-01T00:00:00Z","body":"Which trail should we take?"}'

node "$app" "$dir" &
bridge=$!
wait "$bridge"

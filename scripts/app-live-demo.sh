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
cp "$fixtures/axi.cjs" "$dir/axi"
chmod 700 "$dir/axi"
echo '{"count":"2 of 2","cards":[{"id":"map"},{"id":"weather"}]}' > "$dir/list"
cat > "$dir/map.json" <<'JSON'
{"id":"map","version":"edition/1","kind":"decision","title":"Share the route map?","body":"Send the marked trail map to the walking group.","actions":[{"id":"share","label":"Share map"},{"id":"hold","label":"Hold off"}],"questions":[]}
JSON
cat > "$dir/weather.json" <<'JSON'
{"id":"weather","kind":"note","title":"The morning forecast is clear.","body":"Light rain is expected after sunset. The trail remains open.","actions":[],"questions":[]}
JSON
echo '{"key":"T-1","status":"active","lane":"working"}' > "$dir/task"
"$bin/anteroom-core" screens --dir "$dir" --agents "$fixtures/agents.json" --axi "$dir/axi" --allow-sends &
owner=$!
cli() { "$bin/anteroom" --dir "$dir" "$@"; }
until cli ready "$owner" >/dev/null; do kill -0 "$owner"; sleep 0.1; done
agent() { cli agent --binding "$dir/bindings/$1" "$2" "$3" >/dev/null; }

agent crew send_message '{"goalId":"atlas","id":"trail","to":{"agent":"reviewer"},"kind":"request","urgency":"normal","expiresAt":"2030-01-01T00:00:00Z","body":"Which trail is shorter?"}'
agent reviewer read_thread '{"goalId":"atlas"}'
agent reviewer send_message '{"goalId":"atlas","id":"finding","to":{"agent":"crew"},"replyTo":"trail","kind":"finding","urgency":"normal","expiresAt":"2030-01-01T00:00:00Z","body":"The north trail is two miles shorter."}'
agent crew read_thread '{"goalId":"atlas"}'
echo '{"key":"T-1","status":"active","lane":"paused"}' > "$dir/task"
agent mate send_message '{"goalId":"atlas","id":"bridge","to":{"agent":"crew"},"kind":"commission","urgency":"normal","expiresAt":"2030-01-01T00:00:00Z","body":"Check the footbridge before we set out."}'
agent crew ask_president '{"goalId":"atlas","id":"choose","expiresAt":"2030-01-01T00:00:00Z","body":"Which trail should we take?"}'

node "$app" "$dir" &
bridge=$!
wait "$bridge"

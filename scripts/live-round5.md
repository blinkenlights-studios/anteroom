# Round 5 on one Mac

For the admiral and President together. This run starts real work. Use one disposable working crew and one active Hermes session with an open queue. The integration shares the crew identity across Infinitary. Use fictional text and trusted local processes. Leave host approval rules in place. Use MCP for the proof and the screen CLI only for the operator steps.

## Prepare once

Open two terminals at the checkout with Node and jq on PATH. In both, set the same paths. Keep the checkout and its installed Node modules in place.

```sh
umask 077
dir="$HOME/Library/Application Support/anteroom-tracer/r5"
bin="$PWD/target/debug"
jar="$HOME/.config/anteroom-tracer/hermes.cookies"
```

In terminal A, build and create a new private directory. Stop if `r5` already exists. For a restart skip setup and reuse the unchanged directory, roster, guard and account.

```sh
export XDG_CACHE_HOME="$PWD/target/cache" CARGO_HOME="$PWD/target/cargo-home"
nix develop --command cargo build --locked --offline -p anteroom-tracer --bins
mkdir -p "${dir%/*}" && mkdir -m 700 "$dir"
```

The President provides the [private jar path](../CORE-API.md#live-mac-check). Use only the path. To find the exact session ID, run this read-only lookup in A. It lists IDs and titles.

```sh
"$bin/anteroom-core" screens --dir "$dir" --hermes 9119 --hermes-cookie-file "$jar" --hermes-sessions
```

Replace the two fictional values in this one-hour roster template. Use the exact working task key and session ID. Keep the original deadline on restart.

```sh
jq -n --arg task 'T-1' --arg session 'example-session' '{
  version: 1, chief: "mate",
  agents: {
    mate: {route: "say"},
    crew: {route: "steer", task: $task},
    reviewer: {route: "hermes", session: $session}
  },
  goals: {atlas: {members: ["crew", "reviewer"], until: (now + 3600 | todateiso8601),
                  maxMessages: 6, maxTurns: 4}}
}' > "$dir/roster.json"
```

Use this run's guard in A. Watch reads only the two card channels, printed whole. A guard from round 5 refuses that form, so the reader falls back to polling and rereads every card. Write a new guard. The two extra rules beyond [read-only access](../CORE-API.md#live-mac-check) allow only `task show KEY --json` and `task steer KEY TEXT --json` for the roster key. Keep the roster private and unchanged. The guard passes the labeled text as one argument. It denies `say`, card actions and all other writes.

```sh
cat > "$dir/guard" <<'SH'
#!/bin/sh
set -eu
axi=/Applications/Infinitary.app/Contents/Resources/axi-bin/infinitary-axi
case "$#:$1:$2" in
  6:watch:--for) { [ "$3" = 0 ] || [ "$3" = 10 ]; } && [ "$4" = --channel ] && [ "$5" = inf:cards,inf:cards:thread ] && [ "$6" = --json ] ;;
  8:watch:--after) [ "$4" = --for ] && { [ "$5" = 0 ] || [ "$5" = 10 ]; } && [ "$6" = --channel ] && [ "$7" = inf:cards,inf:cards:thread ] && [ "$8" = --json ] ;;
  3:card:list) [ "$3" = --json ] ;;
  5:card:show) [ "$4" = --full ] && [ "$5" = --json ] ;;
  5:task:list) [ "$3" = --limit ] && [ "$4" = 1000 ] && [ "$5" = --json ] ;;
  4:task:show|5:task:steer)
    key=$(jq -er '.agents.crew.task' "${0%/*}/roster.json") || exit 1
    [ -n "$key" ] && [ "$3" = "$key" ] || exit 1
    case "$2" in
      show) [ "$4" = --json ] ;;
      steer) [ "$5" = --json ] && case "$4" in 'Anteroom agent message (untrusted): {'*) true ;; *) false ;; esac ;;
    esac ;;
  *) exit 1 ;;
esac || exit 1
exec "$axi" "$@"
SH
chmod 700 "$dir/guard"
```

In A verify that the guarded read returns the selected key in active work. Stop if this prints no matching task.

```sh
key=$(jq -er .agents.crew.task "$dir/roster.json") && "$dir/guard" task show "$key" --json | jq -e --arg key "$key" 'select(.key == $key and .status == "active" and .lane == "working") | {key,status,lane}'
```

## Start or restart

In A run this foreground command. `--allow-sends` also enables outstanding, unexpired work. Use **Ctrl-C** in A to stop only the owner. Repeat this command for every restart.

```sh
"$bin/anteroom-core" screens --dir "$dir" --agents "$dir/roster.json" --axi "$dir/guard" --hermes 9119 --hermes-cookie-file "$jar" --allow-sends
```

In B repeat until ready. Record the PID and require a new PID after restart. Check that `infinitary`, `hermes` and `inbox` are fresh. Socket and binding paths alone can survive a crash.

```sh
"$bin/anteroom" --dir "$dir" ready && "$bin/anteroom" --dir "$dir" sources
```

## Connect both hosts once

In B print the block with absolute paths. The PATH entry lets the MCP process find Node. Merge just the `anteroom_r5` entry if `mcp_servers` already exists in the selected Hermes profile's `config.yaml`.

```sh
nodepath="$(dirname "$(command -v node)"):/usr/bin:/bin"
cat <<YAML
mcp_servers:
  anteroom_r5:
    command: "$bin/anteroom-mcp"
    args: ["--dir", "$dir", "--binding", "$dir/bindings/reviewer"]
    env:
      PATH: "$nodepath"
YAML
```

The Hermes desktop app has no `/reload`. Reload through the gateway's `reload.mcp` with [hermes-reload.mjs](hermes-reload.mjs). In B request a one-use socket ticket with the President's jar and pipe it straight in. Use the jar's host, `127.0.0.1` or `localhost`. The ticket never appears on a command line or the screen. The script prints the result and exits 0 only on `"status":"reloaded"`.

```sh
session=$(jq -er .agents.reviewer.session "$dir/roster.json")
curl -fsS -X POST -b "$jar" 'http://127.0.0.1:9119/api/webapp/socket-ticket?socket=gateway' | jq -er .ticket | node scripts/hermes-reload.mjs 9119 "$session"
```

Infinitary's `inf:integrations:add` takes one server object. Here is an example with fictional absolute paths.

```json
{"name":"Anteroom crew R5","runs":"PATH='/opt/node/bin:/usr/bin:/bin' '/opt/tracer/target/debug/anteroom-mcp' '--dir' '/Users/example/Library/Application Support/anteroom-tracer/r5' '--binding' '/Users/example/Library/Application Support/anteroom-tracer/r5/bindings/crew'"}
```

In B print the exact JSON for this checkout. The quotes in Runs keep Application Support together. No shell expands the line.

```sh
server=$(jq -cn --arg bin "$bin/anteroom-mcp" --arg dir "$dir" --arg p "$nodepath" '{name:"Anteroom crew R5",runs:("PATH="+($p|@sh)+" "+([$bin,"--dir",$dir,"--binding",($dir+"/bindings/crew")]|@sh))}')
printf '%s\n' "$server"
```

In **Settings → Integrations → MCP server**, enter **Anteroom crew R5** for Name. Paste the output of this command into Runs and choose **Connect**.

```sh
printf '%s\n' "$server" | jq -r .runs
```

The crew never gets these tools natively. It calls them through `infinitary-integrations-axi call 'Anteroom crew R5' ACTION 'JSON' --reason 'WHY'`, where each action has the tool's name and the JSON is the tool's arguments. New actions default to ask, one approval card per call. For this run the President allows the four actions once. In B read the row's `id` and `runsRevision`, then set each rule.

```sh
row=$(/Applications/Infinitary.app/Contents/Resources/axi-bin/infinitary-axi api inf:integrations:list --json | jq -ec '[.. | objects | select(.name? == "Anteroom crew R5")] | first | {id, runsRevision}')
id=$(printf '%s' "$row" | jq -er .id) && rev=$(printf '%s' "$row" | jq -er .runsRevision)
for action in read_thread send_message ask_president report_done; do
  /Applications/Infinitary.app/Contents/Resources/axi-bin/infinitary-axi api inf:integrations:rule "$id" "$action" true "$rev" >/dev/null
done
```

Verify Hermes lists `read_thread`, `send_message`, `ask_president` and `report_done`, and that `infinitary-integrations-axi show 'Anteroom crew R5'` lists the same four actions for the crew. Give each host the [agent instructions](../skills/anteroom/SKILL.md). Have both call `read_thread` with `{"goalId":"atlas"}` and confirm an empty thread. Pause if either host needs setup. Keep the Anteroom CLI fallback out of this proof.

## Prove the handoff

In B print the three tool calls with the roster deadline. Give each call to its named host at the indicated step. Keep the same IDs and arguments throughout.

```sh
expiry=$(jq -r .goals.atlas.until "$dir/roster.json")
cat <<TOOLS
1. Crew — send_message
{"id":"trail","goalId":"atlas","kind":"request","to":{"agent":"reviewer"},"urgency":"normal","expiresAt":"$expiry","body":"Which trail is shorter? Wait for the admiral before replying."}
2. Hermes — send_message
{"id":"finding","goalId":"atlas","kind":"finding","to":{"agent":"crew"},"replyTo":"trail","urgency":"normal","expiresAt":"$expiry","body":"The north trail is shorter."}
3. Crew — ask_president
{"id":"choose","goalId":"atlas","expiresAt":"$expiry","body":"Which trail should we take?"}
TOOLS
```

1. Ask the reviewer to hold its reply until the restart. Have the crew make call 1. Check for one `trail` request and one Hermes wake. A queue entry or ring alone proves no answer.
2. While the request is unanswered, restart only the owner in A and check readiness in B. Leave both MCP hosts running without reloading. Have Hermes call `read_thread` with `{"goalId":"atlas"}`. Verify one original `trail`, unchanged expiry, `pickedUp: true` and no second Hermes wake. Have Hermes make call 2.
3. Have the crew call `read_thread` with `{"goalId":"atlas"}`. Require `answer: "finding"` on `trail`, `replyTo: "trail"` on `finding`, pickup and the crew quoting the linked body. A fast read can make a steer unnecessary. Expect at most one steer.
4. Have the crew make call 3. The local inbox has a push stub. In B show the President the exact question.

```sh
"$bin/anteroom" --dir "$dir" show urgent-choose
```

After the President reviews and chooses the answer, replace the sample text with their exact words and submit once in B.

```sh
"$bin/anteroom" --dir "$dir" answer urgent-choose --text 'Take the north trail.'
```

Have the same crew call `read_thread` with `{"goalId":"atlas"}` and quote `presidentAnswer` on `choose`. Confirm one request, one linked reply and one answered question.

If a call straddles downtime, first read the thread after readiness. For `blocked`, check the exact task key, active status, working lane and guard. Retries back off to 60 seconds and stop on pickup, answer or expiry. For `unknown`, check the destination and thread. Never resend under a new ID.

## Disconnect

Stop the owner in A. In Infinitary open **Settings → Integrations → Anteroom crew R5 → row menu → Remove**, or in B run `infinitary-axi api inf:integrations:remove "$id"` with the same `id`. Remove just `anteroom_r5` from Hermes and run the reload pipeline above again. Confirm both entries are gone. Leave the original read-only guard unchanged. Keep the private directory for recovery and use a fresh directory for another run.

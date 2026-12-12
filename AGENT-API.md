# Local agent handoff

Build the binaries as in [CORE-API.md](CORE-API.md). Use disposable data. Run the fake integration with `sh scripts/agents-demo.sh`. The [goal roster example](crates/anteroom-tracer/tests/fixtures/agents.json) is an operator file. Copy it and replace fictional IDs, the task key, the exact Hermes session and the deadline before real use. The chief is common to every new goal. Each listed member can message other members, commission work and see the full thread.

## Owner

For the two-host check on macOS, follow the [round 5 live kit](scripts/live-round5.md).

```sh
dir=$(mktemp -d /tmp/anteroom.XXXXXX)
anteroom-core screens --dir "$dir" --agents crates/anteroom-tracer/tests/fixtures/agents.json &
pid=$!
until anteroom --dir "$dir" ready "$pid" >/dev/null; do kill -0 "$pid" || exit 1; sleep 0.1; done
anteroom --dir "$dir" agent --binding "$dir/bindings/crew" read_thread '{"goalId":"atlas"}'
```

Add `--axi /absolute/path/to/infinitary-axi` and/or `--hermes PORT` at launch to read providers. Explicit `--allow-sends` enables external agent wakes including previously recorded unexpired messages. Without it, local posts, pickup, human inbox asks and human replies still work. A screen's provider decisions have their own channel. Use a fresh directory when changing account, port or executable.

For observation only, add `--read-only` to a roster launch. The screen can inspect prior work, but the owner publishes no bindings, starts no agent listener and refuses decisions.

The owner retires old bindings when it takes the writer lock. It publishes fresh mode-0600 files only after the read, decision and agent listeners answer frames. Each stdio instance reopens its configured binding on each call and uses one authenticated frame on `agent.sock`. Agent IPC cannot reach screen methods. Keep bindings, database, logs and screen sockets out of agent workspaces.

Restart the owner with the same directory, sources and roster. Leave both hosts and their MCP processes running. Wait for the new PID to pass `ready`. A call during downtime can fail. Read the thread after recovery and reuse the original ID and arguments if needed. The owner retains the thread, budgets, deadlines and launch evidence.

**Trust boundary.** Bindings protect the protocol. A process with the owner's filesystem access can read the other bindings and reach the decision listener. Use the prototype only with trusted local processes. A shared Infinitary integration represents one principal. Give it only goals and tools that all its crews may share. Any crew can acknowledge pickup for that identity.

## Infinitary

In Settings → Integrations add an MCP server. Paste the name and Runs value into their corresponding fields. Replace the paths with absolute paths to the built binary and owner directory. Keep Node on the launch PATH. No shell expansion takes place. The exact first argument to `inf:integrations:add` is

```json
{"name":"Anteroom crew","runs":"/opt/anteroom/anteroom-mcp --dir /tmp/anteroom-example --binding /tmp/anteroom-example/bindings/crew"}
```

Crews never see these tools natively. They reach them only through `infinitary-integrations-axi call NAME ACTION 'JSON' --reason 'WHY'`. Each tool is an action of the same name, and the JSON object is the tool's arguments. The [skill](skills/anteroom/SKILL.md) shows examples. A new integration's actions default to ask, so each call raises an approval card. For an unattended run the President can allow the four actions. Read the row's `id` and 64-character `runsRevision` from `infinitary-axi api inf:integrations:list --json`, then run once per action

```sh
infinitary-axi api inf:integrations:rule "$id" read_thread true "$runsRevision"
infinitary-axi api inf:integrations:rule "$id" send_message true "$runsRevision"
infinitary-axi api inf:integrations:rule "$id" ask_president true "$runsRevision"
infinitary-axi api inf:integrations:rule "$id" report_done true "$runsRevision"
```

Remove the integration with `infinitary-axi api inf:integrations:remove "$id"`. The channels are `inf:integrations:rule` (`[id, action, allowed, runsRevision?]`) and `inf:integrations:remove` (`[id]`) in `src/shared/channels/signIns.ts`. The call command is in `src/core/axi/integrationCommands.ts`. Tool names become action names in `src/core/integrations/providers/mcp/mcpIntegration.ts` (`actionName`).

Verified against the supplied self-source in `src/core/dispatcher.ts`, `src/shared/channels/signIns.ts`, `src/shared/integrations.ts` (integrationMcpAddSchema), and `src/core/integrations/providers/mcp/runs.ts`. Infinitary can share integrations across tasks. A row cannot attest which crew invoked it. Leave the provider's own action rules in force. Reading a thread records pickup, so the tool advertises that side effect.

## Hermes

Merge the following block into the dedicated profile's config.yaml, following the [v1.0.0 configuration example](https://github.com/NousResearch/hermes-agent/blob/v1.0.0/cli-config.yaml.example). Keep the server instance exclusive to this identity.

```yaml
mcp_servers:
  anteroom:
    command: /opt/anteroom/anteroom-mcp
    args: ["--dir", "/tmp/anteroom-example", "--binding", "/tmp/anteroom-example/bindings/reviewer"]
```

Load [the short skill](skills/anteroom/SKILL.md) as instructions in either host. The server uses the MCP [stdio transport](https://modelcontextprotocol.io/specification/2025-11-25/basic/transports) and [initialization handshake](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle) through 2025-11-25. Use `tools/list` for input schemas. One request per line. The fallback command takes the same tool name and JSON arguments.

## Outcomes

See the [message contract](contracts/agent-message.md). Direct posts are stored before a wake. A disconnected target stays recorded. The owner checks pending work every three seconds. A failed `task show` or a task outside active work gives `delivery: "blocked"`. Check the guard and the exact task. When Hermes admits a wake but the turn then fails, for example on a provider rate limit, the owner reads the admission receipt every three seconds and reports `delivery: "failed"` with a short `routeError` such as `Hermes turn failed (provider/rate_limit)`. Nothing is resent. Fix the provider in Hermes and press Retry there. The recipient's next `read_thread` still records pickup. The owner waits at least 3, 6, 12, 24, 48 and then 60 seconds between preparation attempts, even across restarts. Pickup, a linked answer or either deadline stops retries.

A launch without a matching result stays unknown and will never be replayed. Never change the ID to retry. `report_done` publishes a finding. Only the owner controls membership and budgets. A President question appears as `urgent-<id>` and accepts a reviewed text answer through the screen.

On each `read_thread` poll, find your own original `message.id` and check that entry's `answered` flag. Pickup alone leaves it false. For example, apply this filter to the thread JSON for request `request-1`.

```sh
jq '.messages[] | select(.message.id == "request-1" and .answered == true) | {answerId, answerBody}'
```

The same check works for a President question. Its `answerId` identifies the accepted screen operation and `answerBody` matches `presidentAnswer`. For an agent reply the ID and body come from the linked message.

A linked answer can coexist with `delivery: "queued"`. Delivery preserves the last route receipt. On screen, show the answer first, then pickup, then the route state.

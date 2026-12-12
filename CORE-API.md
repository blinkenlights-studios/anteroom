# Anteroom desktop screen API

This is a local prototype for a Mac bridge or Flutter desktop app. The core owns the store and runs both source adapters. The app reads rows, presents the exact offer and submits explicit human choices. A phone needs a separate authenticated bridge.

## Launch

At the repository root run `npm ci --ignore-scripts`, then `nix develop`. Keep Node on the core's PATH and keep the checkout and installed modules at the build location. SQLite is bundled. Inside the shell run

```sh
cargo build --locked -p anteroom-tracer --bins
export PATH="$PWD/target/debug:$PATH"
dir=$(mktemp -d)
anteroom-core screens --dir "$dir" --fixture &
pid=$!
until anteroom --dir "$dir" ready "$pid" >/dev/null; do kill -0 "$pid" || exit 1; sleep 0.1; done
anteroom --dir "$dir" list
anteroom --dir "$dir" show colour
anteroom --dir "$dir" decide colour blue
anteroom --dir "$dir" answer message --text Hello
anteroom --dir "$dir" answer survey --action blue --pick tags=green
kill "$pid"
```

Send `{"op":"ready"}` on both sockets and require the same launching PID in each result. Socket paths survive crashes. Readiness covers the listeners and, with `--agents`, publication of fresh [agent bindings](AGENT-API.md). Check source freshness separately.

Count only `kind: ask` in Needs you. A `note` has no ask ID. Show its `lastMessage` title and use its key and revision to read `note.detail` or its occurrence with CLI show. Notes have no controls.

Use `items[].askId` for the CLI row. A reviewed single selection also accepts `answer colour --pick blue` on an unanswered sample. CLI results are unwrapped JSON. An error exits nonzero. Use a fresh directory to repeat the sample.

For both adapters start one foreground child with a separate private directory and operator-supplied configuration.

```sh
dir=$(mktemp -d)
anteroom-core screens --dir "$dir" --axi "$absolute_axi_path" --hermes "$gateway_port"
```

- Either adapter can run alone. Reuse the same directory for restart with the same account and sources. Change directories when changing profiles. No source discovery runs. The prototype grants and sample expiry end at the start of 2030. Hermes uses a local deadline of at most 24 hours from first observation and rechecks the live offer.
- Infinitary invokes the configured executable directly. Only complete, open offers with a checked JSON version can act. The adapter records command exit by operation ID. No version means open in source.
- Hermes uses an IPv4 loopback HTTP port. Use a trusted signed-in bridge or add `--hermes-cookie-file PATH` with `--hermes PORT` as described [below](#live-mac-check). The core requests a one-use ticket and subscribes to active sessions without transcripts. It has no sign-in or TLS. Use a local fake for development.
- The directory must be short enough for Unix socket paths, owned by this account and mode `0700`. The prototype trusts every process under that account. Keep it isolated. The database and mailbox contain unencrypted local content. Avoid sensitive input and logging.

## Framing and reads

Open Unix streams at `$dir/read.sock` and `$dir/decision.sock`. Each request and response is a four-byte unsigned big-endian **byte count**, then exactly that many UTF-8 JSON bytes, from 1 through 1,048,576. No delimiter. Buffer partial reads. Send one request at a time per connection. Reconnect after EOF or 60 seconds idle. Invalid framing closes that stream.

Responses have one member, `{"ok":value}` or `{"error":"reason"}`. On the read socket send one object per frame. These examples use a fresh sample directory.

```jsonl
{"op":"snapshot"}
{"op":"refresh","cursor":{"desktop":3}}
{"op":"sources"}
{"op":"detail","key":{"source":"sample","account":"account-1","object":"colour","occurrence":"colour"},"revision":1}
```

- Snapshot and refresh read the local projection and return a full [SnapshotV1](contracts/snapshot.v1.schema.json). Replace the list even when the cursor matches. Poll on foreground and after acting. No unsolicited pushes. Request `sources` for per-source health, e.g. `{"ok":{"sample":"fresh"}}`. An unread or stale source can have zero visible rows. CLI `sources` does the same. Read `{"op":"watch"}` or run CLI `watch` for the latest Infinitary mode, change count, reload flag and task count. No raw watch summaries cross this boundary.
- Infinitary pushes card changes only on `inf:cards` (the whole open list) and `inf:cards:thread` (one card, `cardId` first). The reader watches only those two channels with `--channel`, which prints each push whole and moves the cursor past every other push. A thread push shows that card. A list push shows new cards and those whose version moved. Infinitary issues a new offer, and so a new version, whenever a card's content changes. After a quiet minute the reader confirms the open list and shows only new cards. A push without its payload, an unknown channel, a reload, recovery, polling and a five-minute check reread every card. `watch` reports the running `shows` count. A watch loss switches to one poll per minute. Save the opaque cursor only after success. Hermes listens for approval notifications between reads and resumes from a saved watermark on reconnect. Both readers start before readiness. A failed initial read does not block the other source.
- Use the full item key and revision for detail. It returns `key`, `owner`, `ask` without the private return path, `render`, `offerHash` and `claimed`. Render `ask.title`, `ask.detail` and the offered labels as inert text. For approvals show the entire supplied command. Never preselect `render.recommended`.
- Disable actions on stale or expired rows, claimed asks, failed detail reads and `render.openInSource`. The source can retire an item later. A successful call alone does not close the row.

## Infinitary work

With `--axi`, request `{"op":"work"}` on the read socket or run `anteroom --dir "$dir" work`. The [work contract](contracts/snapshot-and-cursor.md#desktop-work-view) describes project counts, task details, crew lines and cards. Read the cached view even without a roster. Check its `freshness`, each task’s `freshness` and the card source in `sources`. Never use this view for an action.

The native launcher passes `--allow-actions`. The HTML observer uses `--read-only`. These modes conflict. Both sockets report `actions` in `ready`. The native mode looks for `app-actions-guard.sh` beside the configured read executable. Agent wakes still require their own `--allow-sends` switch.

Use the [read-only Mac guard](scripts/app-live-guard.sh). In addition to the card commands and task list below, allow `allowance --json`, `project list --json`, `task show KEY --json` and `task crewmate KEY --json`. A card push, gap or quiet minute refreshes both lists. Unchanged task summaries reuse their details, so a report alone can lag until the task changes.

## Goal reads

When `sources` includes `inbox`, the authorized screen can send these on the read socket.

```jsonl
{"op":"roster"}
{"op":"thread","goalId":"atlas"}
```

- `roster` returns `readOnly`, the current `chief`, `agents` (each with `id` and `source`) and `goals` (each with `goalId`, original `chief`, `members` and `until`). Source identifies the configured provider. Check freshness separately.
- `thread` returns `goalId`, original `chief`, `members` and ordered `messages` as in [agent reads](contracts/agent-message.md#answer-state-on-thread-reads). Each entry has `message`, `delivery` and `pickedUp`. Requests, commissions and escalations also have `answered`, `answerId` and `answerBody`. Show `routeError`, linked `answer` and `message.replyTo` IDs, `askId` and `presidentAnswer` when present. Screen reads never acknowledge pickup. Both operations require a roster. Unknown goals are refused. With `--read-only --agents PATH` the owner serves historical threads without agent ingress, wakes or decisions.

## Decisions and reviewed answers

Send `{"op":"decide","body":"..."}`, `{"op":"reply","body":"..."}` or `{"op":"form","body":"..."}` on the decision socket. **Body is a string.** Encode the inner object once, save those exact bytes with a new operation ID, then JSON-encode the outer object. Keep both until the outcome is known. The following three blocks show inner objects.

For `decide` copy the current key, ask ID, revision and expiry. Choose exactly one offered ID. Hermes supports only `once` and `deny`. An Infinitary action with questions requires a form.

```json
{"version":1,"operationId":"op-colour","caller":{"kind":"screen","deviceId":"local-screen"},
 "channel":"decision","decision":{"scope":"one-shot","choice":"blue"},
 "target":{"key":{"source":"sample","account":"account-1","object":"colour","occurrence":"colour"},
 "askId":"colour","revision":1,"expiresAt":"2030-01-01T00:00:00Z"}}
```

For `reply` hash the draft excluding `hash` and `reviewed` as compact UTF-8 JSON with keys sorted, Unicode unescaped and no whitespace outside strings. Use lowercase SHA-256 hex. Include `choice` before hashing for a typed selection. Edits invalidate review.

```json
{"version":1,"operationId":"op-message","draft":{"version":1,"recipient":"sample","session":"message",
 "question":"Write a note","text":"Hello","askId":"message","occurrence":"message","revision":1,
 "expiresAt":"2030-01-01T00:00:00Z","reviewed":true,
 "hash":"ba11259fd70c9adc802e2cf485d6555b0405a5e4fe175b662299e91aa02220cf"}}
```

For `form` copy `offerHash` from detail and supply one array per `render.questions[].name`. Text takes one string. Checkboxes take distinct option strings or an empty array. CLI equivalents are `--action ID`, repeated `--pick name=value`, `--pick name=` for none and `--text name=value`.

```json
{"version":1,"operationId":"op-survey","action":"blue","answers":{"tags":["green"]},"reviewed":true,
 "offerHash":"915f98aa2858cb39c5a09bc0666cf3e5f01be10dbf00a4c39845de8e3b47fecb",
 "target":{"key":{"source":"sample","account":"account-1","object":"survey","occurrence":"survey"},
 "askId":"survey","revision":1,"expiresAt":"2030-01-01T00:00:00Z"}}
```

## Native messages

After explicit review, send `message` on the decision socket with a JSON string body. For example

```json
{"version":1,"operationId":"msg-hike","reviewed":true,"kind":"say","text":"Check the trail.","task":"RIDGE-14"}
```

Use a unique `msg-` ID. Omit optional task context for a general message. For card context include `card` with the snapshot item's `key` and `revision`. Use `kind: cardReply` with just that context to reply in the card thread. Only `say` accepts `wait: true` for a bounded first mate reply. New task sends words to the first mate. It cannot promise a task key. Card buttons use the existing checked decide and form paths. Agent answers use reply.

Poll `receipt` by ID while the state is `waiting`. A successful command returns level `rung` and optionally `reply`. Never speak a timeout, an error or a card as the answer. The read operation `messages` returns the last 20 local sends in order with ID, timestamp, kind, text, context and receipt. It does not import other clients’ conversations. Read `journal` for up to 50 recent screen operations, newest first. Each entry contains the operation ID, action, source, object, choice or text, and receipt. These reads never send or retry.

## Push-to-talk

Recognition edits the visible draft. The screen owns release. On Mac, release fills the editable draft. Start the three-second undo timer for a first mate message only after explicit review and confirmation. Cancel on undo or edits. Submit the unchanged reply when due. For an action, show its exact effect and require separate confirmation before submitting. The Rust `PushToTalk` helper exercises host state with a supplied monotonic clock. The native host must provide gestures, recognition, scheduling and the final submission.

## Outcomes

- Read `{"op":"receipt","id":"op-colour"}` on the read socket. A receipt can report a terminal `state` or evidence, e.g. `{"ok":{"version":1,"level":"picked up","evidence":"op-colour"}}`. Infinitary command success proves only `rung`. A matching Hermes resolution proves `picked up`.
- For `unknown` or a lost response, look up the original ID. Never create a replacement ID to retry. A byte-identical repeat returns the stored outcome. Changed bytes under the same ID are refused.
- On `already answered`, `expired`, `superseded`, `contested` or `stale`, refresh and preserve typed text for review. On `refused`, check channel, authority and exact offer. For storage or I/O failures keep the last good view and disable sending until recovery.

## Live Mac check

In the pinned shell, build the binaries above and run `sh scripts/live-mac.sh --axi /absolute/path/to/guard`. Add `--hermes PORT` for the local Webapp or a signed-in loopback bridge. The guard must permit `watch [--after CURSOR] --for 0|10 --channel inf:cards,inf:cards:thread --json`, `card list --json`, `card show ID --full --json` and `task list --limit 1000 --json`. Only give it the intended profile. Truncated lists stay stale. The script samples for 15 seconds after readiness by default. Use `--seconds 60` for longer runs. It prints watch statistics, freshness and row counts. It removes its private scratch folder on exit.

The President signs in and provides the **path only** to a dedicated curl/Netscape jar outside the checkout. Nobody else needs to inspect or copy it. Both `anteroom-core screens` and the script accept `--hermes PORT --hermes-cookie-file PATH`. Use a regular file owned by the running user, mode 0600 or 0400, at most 64 KiB. Use the trusted local Webapp port and one host per jar, either IPv4 loopback or localhost. The core checks the opened file on every dial. It sends only unexpired, path-matching HTTP cookies (including HttpOnly) on the ticket POST. Secure cookies are excluded over HTTP. The socket uses the ticket alone. Without a jar a local bridge can supply the login. Failed authentication leaves Hermes stale. Omit both options to run Infinitary alone.

By default the live script sets `--read-only`, which blocks decisions and agent ingress at the core. Only `--allow-sends` permits a separate screen to submit decisions. With that flag, `--agents /absolute/path/to/roster.json` also accepts [agent launches](AGENT-API.md) and enables external wakes. The observation mode itself never submits a message. Keep the command guard in place.

## One Hermes test message

Use the same trusted Webapp port and profile for both commands. In the development shell set `guard` to the absolute read-only Infinitary guard, `port` to the Webapp port and `jar` to the path supplied by the President. List active sessions first. The JSON array contains only IDs and titles.

```sh
sh scripts/live-mac.sh --axi "$guard" --hermes "$port" --hermes-cookie-file "$jar" --hermes-sessions
```

Choose one session where a test turn is appropriate. Replace the fictional ID below with its exact ID. This starts real work and can incur usage. Run once.

```sh
session='example-session'
sh scripts/live-mac.sh --axi "$guard" --hermes "$port" --hermes-cookie-file "$jar" --allow-sends --send-hermes "$session"
```

The owner checks the active list again, resumes only that session and refuses a held queue. A fresh goal allows one message from `test-agent` asking for a brief acknowledgement without tools. These modes open no listeners, load no agent roster and invoke no Infinitary commands.

The send prints the message ID and a receipt. A matching `prompt.receipt` for the same session, profile and admission proves Hermes picked up the turn when the status is `started` or the outcome is `completed` at `terminal`. This evidence is separate from the agent reading an Anteroom thread or answering. The command polls for up to 15 seconds while queued. A queued admission alone reaches only `rung`. The send exits nonzero if pickup is pending or unconfirmed. Check the named session directly if uncertain. Rerunning creates another message.

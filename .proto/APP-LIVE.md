# Anteroom on the local core

On the Mac, use the checkout root with Node 22+ on PATH. For the [round 5 setup](../scripts/live-round5.md) keep the same private directory, roster, jar and account. Use the [read-only guard](../scripts/app-live-guard.sh) below. The old guard lacks the project and crew reads. If this build already owns the directory, skip to B.

In A, stop the old owner first. This starts read-only screens with no agent listener, wakes or decisions.

```sh
npm ci --ignore-scripts
export XDG_CACHE_HOME="$PWD/target/cache" CARGO_HOME="$PWD/target/cargo-home"
nix develop --command cargo build --locked -p anteroom-tracer --bins
dir="$HOME/Library/Application Support/anteroom-tracer/r5"
target/debug/anteroom-core screens --dir "$dir" --read-only --agents "$dir/roster.json" --axi "$PWD/scripts/app-live-guard.sh" --hermes 9119 --hermes-cookie-file "$HOME/.config/anteroom-tracer/hermes.cookies"
```

In B, open the printed URL on this Mac. Keep the link private. Ctrl-C in B stops just the bridge.

```sh
dir="$HOME/Library/Application Support/anteroom-tracer/r5"
target/debug/anteroom --dir "$dir" ready && target/debug/anteroom --dir "$dir" sources && node scripts/app-live.mjs "$dir"
```

- For the fake demo, use the cache export above and run `nix develop --offline --command sh scripts/app-live-demo.sh`. Append `--proof` on Linux for the [Chrome screenshots](live-shots/). Only in this isolated builder, insert `env CHROME_NO_SANDBOX=1 CHROME_LOOPBACK_RELAY=1` before `sh`.
- For Infinitary alone, use a fresh private directory and run `target/debug/anteroom-core screens --dir "$dir" --read-only --axi "$PWD/scripts/app-live-guard.sh"`. Use that same directory in B. No roster or Hermes session is needed.

## Live Mac app test (admiral, 2026-12-12 10:26-10:31)

Core plus bridge from `869aaa8` on the r5 dir, sends on. Real MCP: Infinitary integration "Anteroom crew R6" set to allow, and Hermes `anteroom_r6` loaded with `reload.mcp`. Crew PERS-23, goal `summit`.

- **Passed:**
  - the crew asked Hermes, and Hermes answered in about 10 s with its own tool;
  - the answer was linked and arrived once as a steer;
  - the crew's `ask_president` showed in the app Inbox;
  - the President answered in the app, and the crew quoted the answer exactly.
- **Finding: the crew's poll script missed the linked answer.** It tested `replyTo` on the thread wrapper instead of the nested message, and only moved after an admiral steer. Add a flat `answered`/`answerBody` on each request in `read_thread` and say so in SKILL.md.
- **Finding: the answer box keeps a trailing newline.** The answer arrived as "bridge?\n". Trim it, or show the exact bytes in the review step.
- The President first didn't see the question because it hadn't been asked yet. The Inbox could show "waiting for agents" activity in the meantime.
- **Teardown:** PERS-23 stopped, integration removed, Hermes restored and reloaded (removed: anteroom_r6), core restarted without sends so the app stays usable.

## Round 7

- In `read_thread`, find your original `message.id` and check `answered`, `answerId` and `answerBody` on that entry.
- [Review](live-shots/review.png) trims outer whitespace, keeps inner line breaks and rejects blank answers. Confirm sends the displayed text.
- With no asks, the [Inbox](live-shots/waiting.png) shows each active thread awaiting a reply, its latest message, who owes a reply and the delivery state.
- 2026-12-12 Mac: rebuilt at d9d2fdb; read-only core (no sends) and bridge restarted on the r5 data; page loads (HTTP 200), core ready. No live send in round 7.

## Round 8

- [Agents](live-shots/home.png) and [phone](live-shots/phone.png) read the [work view](../CORE-API.md#infinitary-work). Expand a project, select a task and follow its crew reports and related cards. The first mate’s latest open card leads the screen. Agent threads sit below projects. Use Show expired to see old goals.
- [Inbox](live-shots/inbox.png) puts decisions and President questions ahead of [notes](live-shots/note.png). Open a card for its body and thread. Card controls are disabled and the bridge refuses provider actions. The launch above also disables local answers. The fictional demo still exercises round 7’s reviewed local reply.
- [Delivery](live-shots/thread.png) shows waiting to deliver, notified, read or waiting on you. A linked reply takes precedence. A fake Hermes run reproduced the old queued label after an answer. The core keeps the original queue receipt separately.
- Both frames poll the local view every three seconds. The owner refreshes lists on card pushes, watch gaps and after a quiet minute. It reuses unchanged tasks. A new crew line alone can lag until the title, lane or activity changes. Missing details are marked stale.
- The lists omit completion and card times. We use the first eight done tasks and the first matching chief card in source order. Backlog counts as queued. Project keys come from task prefixes. Cards link by exact sender. The thread may contain only a reply count.
- New task, pause, Cockpit, Panels and More remain mock. Chief chat, voice and attachments are outside this view. The committed Chrome shots use the [fictional fixture](../crates/anteroom-tracer/tests/fixtures/work.json). Private replay shots stay under `target/`. No live provider was contacted in this round.
- 2026-12-12 14:33 Mac: round 8 live, read-only (`--read-only`, scripts/app-live-guard.sh), on the real Infinitary account. Work view fresh: 12 projects (ANT 8 working/1 waiting/26 queued/80 done), 15 cards. Agents screen shows real tasks, goals, outcomes and crew reports. Seen: "Latest summary" picks the oldest first-mate card, not the newest.

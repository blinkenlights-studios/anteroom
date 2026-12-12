# Round 4 on the local core

On the Mac, use the checkout root with Node 22+ on PATH. For the [round 5 setup](../scripts/live-round5.md) keep the same private directory, guard, roster, jar and account. If this build already owns the directory, skip to B.

In A, stop the old owner first. This starts live readers and allows screen decisions. External agent wakes stay off.

```sh
npm ci --ignore-scripts
export XDG_CACHE_HOME="$PWD/target/cache" CARGO_HOME="$PWD/target/cargo-home"
nix develop --command cargo build --locked -p anteroom-tracer --bins
dir="$HOME/Library/Application Support/anteroom-tracer/r5"
target/debug/anteroom-core screens --dir "$dir" --agents "$dir/roster.json" --axi "$dir/guard" --hermes 9119 --hermes-cookie-file "$HOME/.config/anteroom-tracer/hermes.cookies"
```

In B, open the printed URL on this Mac. Keep the link private. Ctrl-C in B stops just the bridge.

```sh
dir="$HOME/Library/Application Support/anteroom-tracer/r5"
target/debug/anteroom --dir "$dir" ready && target/debug/anteroom --dir "$dir" sources && node scripts/app-live.mjs "$dir"
```

- For the fake demo, use the cache export above and run `nix develop --offline --command sh scripts/app-live-demo.sh`. Append `--proof` on Linux for the [Chrome screenshots](live-shots/). Only in this isolated builder, insert `env CHROME_NO_SANDBOX=1 CHROME_LOOPBACK_RELAY=1` before `sh`.
- Agents, goal threads, delivery, linked replies, Inbox Stack/List and separate Notes poll every three seconds. Review the exact text or choice, then press Confirm to send. The round 5 guard denies Infinitary card writes. Forms stay in source.
- Chief chat, attachments, voice, pause, new tasks and other tabs carry **mock** tags. Both device frames share one local screen.
- Gaps found here include missing ask titles in snapshots, no message times or project labels, and no way to see which writes a guard permits. Agent reads acknowledge pickup, so the new screen reads observe without acknowledging.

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

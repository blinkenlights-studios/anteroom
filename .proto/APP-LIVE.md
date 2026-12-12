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

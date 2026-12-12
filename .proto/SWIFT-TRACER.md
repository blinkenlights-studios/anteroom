# Anteroom for Mac · Swift tracer

Use macOS 14 or later with Swift 5.9+, Nix and Node 22+. The SwiftUI app takes one private core directory and connects directly to `read.sock` and `decision.sock`. The Rust core uses Node for schema checks.

## Run with a disposable crew

From the repository root on `tracer/swift-app` with the round 8 core, start a private core and open the signed local bundle. For an existing test core, set `dir` to its absolute path and run just the last two lines.

```sh
npm ci --ignore-scripts
export XDG_CACHE_HOME="$PWD/target/cache" CARGO_HOME="$PWD/target/cargo-home"
nix develop --command cargo build --locked -p anteroom-tracer --bins
dir=$(mktemp -d "$PWD/target/mac.XXXXXX")
fixtures=crates/anteroom-tracer/tests/fixtures
cp "$fixtures/work-axi.cjs" "$dir/axi"
cp "$fixtures/work.json" "$dir/work.json"
chmod 700 "$dir/axi"
target/debug/anteroom-core screens --dir "$dir" --agents "$fixtures/agents.json" --axi "$dir/axi" &
owner=$!
apps/mac-tracer/bundle.sh
open -n apps/mac-tracer/.build/Anteroom.app --args "$dir"
```

Allow notifications and wait for the roster. The app polls every three seconds, even with the window closed. The first read sets the count silently. In the same shell, add a new urgent question.

```sh
target/debug/anteroom --dir "$dir" agent --binding "$dir/bindings/crew" ask_president '{"goalId":"atlas","id":"trail","expiresAt":"2030-01-01T00:00:00Z","body":"Which trail should we take?"}'
```

Click the menu bar count or the notification. In [Inbox](swift-shots/inbox.png), [review](swift-shots/review.png) the trimmed answer and confirm. Check [the reply](swift-shots/answered.png) in [Agents](swift-shots/agents.png). Expired goals are hidden until you select **Show expired**.

[Work](swift-shots/work.png) shows projects, tasks and crew reports. Open the related [card](swift-shots/card.png) to read the thread and options. Cards are read-only and excluded from the menu count. Quit with ⌘Q and stop this test core with `kill "$owner"`.

## Evidence and limits

The Swift build and local signature check passed. The sandbox blocked the Nix daemon and nested SwiftPM sandbox. The build used the offline Nix store, writable module caches and `swift build --disable-sandbox`.

The sandbox also denied Unix listener creation and had no WindowServer session. [Captures](swift-shots/) show offscreen SwiftUI hosting views. A scratch run connected the Swift client to the Rust screen handlers over Unix socket pairs with a fake axi and synthetic agents. It verified passive reads, counts, one alert event per new question, stable selection, blank rejection, an exact multiline reply and receipt recovery without a second submission.

The round 8 fixture returned two projects and three cards. No card actions ran. Launching the bundle against named sockets, menu bar interaction and macOS banner delivery remain unverified. Drafts and pending receipts live in memory.

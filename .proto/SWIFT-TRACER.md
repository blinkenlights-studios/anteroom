# Anteroom for Mac

The [native launcher](../apps/mac-tracer/run.sh) starts the Rust owner with **actions enabled** and opens the signed SwiftUI app. It waits for the same owner on both Unix sockets and stops that owner when you quit with ⌘Q. Closing the window leaves the menu bar and urgent alerts active. The [HTML observer](APP-LIVE.md) uses a separate read-only launch. Use one owner at a time per directory.

## Build

Use macOS 14 or later with Swift 5.9+, Nix and Node 22+. Run from the checkout root. Keep Node on the owner’s PATH for schema checks.

```sh
npm ci --ignore-scripts
export XDG_CACHE_HOME="$PWD/target/cache" CARGO_HOME="$PWD/target/cargo-home"
nix develop --command cargo build --locked -p anteroom-tracer --bins
apps/mac-tracer/bundle.sh
swift test --package-path apps/mac-tracer
```

## Exercise a fictional crew

These commands give both guards a disposable fake executable. Use a short, private directory. Leave this terminal running while you try the app.

```sh
dir=$(mktemp -d "$PWD/target/mac.XXXXXX")
fixtures=crates/anteroom-tracer/tests/fixtures
cp "$fixtures/work-axi.cjs" "$dir/axi"
cp "$fixtures/work.json" "$dir/work.json"
chmod 700 "$dir/axi"
for name in app-live-guard.sh app-actions-guard.sh; do
    sed 's|^axi=.*|axi=$(dirname "$0")/axi|' "scripts/$name" > "$dir/$name"
    chmod 700 "$dir/$name"
done
echo "$dir"
apps/mac-tracer/run.sh "$dir" --axi "$dir/app-live-guard.sh" --agents "$fixtures/agents.json"
```

After the first poll, set `dir` in another terminal to the printed directory. Add an urgent question.

```sh
target/debug/anteroom --dir "$dir" agent --binding "$dir/bindings/crew" ask_president '{"goalId":"atlas","id":"trail","expiresAt":"2030-01-01T00:00:00Z","body":"Which trail should we take?"}'
```

Use the [bell](swift-shots/bell.png), notification or menu count to find the [question](swift-shots/question.png). [Review](swift-shots/review.png) and confirm a reply. The [goal thread](swift-shots/answered.png) shows the linked answer. The fake logs arguments in `$dir/calls`. It acknowledges buttons without removing cards, so a claimed offer can remain visible until the next provider update.

## Native launch for the operator

With the intended Infinitary profile open, use `apps/mac-tracer/run.sh "$dir"` with a **different**, private absolute directory for that profile. The default reader is [app-live-guard.sh](../scripts/app-live-guard.sh). The native owner passes reviewed provider actions to [app-actions-guard.sh](../scripts/app-actions-guard.sh) beside it. Supply `--agents PATH` for a roster. When reusing an owner directory, match its existing sources. This launch does not enable automatic agent wakes.

To attach to an already running native owner started with `--allow-actions`, use `open -n apps/mac-tracer/.build/Anteroom.app --args "$dir"`. The app cannot override a read-only owner.

## Walkthrough

- [Agents](swift-shots/agents.png) opens on the first mate. Expand a project, then inspect a [task and crew](swift-shots/work.png), [completed work](swift-shots/completed.png) or an [agent thread](swift-shots/thread.png). The [Directory](swift-shots/directory.png) filters the roster and task crews. [Search](swift-shots/search.png) with ⌘K.
- The chief composer can include task or card context. [New task](swift-shots/new-task.png) with ⌘N requests work from the first mate. A selected project is shown in the reviewed text. The response does not guarantee task creation. Confirming a message starts [Undo](swift-shots/undo.png) for three seconds. The owner keeps the latest 20 local sends in view.
- [Inbox](swift-shots/inbox.png) and [List](swift-shots/card.png) share the selected offer. [Notes](swift-shots/note.png) stay out of the count. [Inline](swift-shots/inline.png) and Inbox use the same [decision](swift-shots/decision.png), [form](swift-shots/form.png) and [card reply](swift-shots/reply.png) paths. Review each before confirming. Check an uncertain outcome by its receipt, without resending.
- **Hold to talk** fills the editable message on release. Allow microphone and speech access. [Live call](swift-shots/live-call.png) listens on device, pauses for editing and review, then sends one confirmed turn with `say --wait`. Only a returned answer is spoken. The next turn can start after playback. Stop cancels listening, playback and unsent call turns. A dispatched message cannot be recalled. Type if the local speech model is unavailable.
- [Cockpit](swift-shots/cockpit.png) shows provider allowance, crew activity and task lanes. [Panels](swift-shots/panels.png) saves queries and pins on this Mac. [More](swift-shots/more.png) includes settings, [receipts](swift-shots/receipts.png), [journal](swift-shots/journal.png), [sources](swift-shots/sources.png) and [policy](swift-shots/policy.png). See the [element report](SWIFT-PARITY.md) for coverage and limits.

## Verification

Only fictional adapters ran. The Swift client talked to the Rust handlers through paired Unix streams in a scratch build. The checks covered the new summary, filtered crew lines, allowance, counts, one urgent arrival, passive reads, blank rejection, Undo, one contextual send, New task, a Live call text turn, reviewed answers, card replies, versioned decisions and a multi-select form. A lost answer response recovered by original ID across fragmented frames. When the fake withheld confirmation, the app warned about uncertain delivery and cleared the composer. The fake recorded exactly one send. Read-only mode refused a send.

The Swift build, five Swift tests, local signature verification, 57 shared-core tests, four native Rust tests, Clippy, ShellCheck and schema and flow checks passed. The environment denied the Nix daemon and nested SwiftPM sandbox. Checks used the cached Nix shell toolchain and `--disable-sandbox` for SwiftPM.

The sandbox denied named socket listeners. The remaining tracer integration tests compiled but were not run to completion. The session had zero displays and a minimal signed SwiftUI bundle also aborted before launch. The [captures](swift-shots/) are offscreen SwiftUI views. Verify normal bundle launch, frame restoration, menu bar, banner delivery, microphone recognition and audible playback on the operator’s Mac. No live provider run was attempted.

## Live Mac run (admiral, 2026-12-12 15:24)

- `apps/mac-tracer/run.sh` on the real Infinitary profile, actions on, private dir `anteroom-tracer/mac`. Seen by the President: Agents opens on the first mate with its newest card as the summary, ANT project with real tasks and crew lines, Live call, New task, Inbox, Cockpit, Panels, More, Directory, search and bell present.
- Gaps seen: the window opened tiny (about 108x108) and a resize did not show it to the admiral; Hold to talk showed "Speech recognition stopped. Try again or type."; no action was sent yet.

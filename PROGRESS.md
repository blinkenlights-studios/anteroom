# Local tracer checkpoints

## Round 4 · Opinion

**Shared connection.** For Personal, keep one Infinitary identity if every crew can share the same goals and tools. A pickup then proves only that some crew read the thread. For Team, shared authority is a blocker wherever crews need different permissions, separate audit trails or individual revocation.

**Reads.** Skip a watch batch only when every change is known noise, starting with resource telemetry and crew counts. Still save the cursor and count the changes. Refresh fully on relevant or ambiguous changes, reload, recovery and the periodic check. The list omits body, actions and version, so equal summaries can hide changed decisions. Debouncing would delay real work while still rereading every card during steady telemetry.

Times are elapsed hours rounded to hundredths. Rust commands run inside the repository's pinned `nix develop` shell. The checkout's Git metadata is read-only. Checkpoints use the same worktree and a local copy of `tracer/core` in `target/checkpoints.git`. No remote operations.

## 1. restore all seven conformance flows (0.03 h)

`npm ci --ignore-scripts && npm test` passed. 20 schemas, 20 examples, 55 rejection fixtures, seven valid flows and eleven deliberate flow failures behaved as expected, zero unexpected failures. Reproduced invalid calendar and missing revocation failures first. Nine storage scenarios were shape-checked only. No runtime or agent calls.

## 2. execute storage scenarios on SQLite and file mailboxes (0.07 h)

`cargo test --test storage` passed 11, failed 0. Nine scenarios plus two regression tests. The initial Cargo dependency fetch hit HTTP 403 at `index.crates.io`. Remaining Rust commands are offline. Installed SQLite CLI and Node/Ajv supply desktop storage and JSON adapters. The callback counter models a wake.

## 3. bind live holds to journaled asks and project screen reads (0.02 h)

`cargo test --test intake` passed 6, failed 0. Replayed rows, lost screens, core restart, pressure, stale reads, expiry and source settlement. The tests supply explicit link IDs, time and overload state. Process and socket loss are covered later.

## 4. serialize one-shot decisions and reconcile by operation ID (0.03 h)

`cargo test --test decisions` passed 7, failed 0. Two concurrent callers produced one effect. Tested exact bytes, denied roles, stale and expired actions, claim and launch interruptions and evidence ceilings. Fixture peers and a counting route stand in for screen attestation and delivery.

## 5. guard card readers and reviewed delivery routes (0.05 h)

`cargo test --test routes` passed 8, failed 0. Intake and decision reruns passed 13, failed 0. Executed a bounded local command and deadline test. Fixture snapshots, panes, provider, scripted voice and capability lists replace vendor protocols and recognition.

## 6. sync read-only replicas and route paired screens to the owner (0.06 h)

`cargo test --test sync` passed 8, failed 0 across both packages. Six Rust scenarios and two transport tests include two independent core processes, one hook result, a losing screen and empty matching final lists. A local harness connects fixed peer roles. Phone, network partition and invitation identity are simulated.

## 7. correlate wake receipts and derive the plain brief (0.03 h)

`cargo test --test views_and_wakes` passed 5, failed 0. Sync rerun passed 8, failed 0. Tested bounded opaque entries, authorization, expiry and offsets, evidence links and manifest refusals. No real encryption, push transport, signing or third-party code.

## 8. demonstrate two owners, offline delivery and crash recovery (0.10 h)

`cargo test --workspace` passed 55, failed 0, ignored 0. The full run exposed an intermittent writer-lock failure during a fast restart. A deterministic descriptor test reproduced it and now passes with explicit release. Five consecutive reruns of the seven decision tests passed. `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` passed. Offline npm install and `npm test` passed again with 20 schemas, 20 examples, 55 rejections and seven flow families.

`sh scripts/core-demo.sh` passed 4 scenarios, failed 0, twice in fresh directories with identical output. One owner accepted a decision, the other served the copy, and one source call survived recovery. An expired, revoked or terminal-first queued operation made zero calls. Two brief replays matched. The fixture source keeps independent SQLite receipts. The harness models the native prompt, peer identity, disconnection and time. No real devices, vendors, cryptography or Flutter UI were exercised.

## Reproduce locally

Use Node, npm and the pinned Nix development shell on Linux. Only round 1 required the SQLite CLI. Keep the checkout and installed Node packages beside the build. On this workspace use a writable cache with `XDG_CACHE_HOME="$PWD/target/cache" CARGO_HOME="$PWD/target/cargo-home" nix develop --offline`. Run `npm ci --ignore-scripts` if dependencies are missing. Inside the shell run `npm test`, `cargo test --workspace` and `sh scripts/core-demo.sh`.

The original checkout cannot create `.git/index.lock`. Use `git --git-dir=target/checkpoints.git --work-tree=. log -14 --oneline` for the local checkpoints. The earlier `tracer-core.bundle` covers round 1 only. Preserve `target/checkpoints.git` before clearing build outputs.

## R1. bundled SQLite (0.02 h)

`cargo test --workspace --locked` passed all 55 tests with 0 failures and 0 ignored, including all nine storage scenarios. `sh scripts/core-demo.sh` passed 4 of 4. Cargo reached crates.io this round. The pinned shell now builds bundled SQLite through rusqlite. The file mailbox and offline Node validator remain. The SQLite CLI is no longer required.

## R2. local screen channels (0.06 h)

`cargo test --test screens --locked` passed 2 of 2 process tests. `cargo test --workspace --locked` passed 57 with 0 failures and 0 ignored. Clippy passed with warnings denied. Start `target/debug/anteroom-core screens --dir DIR --fixture` and run `target/debug/anteroom --dir DIR list`. The sample cards and single account-level screen are fictional. Socket separation, wall time, claims, framing, cursor reload, reviewed text and multi-select submission run through the owner.

## R3. Infinitary card reader and checked action (0.04 h)

`AXI_FIXTURES="$HOME/handoffs/axi-fixtures" cargo test --test axi --test screens --test routes -- --include-ignored` passed 15 with 0 failures and 0 ignored. The external capture test is opt-in on other machines. It replayed one list and four full records through the fixture executable. The write fixture proved argument boundaries, the fresh version check, one launch on uncertainty and adapter receipt lookup. Clippy passed. No private capture is tracked. No installed vendor CLI or live service was used.

## R4. Hermes Webapp approvals (0.07 h)

Verified the annotated v1.0.2 tag resolves to `750c82d8` and read the ticket, WebSocket, session and prompt implementations. `cargo test --test hermes --test decisions --test routes --locked` passed 21 with 0 failures and 0 ignored. Clippy passed. The five gateway tests exercised ticket negotiation, resume, interleaved events, a win, a competing viewer, withdrawal, loss and a mismatched prompt. Only the loopback fake was contacted. The adapter polls on reads and rechecks subscriptions before decisions. It does not perform sign-in or hold real credentials.

## R5. desktop API handoff (0.02 h)

`cargo test --locked --test screens --test hermes --test axi -- --skip captured_outputs` passed 10 with 0 failures, one external test filtered out. `CORE-API.md` is 90 lines. An independent Unix socket client sent the documented frames from the file to a fresh fixture owner. Four reads and twelve submission, lookup and retry checks passed with zero failures. macOS and Flutter remain untested.

## R6. combined demo and contract priorities (0.04 h)

`AXI_FIXTURES="$HOME/handoffs/axi-fixtures" cargo test --workspace --locked -- --include-ignored` passed 67 tests, failed 0, ignored 0. `cargo clippy --workspace --locked --all-targets -- -D warnings` and `cargo fmt --all -- --check` passed. `npm test` passed 20 schemas, 20 examples, 55 rejection fixtures, seven flow families and the property checks. Rust executed all nine storage scenarios.

`sh scripts/core-demo.sh` passed the original four journeys and both CLI answers in one additional process test. The Infinitary fixture recorded one checked action at `rung`. The fake Hermes gateway received one `once` decision at `picked up`. FINDINGS.md now opens with ten proposed contract changes. Only Linux ran. There was no live vendor, device pairing, macOS or Flutter run.

## Round 3 · R1. Mac regressions (0.04 h)

Reproduced the wrong row kind, an early I/O failure with orphan sockets and the codec pipe error. After the fixes, `AXI_FIXTURES="$HOME/handoffs/axi-fixtures" cargo test --locked --test screens --test axi --test views_and_wakes -- --include-ignored` passed 15, failed 0. `npm test` passed including the note schema checks. The tests simulate the Mac cases on Linux.

## Round 3 · R2. Streams (0.04 h)

`AXI_WATCH="$HOME/handoffs/axi-watch" AXI_FIXTURES="$HOME/handoffs/axi-fixtures" cargo test --locked --test axi --test hermes --test screens -- --include-ignored` passed 19, failed 0. Clippy passed with warnings denied. Replayed both external watch captures and tested restart cursors, reload, fallback, stale reads, an unsolicited settlement and Hermes reconnect. Background watches and subscriptions use fakes. Source discovery refreshes periodically. Screen reads use the cache. No live traffic.

## Round 3 · R3. Agent mailbox (0.04 h)

`npm test` passed 21 schemas, 21 examples, 56 rejection fixtures and all flows. `cargo test --locked --test agents` passed 3, failed 0. Clippy passed. Tests cover restart before and after launch, independent pickup and reply, sender, membership, chief continuity, route changes, expiry, breaker and two budgets. Dispatch is simulated at the launch boundary in this milestone.

## Round 3 · R4. Delivery routes (0.04 h)

`cargo test --locked --test delivery --test agents --test hermes` passed 13, failed 0. Clippy passed. Tests exercise direct argument arrays, unavailable crew, restart after an uncertain steer, disabled sends, busy, idle, held and mismatched Hermes sessions, one local escalation and a reviewed human answer. The push is a stored stub. Commands and gateway use synthetic fixtures.

## Round 3 · R5. MCP and CLI ingress (0.06 h)

`cargo test --locked --test mcp --test delivery` passed 4, failed 0. Clippy passed. The stdio test negotiates, discovers and uses all four tools, rejects caller-specified senders and proves binding rotation and CLI access across restart. The skill validator passed and both config snippets parsed. Checked the host sources, with no host installation or sign-in. Isolation between programs sharing a local account or integration remains an operator assumption.

## Round 3 · R6. Agents demo (0.02 h)

`sh scripts/agents-demo.sh` passed twice in fresh directories, six of six outcomes each run. A crew and a reviewer used separate MCP processes. The busy fake gateway admitted one prompt. One answer reached the fictional crew command. One urgent ask survived an owner restart with the gateway offline. Forgery and a fifth turn were refused. Clippy passed. All sends were to local fakes.

## Round 3 · R7. Mac observation script (0.02 h)

`sh -n scripts/live-mac.sh` and Clippy passed. `AXI_WATCH="$HOME/handoffs/axi-watch" AXI_FIXTURES="$HOME/handoffs/axi-fixtures" cargo test --locked --test axi --test screens -- --include-ignored` passed 14, failed 0. One test ran the script with a fake CLI and gateway, observed a resumed watch and count-only output, and made zero writes to providers. Another refused both screen write paths in read-only mode. macOS, real accounts and cookies remain untested.

## Round 3 · R8. Proposed decisions and validation (0.08 h)

[ADR-DRAFTS.md](ADR-DRAFTS.md) contains ten proposals in 83 lines. [FINDINGS.md](FINDINGS.md) opens with the revised top ten. The voice proposal includes a screen-side release, undo and action-confirmation test using a supplied clock. The native app must schedule the timer. Checking Infinitary's real empty-list wording exposed one false stale state in the demo. The exact response now passes.

In the pinned Nix shell run `AXI_WATCH="$HOME/handoffs/axi-watch" AXI_FIXTURES="$HOME/handoffs/axi-fixtures" cargo test --workspace --locked --offline -- --include-ignored`. Passed 85, failed 0, ignored 0. Without captures omit `-- --include-ignored` to skip the two private replay cases. `cargo fmt --all -- --check`, `cargo clippy --workspace --locked --offline --all-targets -- -D warnings` and `npm test` passed. Conformance covers 21 schemas, 21 examples, 56 rejection fixtures, seven flows and seeded properties. `sh scripts/core-demo.sh` and `sh scripts/agents-demo.sh` each passed all six outcomes.

Only Linux, local commands and a loopback fake ran. The owner trusts its OS account. No production pairing, cross-process isolation within that account, actual push, audio device, Mac host, live vendor or credential was tested. [Agent setup](AGENT-API.md) and [the Mac check](CORE-API.md#live-mac-check) describe the operator steps.

## Round 4 · Infinitary reads

Reproduced an extra card list, card show and task list for 92 synthetic telemetry changes in one batch. After the fix each count stayed at one including startup. A mixed batch exposed a body-only change and an unreadable event summary forced another refresh. `cargo test --locked --offline --test axi -- --include-ignored` passed all 10 tests with both capture directories configured. No Mac measurements this round.

## Round 4 · Ticket authentication

`sh -n scripts/live-mac.sh`, Clippy with warnings denied and `cargo test --locked --offline --test hermes --test axi -- --include-ignored` passed (18 tests, both captures configured). A loopback fake required two synthetic cookies on the ticket POST, excluded unrelated, expired and Secure cookies, and checked the upgrade had none. The script printed neither test token nor card content. Tests refused exposed permissions, a symlink and a directory. The UID check runs on the open descriptor. No second OS account, real jar or live sign-in was used.

## Round 4 · One Hermes test message

[Commands and receipt interpretation](CORE-API.md#one-hermes-test-message) cover the session list and one explicit send. The loopback test used a synthetic jar, returned only IDs and titles, sent exactly one agent message, then observed queued followed by started for the same admission. Missing opt-in, inactive targets and held queues failed before submission. A mismatched admission failed after one submission with no retry. Zero Infinitary commands ran in these modes.

`cargo test --workspace --locked --offline -- --include-ignored` with both captures passed 88, failed 0, ignored 0. `cargo fmt --all -- --check`, `cargo clippy --workspace --locked --offline --all-targets -- -D warnings`, `sh -n scripts/live-mac.sh`, `npm test`, `sh scripts/core-demo.sh` and `sh scripts/agents-demo.sh` passed. Only Linux and fakes ran. No real login, Mac run or external send.

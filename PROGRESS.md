# Local tracer checkpoints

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

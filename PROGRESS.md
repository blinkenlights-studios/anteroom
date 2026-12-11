# Local tracer checkpoints

Times are elapsed hours rounded to hundredths. Rust commands run inside the repository's pinned `nix develop` shell. The checkout's Git metadata is read-only. Checkpoints use the same worktree and a local copy of `tracer/core` in `target/checkpoints.git`. No remote operations.

## 1. restore all seven conformance flows (0.03 h)

`npm ci --ignore-scripts && npm test` passed. 20 schemas, 20 examples, 55 rejection fixtures, seven valid flows and eleven deliberate flow failures behaved as expected, zero unexpected failures. Reproduced invalid calendar and missing revocation failures first. Nine storage scenarios were shape-checked only. No runtime or agent calls.

# Contract findings from the core tracer

These choices define the experiment only. Paths start at the repository root. The named checks distinguish observable behavior from assumptions about real integrations.

Round 4 keeps one shared Infinitary identity. Per-crew authentication, tool grants and attribution are [deferred](ADR-DRAFTS.md#later).

## Top 10 for the real contract PRs

Round 3 priorities. See the [ADR proposals](ADR-DRAFTS.md), [agent handoff](AGENT-API.md) and [desktop API](CORE-API.md). The tests below exercise local behavior.

1. **Bind the caller before accepting work.** `contracts/local-channels.md` § Rules lacks proof for individual launchers. Require a separate authenticated agent principal and a distinct screen role. Rotate capabilities and enforce isolation even under one local account. A shared Infinitary integration identifies the row, not its invoking crew. Test `bound_tools_and_cli`.
2. **Define goal authority.** `contracts/agent-message.md` § Authority and bounds needs production rules for revocation and handover. Keep one current chief across projects. Allow workers to commission other members. Record the original chief on each goal. Prevent route changes from redirecting recorded work. Test `authority_and_pinned_chief`.
3. **Bound every conversation.** `contracts/agent-message.md` § Authority and bounds needs interoperable accounting. Persist a goal deadline, turn limit and message limit across restart. Count sender transitions and charge each new ID once. Reject changed duplicates and replies outside their goal. Test `budgets_expiry_and_reply_binding`.
4. **Prove each delivery transition.** `contracts/reply-delivery.md` § Refusals and failure needs separate outcomes for a durable post, launch, queue admission, recipient pickup and answer. Persist launch before I/O. Reserve uncertain results for reconciliation. Test `durable_dispatch_and_independent_receipts`.
5. **Pin the source and exact target.** `contracts/source-route.md` § Rules needs immutable provider profile and session or task identity, including generation where available. Require a checked working crew or attached session with an open queue. Record a provider receipt identifier for future lookup. Tests `exact_hermes_queue` and `say_and_steer_once_even_on_uncertainty`.
6. **Separate wakes from truth.** `contracts/snapshot-and-cursor.md` § Rules needs a source cursor independent of the owner journal. Save after full validation. Reload on an old watch cursor or replay gap and keep stale rows on incomplete reads. Test `reconnect_resumes_saved_watermark` and `watch_reloads_and_polls_without_advancing_on_failure`.
7. **Separate notes from asks.** `primitives/item.md` § Rules needs a production version for information-only rows. No ask ID, waiting count or decision authority. Keep checked offers distinct from unsupported actions. Test `notes_are_informational`.
8. **Specify readiness and loss.** `contracts/local-channels.md` § Refusals and failure lacks a restart handshake. Require both listeners to identify the active owner and report provider health independently. Replace the tracer PID with an authenticated launch challenge. Test `readiness_requires_live_owner`.
9. **Preserve human authority.** `contracts/agent-message.md` § Desktop routes needs a typed escalation, trusted reply and generic push receipt. Issue one inbox question and bind the answer to the same goal and message. Only an authorized screen can submit it. Test `urgent_local_inbox_is_atomic`.
10. **Define release and confirmation.** `contracts/voice-input.md` § Rules covers transcription only. Queue a message on push-to-talk release with three seconds to undo. Require explicit confirmation of an executable action. Test `release_undo_and_explicit_action_confirmation`.

## Earlier desktop contract priorities

The following details still apply to decision screens and replicas.

1. **Identify the screen.** `contracts/local-channels.md` § Rules leaves the trusted peer check open. A private socket still admits other programs under the same account. Specify how an authenticated launcher binds a peer to a role, grant and lifetime. Test a same-account source connecting as a screen.
2. **Bind the live approval.** `contracts/ask-hold.md` § What crosses lacks an identity for a resumed gateway prompt. Carry the service and profile, session, prompt ID and execution generation. Require a current subscription and correlate settlement on the same tuple. An old generation must never dismiss or approve its successor.
3. **Require an exact source version.** `contracts/source-route.md` § Rules leaves the relationship between source version and row revision unclear. Carry an opaque checked version separately. Require full detail before review and again at launch. A missing version offers only “open in source”. Never substitute a local sequence or a hash for the provider's version.
4. **Make the effect reviewable.** `contracts/snapshot-and-cursor.md` § What crosses omits owner, command, options and claim state. Add an owner locator and a read-scoped detail response bound to the four-part key and revision. Include expiry and unsupported content flags. Hide controls when the effect cannot be displayed.
5. **Separate replies, decisions and forms.** `contracts/decision-channel.md` § Versions defines a single choice. Add versioned reviewed text and form messages. Bind an explicit action and every named answer to the displayed offer. Specify empty checkbox arrays, repeated values, text encoding and advisory recommendations. Reject incomplete or extra fields before claiming.
6. **Fix the bytes under review.** `contracts/reply-delivery.md` § Rules requires a hash without defining its input. Specify a canonical encoding, excluded fields and separate offer and draft digests. Publish Rust and Dart vectors covering Unicode, empty selections and a decision without a draft. Keep the original operation body for exact retry checks.
7. **Distinguish losing from losing contact.** `contracts/reply-delivery.md` § Refusals and failure has no correlated response schema. Return an operation ID, terminal refusal or evidence level, proof source and lookup capability. Map a competing winner to `already answered`, adapter activation to `rung`, a matching acknowledgement to `picked up` and an absent result to `unknown`. Settlement alone cannot identify the winner.
8. **Specify crash recovery across stores.** `contracts/storage-ports.md` § Durability and recovery leaves a gap between SQLite and the mailbox. Commit winner and intent atomically, materialize by ID, persist a launch marker and reconcile read-only after launch. Define when a provably unlaunched refusal can release a claim. Test each interruption across reopen.
9. **Expose freshness independently of position.** `contracts/snapshot-and-cursor.md` § Refusals and failure cannot distinguish an empty first read from an unreachable source. Include per-source health even for zero rows. Preserve the last complete list on partial reads. Require refresh to report changed health even when the journal cursor is unchanged.
10. **Define a continuous authorized stream.** `contracts/core-to-core-sync.md` § Versions allows increasing sequences with gaps. Specify the initial cursor, replay epoch, overlap equality, empty batches and a continuity proof for filtered views. On any unproved gap require a full reload before allowing action.

## Wire checks

- `contracts/README.md` § Conformance and `primitives/check-flows.cjs` § flows. Discovery included the new schemas but skipped decision, relay-transport and voice flows. Require the same ask ID, correlated relay receipt and bound draft revision across their steps. Each corresponding `primitives/flows/*-broken.json` must fail its particular binding in `npm test`.
- `contracts/relay-envelope.md` § Versions. The branch accepted February 30 because Ajv ignored the date-time format. Enable full calendar validation alongside the schema's offset rule. Check `relay-envelope-malformed-expiry.json` and `relay-envelope-offset-without-colon.json`.
- `contracts/transport.md` § Rules and `primitives/semantic-rules.cjs` § semanticErrors. A schema-valid read-only change or unverified revocation must fail the two `transport-semantic-*` fixtures. A true flag is necessary but cannot establish identity.
- `contracts/conformance-rules.md` § Flow assertion map. The GAP checks describe example journeys. A stricter snapshot fixture does not require every owner to advance on every read. Keep the strict example check in `snapshots-broken.json`, allow unchanged cursors in `sync` keep-alives.

## Proposed local boundaries

- `contracts/local-channels.md` § Rules and `contracts/transport.md` § Rules omit framing and caller proof. Use a four-byte big-endian length and up to 1 MiB of UTF-8 JSON per frame. Preconnected local peers have fixed roles. A caller cannot set its own role by sending a device ID. Test wrong channels and forged claims in decisions and process tests. Production attestation and encrypted pairing remain open.
- `contracts/snapshot-and-cursor.md` § What crosses and `primitives/item.v1.schema.json` § properties. A union cursor identifies no row owner. Items lack the full command, options and expiry. Return owner and review detail separately by four-part key and revision. Disable incomplete actions. Exercise in intake and pair.
- `contracts/decision-envelope.v1.schema.json` § target and decision vs `contracts/reply-delivery.md` § Rules. One choice and an ask ID cannot represent a text reply or every source offer. Give checked cards a source offer ID without holding a connection. Submit text as a reviewed draft on a separate message. Test routes and recover.
- `contracts/source-route.md` § Rules and `primitives/operation.v1.schema.json` § required. Neither hash inputs nor draftless approval hashing are specified. Compare immutable request bytes separately from mutable delivery state. Use SHA-256 over compact sorted JSON of the reviewed fields excluding hash and review flag, or the decision for a draftless operation. Test decisions and routes.
- `contracts/storage-ports.md` § Durability and recovery. SQLite and file writes do not share a transaction. Persist the claim and intent together, materialize by ID and mark launch before calling. Reconcile uncertain launches by read only, even if this strands an operation. Test storage and recover.
- `contracts/core-to-core-sync.md` § Versions vs `contracts/storage-ports.md` § Journal. Increasing batches can skip earlier sequences. Use full authorized streams starting at 1, cursor 0 before intake, compare overlaps and reload on any unproved gap. Filtered streams need their own continuity proof. Test storage and sync.
- `contracts/create-task.md` § Rules vs `primitives/grant-and-policy.v1.schema.json` and `primitives/operation.v1.schema.json` § action. Neither distinguishes create. Use a dedicated command with a separate grant purpose, preview and receipt. Test routes.
- `docs/adr/0006-send-by-default-review-on-request.md` § Decision proposes sending on release. `contracts/voice-input.md` § Rules still requires editable text only. Round 3 separates the host release gesture from final recognition. Test voice flow and routes.

## Storage evidence

- `contracts/storage-ports.md` § Scenario format leaves the effect of a wake route to the adapter. In these fixtures one wake invokes one external callback. Count across reopen and never infer pickup. `storage::mailbox_crash`, `mailbox_reconcile` and `no_wake_route_does_not_launch_twice` cover both routes.
- `contracts/README.md` § Conformance requires input validation. The offline adapter uses the same Ajv and semantic functions for Rust inputs. It accepts JSON with safe integer numbers and nesting up to 64 levels. `storage::wire_round_trip_and_rejection` covers UTF-8, malformed input, semantics and versions. Fractional fields and larger integers need a portable codec decision.
- In round 1 Cargo's default index configuration download at `index.crates.io/config.json` hit CONNECT 403. No alternate download was attempted. R1 replaced the SQLite CLI with bundled rusqlite. The storage scenarios use a persistent connection per store, bound parameters, immediate write transactions and full synchronization. Node and the repository’s Ajv packages still supply wire checks on desktop. The failpoints simulate process interruption, not a power-cut test.

## Intake and live waits

- `primitives/event.md` § Fields in words and `contracts/ask-hold.md` § Rules. An event has no return path or durable ask ID binding. Persist the separate ask, event binding and event together. Keep the connection in memory. `intake::dead_core_has_no_live_wait` and `screen_restart_and_replay` distinguish a lost bridge from a lost screen.
- `contracts/snapshot-and-cursor.md` § Refusals and failure. Item freshness cannot encode expiry, contention and withdrawal separately. Return stale rows and a more precise refusal on detail lookup. Test `expiry_returns_prompt_once` and `reader_loss_preserves_identity`.
- `contracts/intake-and-journal.md` § Rules. Use the enrolled account, object as exact session and owner-assigned sequence. A source-confirmed answer retires only a matching revision. `only_exact_source_confirmation_settles` checks an obsolete receipt.

## Decisions and recovery

- `contracts/decision-channel.md` § Rules does not say which bytes matter after retries. Preserve the exact decision body including whitespace under the operation ID, authenticate the peer before returning any receipt, and keep receipt progression separate. Test `decisions::identical_bytes_return_receipt`.
- `contracts/decision-channel.md` § Refusals and failure. A refusal after claim but before launch retains a terminal receipt. A crash between claim and mailbox leaves a recorded intent without automatic relaunch. `prelaunch_refusal_is_known`, `claim_before_mailbox` and `unknown_until_read_only_proof` pin this conservative behavior. Whether to release such a claim for another attempt remains open.
- `primitives/grant-and-policy.md` § Fields in words. Bind each grant to a device, source and purpose in the owner store. A missing or held breaker denies effects. `no_authority_from_caller_fields` and `concurrent_screens_one_effect` run with preassigned peer roles and serialized owner access. The tracer does not protect against an attacker with filesystem access.

## Source readers and drafts

- `contracts/source-route.md` § Rules. For a complete read use a cursor and a list of cards, each with a distinct offer and occurrence. A changed card needs a new occurrence. Reject changes under the same occurrence and retain the last good cursor. Only a complete known card with checked send and receipt lookup can act. Tests `routes::source_changes_are_atomic` and `incomplete_cards_are_read_only`.
- `contracts/adapter-capabilities.md` § Rules. A read-only fixture can list sends in its manifest. Deny sends in read-only mode and use one declared send route per adapter. Test `undeclared_control_and_reads`. `command_is_bounded` exercises actual local processes, output draining and a deadline.
- `contracts/follow-up.md` § Rules and `contracts/create-task.md` § What crosses. Let the adapter verify idle and empty immediately before a pane launch. Bind create to the reviewed account, destination, revision and fields, and require a matching command ID and provider item ID in the result. Tests `follow_up_requires_idle_empty_exact_pane` and `create_lost_receipt_is_read_back`.
- `primitives/draft.md` § Rules. For a reviewed reply use the four-part target and separately stored return path. `exact_reply_and_review_hash` checks typed choice binding. `voice_binds_editable_text_and_never_sends` checks edits, stale callbacks, cancellation and errors.

## Sync and companion

- `contracts/core-to-core-sync.md` § Versions. A batch identifies an item without proving its contents. The receiving core trusts only its paired owner stream for display. Never accept a decision on the replica. A gap marks the copy stale until a complete reload agrees with every saved position. Tests `ordered_batches_duplicates_and_empty`, `gap_and_malformed_retain_prefix_until_full_reload`, `independent_cursors_and_conflict`.
- `contracts/transport.md` § Versions leaves non-relay payload keys and grant lookup unspecified. Use `cursor` for read requests and `body` for the original decision bytes, with grant ID formed from purpose and source under the verified device. Deny partial stream access. `pairing_and_revocation` and `two_processes_one_authority` cover grants, fixed socket roles and routing. The harness supplies identities through a private, transient Unix socket. It does not authenticate arbitrary local programs.
- `contracts/decision-channel.md` § Refusals and failure does not define a companion outbox. Persist the original bytes before queuing. Mark unknown before handing off. A terminal answer wins even if the cached ask still looks live. Test `terminal_first_or_revoked_after_queue` and `uncertain_outbox_never_retries`.

## Wakes and views

- `contracts/relay-envelope.md` § Versions. Use a queue-assigned cursor for each transition, accept stored to collected with optional display and preserve all correlation fields. The simulated scope is the granted source. Retain entries until expiry within the queue bound. Test `receipts_are_correlated_and_wakes_do_not_answer` and `relay_denies_unknown_revoked_expired_and_commands`. Opaque test bytes do not demonstrate encryption.
- `primitives/ask.v1.schema.json` § expiresAt allows any nonempty string. Use an actual date-time comparison including offsets and reject malformed times for authority and expiry. Test `offset_and_calendar_validation`. The codec uses millisecond precision.
- `contracts/plugin-manifest.md` § Rules does not define registry trust. The fixture uses an explicit trusted verdict, a local manifest digest and granted capabilities. Never grant extensions decide or admin. Test `extension_is_data_only_and_cannot_expand_authority`. No signing or installation occurs.
- `contracts/snapshot-and-cursor.md` § What crosses omits a brief format. The plain writer cites source event IDs. Source-confirmed answers count as finished, actionable asks as waiting and stale or unresolved work as stuck. Test `plain_brief_has_only_permitted_evidence`. No inferred completion from delivery alone.

## End-to-end findings

- `contracts/local-channels.md` § What crosses and `contracts/snapshot-and-cursor.md` § Rules. The second core needs a way to find the owner before the screen can ask for review detail. Use a separate `locate` read with the full key and revision. The test `two_processes_one_authority` compares the row, owner and ask ID, refuses intake impersonation and an attempt to decide at the replica, then sends once at the owner. A second screen loses. Source pickup and settlement are separate messages.
- `contracts/ask-hold.md` § Refusals and failure. Require a live connection for hook intake and use a separate no-hold source reader for cards. Test `a_hook_observation_without_a_connection_is_never_actionable`. In `crash_and_recover`, the bridge sees EOF on owner death and falls back without any approval. The restored row is stale.
- `contracts/source-route.md` § Rules. A restarted reader cannot treat the prior complete read as proof of freshness. Mark it unavailable until the fixture source supplies a fresh complete list. Test `restart_requires_a_new_complete_read_and_one_writer`. On Linux an inherited descriptor can extend a writer lock during process creation. Explicitly unlock on normal shutdown. Test `immediate_reopen_while_child_still_has_a_descriptor`.
- `contracts/core-to-core-sync.md` § Versions. A late closure for another revision must leave the current row alone while still advancing the validated cursor. Test `delayed_closure_does_not_retire_the_current_revision`.
- `contracts/reply-delivery.md` § Refusals and failure. The crash fixture exits the owner after the source writes its separate receipt and before the owner sees it. The first read returns unknown. Lookup recovers pickup and an identical repeat leaves the source call count at one. Test `crash_and_recover`. An adapter without receipt lookup cannot establish this result.
- `contracts/source-route.md` § Rules. Use the complete current detail including key, owner, visible ask and render fields for the canonical offer hash. The draftless decision digest covers scope and choice. Test `decision_hash_vector` fixes the digest for a fictional allow choice. This convention needs cross-language vectors before interoperability.
- `contracts/transport.md` § Rules. `offline_reconnect` reports zero adapter calls for terminal-first, expired and revoked work. A fresh queued choice reaches its owner once. The simulated clock is explicit. Live timers, connectivity detection, revocation propagation between independent owners and real network authentication remain untested.

## Round 1 harness handoff

The harness starts `anteroom-core serve --dir <scratch> --owner <id>` and connects six Unix streams in a private directory. There is no public listener. The harness owns the sockets and relays the copy between the two processes. Look at `crates/anteroom-tracer/src/demo.rs` for the client calls.

| Caller | Channel and message |
| --- | --- |
| Mac or simulated phone | On `read`, request `snapshot` or `union`, then `locate` and the owner's `detail` with key and revision. The caller needs a read grant. |
| Verified screen | On `decision`, send `decide` or `reply` with a control transport. Its payload body is the original JSON string of a decision envelope or a reviewed draft request with version, operationId and draft. Read `receipt` or `reconcile` by ID. |
| Desktop bridge | Use `intake` for a card with its cursor or a held approval with event and ask. A hold returns its answer on this connection. Confirm pickup by ID and settlement by source event. |
| Paired core | Use `replica` for read-only pull and apply. The other device's decision still goes directly to the owner. |

For the round 2 listener and CLI, use [CORE-API.md](CORE-API.md). The tracer includes no Flutter client, production pairing or executable identity checks. The round 1 harness uses one fictional source per stream and fixed fixture time. Its account boundary is the private scratch directory. The display model covers the tested asks and card choices. It does not implement a full native form renderer or autonomous agent actions.

## Round 2 screen boundary

- `contracts/local-channels.md` § Rules does not specify a desktop launcher. The experimental `screens` mode uses separate read and decision sockets in a private, account-owned directory. No admin or intake socket is exposed. A single preconfigured local screen represents the account. This assumes all processes under that account are trusted. It provides no application attestation. Test `screens::separate_channels`.
- `contracts/snapshot-and-cursor.md` § Rules does not advance the cursor on a failed read or every change in freshness. Return a complete snapshot on refresh even for an equal or unusable cursor. Resolve the CLI row by its unique ask ID, then bind every submission to the exact occurrence. Test `screens::separate_channels`.
- `contracts/decision-channel.md` § Versions and `primitives/draft.md` § Rules omit multi-field forms. Keep the original decision and reviewed draft, add a tracer-only reviewed form with the same target, explicit action and named arrays of values. Bind the entire form to the displayed offer hash, reject missing, duplicate and unoffered selections before claiming. Test `screens::reviewed_answers`.

## Infinitary cards

- `contracts/source-route.md` § Rules lacks a version fallback. Some full JSON records omit `version`. The text view may print a version, but the captured text-version file is empty. Never guess from a title, a list position or prose. A missing opaque version makes the card read-only with “open in source”. Keep the version separate from the numeric local revision. Derive the occurrence from the complete JSON record, including version when present. Re-read full JSON before launch. Tests `axi::captured_outputs` and `axi::versions_and_failures`.
- `contracts/source-route.md` § Refusals and failure requires full reads. Only one of the fifteen list entries has a matching captured detail. Replay the list and each full record independently. Reject truncated counts and missing shows without closing previous rows. The other captured decisions are already closed. Use fictional open variants for writes. Test `axi::versions_and_failures`.
- `contracts/reply-delivery.md` § Rules and `primitives/delivery-level.md` § What it is. The CLI offers version checking but the capture gives no source receipt by operation ID. The desktop adapter keeps its own durable ID lookup for a successful command exit, capped at `rung`. Do not infer pickup from exit or disappearance. A crash before that proof leaves an unknown result with no relaunch. Test `axi::checked_card`.

## Hermes Webapp gateway

- `contracts/adapter-capabilities.md` § Rules has no session subscription mapping. Follow the tagged [ticket endpoint](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/hermes_cli/web_routers/webapp.py), [socket client](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/hermes_cli/gateway_client.py) and [session handlers](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_controls.py) at `750c82d8`. Mint one ephemeral gateway ticket per socket on the configured loopback port. The President signs in separately. Use a private cookie jar for the ticket POST or a signed-in local bridge. Tests use only invented credentials.
- `contracts/ask-hold.md` § Rules assumes a local waiting connection. Hermes owns the wait. Treat it as a remotely checked permission offer bound to the session, prompt ID and execution generation on the current subscription. Refresh through active sessions and resume without transcripts. Apply matching [event notifications](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_events.py) newer than each resume watermark. Recheck before responding. Never offer permanent choices or approve an unrendered edit. Test `hermes::gateway_approval`.
- `contracts/reply-delivery.md` § Refusals and failure does not distinguish a lost reply from [another responder winning](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_pending_controls.py). Only a correlated `resolved` proves pickup. Persist `already_resolved` as `already answered`. A missing response stays unknown, even after settlement. Tests `hermes::other_viewer`, `hermes::mismatch_response` and `hermes::lost_response`.

## Round 3 observations

- `primitives/item.md` § Rules needs an FYI variant. A note has no ask ID, claim or brief waiting entry. The tracer adds a note variant in place and uses a status event with a stored detail binding. Version this for production. Test `notes_are_informational`.
- `contracts/local-channels.md` § Rules lacks a startup signal. Challenge both listeners for the launching PID. Treat a lost codec reader as shutdown. Tests `readiness_requires_live_owner` and `codec_exits_quietly_on_closed_pipe`.

- `contracts/source-route.md` § Rules lacks an opaque wake position. Keep the provider cursor separate from the local journal and advance after a full read. Infinitary uses a sentence for zero open cards and a count for zero tasks. Request up to 1,000 tasks and mark truncation stale. Tests `captured_watch`, `versions_and_failures`, `watch_reloads_and_polls_without_advancing_on_failure`.
- Compared [v1.0.0 session controls](https://github.com/NousResearch/hermes-agent/blob/v1.0.0/gateway/session_controls.py) at `2e0157dd` with v1.0.2. Webapp ticket principal handling and active-list internals changed. The local gateway ticket path, subprotocol, active list, resume watermarks, approval and replay shapes used here agree. Event and pending-control modules match byte for byte. Treat event notifications as a wake for a complete resume. Reconnect asks for replay from the stored epoch and sequence, then reloads even on a gap. Tests `observes_unsolicited_settlement` and `reconnect_resumes_saved_watermark`.

- `primitives/mailbox.md` and `contracts/reply-delivery.md` § Rules concern human-reviewed operations. The separate [agent contract](contracts/agent-message.md) grants goal-specific messaging only. The tracer stores messages in SQLite alongside their transitions. A turn starts when the sender changes. Caps and the original chief are pinned on first enrollment. See `authority_and_pinned_chief`, `durable_dispatch_and_independent_receipts` and `budgets_expiry_and_reply_binding`.

- `contracts/agent-message.md` § Desktop routes. Use the Infinitary command door's active working task check and exact key. The provider determines when a steer takes effect. For both Hermes tags [prompt.submit](https://github.com/NousResearch/hermes-agent/blob/v1.0.0/gateway/session_controls.py) uses queue intent. A held queue must stay held. [A2A](https://github.com/NousResearch/hermes-agent/blob/v1.0.0/gateway/session_a2a.py) targets forwarded conversations. The [receipt](https://github.com/NousResearch/hermes-agent/blob/v1.0.0/gateway/session_contract.py) identifies an admission and session, never a human answer. Tests `exact_hermes_queue`, `say_and_steer_once_even_on_uncertainty`, `urgent_local_inbox_is_atomic`.

- `contracts/local-channels.md` § Rules and `contracts/agent-message.md` § Local tools. The owner binds a random capability to one identity and rotates it on restart. Reject any sender field. Infinitary's `integrationMcpAddSchema` accepts name and runs. A shared integration or Hermes profile cannot prove which agent invoked it. Use isolated instances where callers need different grants. Test `bound_tools_and_cli`. See [agent handoff](AGENT-API.md).

- `contracts/source-route.md` § Refusals and failure. The supplied `src/core/axi/captainCommands.ts` emits a special empty-list sentence. Replaying it first left a valid steer at recorded because the parser marked the source stale. `through_anteroom` and `watch_reloads_and_polls_without_advancing_on_failure` now use the exact reply. Prefer a numeric total in a production interface.
- `contracts/voice-input.md` § Tracer proposal for the host screen. Recognition edits the bound draft. A separate host gesture freezes the message for three seconds before submission. An action waits for explicit confirmation. The simulated monotonic clock in `release_undo_and_explicit_action_confirmation` covers cancellation, editing, the deadline and repeat confirmation.

## Live Mac loop (2026-12-12)

Core `cc341a4` on the main Infinitary Mac: guarded `infinitary-axi`, Hermes gateway 9119 with a private cookie jar, a one-goal roster and `--allow-sends`. One throwaway Infinitary task (PERS-21) as `crew`, the President's Hermes "Bot Chat" session as `reviewer`.

- **Proven live:**
  - crew `send_message` → core → Hermes `prompt.submit` → picked up.
  - Hermes ran the reply command itself, so its `finding` was linked as `answer` to the request.
  - The crew read it with `read_thread`.
  - An urgent `guidance` to the crew went out as `task steer PERS-21` (wrapped "Anteroom agent message (untrusted)"), delivery `rung`. The crew quoted it exactly.
- **Not proven:**
  - The steer's sender was a simulated reviewer.
  - Hermes used the CLI fallback, not the MCP server (its config was left unchanged).
  - `ask_president` and the urgent inbox route were not exercised live.
- **Finding: readiness gap 2.** `contracts/local-channels.md` § Rules. Bindings appeared before `agent.sock` accepted frames, so the crew's first `send_message` failed with an I/O error. Create bindings only after every listener answers, or have the client retry once on connect. A test should send from a fresh binding the moment it appears.
- **Finding: silent route retry.** `contracts/agent-message.md` § Desktop routes. Steer preparation needs `task show <key>`. When that read was refused (by the guard), the core retried every 3 s (52 calls) with no backoff and no error on the thread. Surface a route-unavailable state on the message, back off, and stop after the message expires.
- **Observation: pull beats push.** A polling crew picks up through `read_thread` before any steer, which is correct. A steer only fires for messages the crew hasn't read.

## Status after round 5 (2026-12-12)

The worker's gap-by-gap split is in [ROUND5-OPINION.md](ROUND5-OPINION.md). The app tracer's gaps are on branch `tracer/oneshot_app` in `.proto/mockup/GAPS.md`.

- **Fixed in the tracer** (90 tests pass on macOS):
  - bindings are published only after every listener answers (`7cf097f`);
  - blocked steers show on the message, with retries backing off to 60 s and stopping on pickup or expiry (`f768afc`);
  - running MCP clients rebind after an owner restart (`3154701`);
  - a macOS fix for peer reads (`ef1c6b6`).
- **Still to prove live** ([scripts/live-round5.md](scripts/live-round5.md)):
  - both hosts on the real MCP server;
  - an owner restart mid-goal with no loss and no duplicate;
  - one `ask_president` answered on screen and quoted back by the asker;
  - at most one steer.
- **Needs a provider change:**
  - per-crew identity (an Infinitary integration is shared by every crew);
  - an exact steer target with a receipt or idempotency key (Infinitary `task steer` has neither).
- **Left for the real contract PRs:**
  - chief handover and revocation;
  - versioning the note kind;
  - voice release, undo and confirmation.

## Round 5 live Mac run (2026-12-12 09:12-09:16)

Core `ef1c6b6` in a persistent dir. Real MCP on both sides: Infinitary integration "Anteroom crew R5" with all four actions on allow (it defaults to ask), and Hermes `mcp_servers.anteroom_r5` reloaded through the gateway's `reload.mcp` RPC. The desktop app has no `/reload`. Crew PERS-22 used only the integration.

- **Passed:**
  1. The crew's `read_thread` showed an empty thread, then `send_message trail` came back queued.
  2. Hermes called `mcp__anteroom_r5__send_message` itself; `finding` was linked to `trail`.
  3. The crew quoted the answer. It also arrived once as a steer (`task steer` 1, guard blocks 0).
  4. The owner was restarted (Ctrl-C, new PID, all sources fresh). It sent no duplicate steer, and neither host was reloaded.
  5. After the restart, the crew's `ask_president choose` reached the inbox as `urgent-choose`. The President answered on the screen CLI ("Take the north trail."), receipt "picked up", and the crew quoted `presidentAnswer` exactly.
- **Finding: provider stall is silent.** Hermes's model (ChatGPT/Codex subscription) hit its rate limit. The message stayed `queued` in Anteroom with no error. It only moved after the President switched Hermes to another model and pressed Retry. Surface provider failures on the message (compare the blocked-steer fix).
- **Finding: Infinitary crews don't get MCP tools natively.** The integration was reachable only through `infinitary-integrations-axi call`, never in the crew's own tool list. Tool descriptions and SKILL guidance must work through that CLI, and integration rules default to ask (one approval card per call).
- **Finding: reads are still heavy.** In about 7 minutes the guard saw 495 `card show`, 251 `watch --after`, 36 `card list` and 35 `task list`. The telemetry-only skip doesn't cover active periods. Fetch details only for cards whose version changed.
- **Confirmed by the President:** Hermes got no second wake after the restart.
- **Teardown:** PERS-22 stopped, core stopped, integration removed, Hermes config restored from `config.yaml.bak-20261212-r5` and reloaded (removed: anteroom_r5).

## Round 6 fixes (2026-12-12)

No live calls. Evidence comes from the Hermes v1.0.0 checkout and Infinitary's bundled self-source, with fakes for tests.

- **Failed Hermes turns show on the message.** Hermes settles an admitted turn whose result carries an error as `failed` (`gateway/session_results.py:62-74`). Outcomes are `completed`, `interrupted`, `rejected`, `failed`, `cancelled`, `steering` and `steered` (`persistence/authority/admissions.py:3`). `prompt.receipt` returns `status` and `outcome` without the transcript (`tui_gateway/contracts/canonical.py:33-60`). The session stream closes the turn with `message.complete`, `status: "error"` and an advisory `error_surface` of layer, code and retryable (`tui_gateway/session_auto_continue.py:581-586`, `agent/error_surface.py:93-96`). A provider rate limit is `provider/rate_limit` (`agent/error_surface.py:290-291`). The owner now reads each admitted turn's receipt every three seconds. On a terminal `failed`, `rejected`, `cancelled` or `interrupted` outcome it sets `delivery: "failed"` and a `routeError` such as `Hermes turn failed (provider/rate_limit)`. It never resends. A later read still records pickup. Test `delivery::failed_hermes_turn_shows_without_resend`.
- **Infinitary quota is unknown from the task row.** `task show --json` prints key, title, status, lane, activity, goal, outcome and `blocked_by` (`src/core/axi/captainCommands.ts:598-611`). Activity is `starting`, `running`, `idle` or `interrupted` (`src/shared/tasks.ts:52`). No field names quota, so a steer to a crew out of allowance stays `rung`. A quota wait that moves the task out of the working lane already gives `blocked`.
- **Card reads.** Card changes arrive only on `inf:cards` (the whole open list) and `inf:cards:thread` (one card, `cardId` first) (`src/core/axi/captainCommands.ts:1085-1090`, `src/core/orchestrator/homeCrew.ts:514-533`). `card list` rows carry no version (`captainCommands.ts:393-399`), and plain watch summaries stop at 160 characters (`src/core/axi/commandDoor.ts:94`, `384-389`). Correction (round 6b): `watch --channel` prints the named pushes whole (`captainCommands.ts:1105-1114`, usage at `1136`, help "--channel prints those pushes whole"). It also filters to those channels while the cursor moves past every other push (`commandDoor.ts:327-328`, `368-372`). The reader now runs `watch [--after C] --for 0|10 --channel inf:cards,inf:cards:thread --json` and parses it with `serde_json` under a 16 MiB cap, since the door keeps up to 4 MiB (`commandDoor.ts:88`). A new offer, and so a new version, is issued whenever a card's content fingerprint changes (`docs/card-evidence.md:49`). A list push therefore shows only new cards and moved versions, and a thread push shows one card. Task and activity pushes never reach the reader. The task list refreshes on the 30-second check. A push without a usable payload, a gap (`reloaded`), polling and the five-minute check still reread every card. Fake-source counts from `axi::shows_only_changed_cards`, as `card show` calls:

  | Change | Round 5 | Round 6 (summaries) | Round 6b (whole pushes) |
  | --- | --- | --- | --- |
  | Startup with 3 cards | 3 | 3 | 3 |
  | 90 task and activity events in one batch | 3 | 0 | 0 |
  | A reply on one card | 3 | 1 | 1 |
  | A card list push adding a fourth card | 4 | 4 | 1 |
  | A list push closing two cards and moving one version | — | — | 1 |
  | A gap (`reloaded`) with 2 open cards | — | — | 2 |

  The live 495 shows came from full rereads after most batches and the 30-second check. The guard from round 5 refuses the `--channel` form. With it, the reader falls back to polling and rereads every card about every 2 seconds, so the live kit's guard is updated.
- **Crews and integrations.** A crew reaches MCP tools only through `infinitary-integrations-axi call NAME ACTION 'JSON' --reason 'WHY'` (`src/core/axi/integrationCommands.ts:34`, `151-172`). Each tool becomes an action of the same name, and the JSON is the tool's arguments (`src/core/integrations/providers/mcp/mcpIntegration.ts:1407-1420`, `1614-1630`). The rule and remove channels take `[id, action, allowed, runsRevision?]` and `[id]` (`src/shared/channels/signIns.ts:499-538`).
- **Hermes reload.** The gateway's `reload.mcp` takes `session_id` and `confirm` and succeeds with `status: "reloaded"` (`tui_gateway/methods_tools.py:353-370`, `tui_gateway/server.py:1905-1913`). `scripts/hermes-reload.mjs` now reads the one-use ticket on stdin, checks the subprotocol and fails on any other status. It was checked offline for syntax and argument refusal only.

### Round 6b live read check (admiral, 2026-12-12 09:48-09:51)

Read-only guard with the whole-card channel watch, no roster, Infinitary paused (14 open cards). Over about 2.5 minutes the guard saw 14 `card show` (the startup read only), 5 `card list`, 5 `task list`, 1 `watch --for` and 14 `watch --after`, with 0 blocked. Compare 87 shows in 30 s in round 3 under the same paused state. `shows_only_changed_cards` failed once under the full parallel workspace run and passed 6 of 6 alone, so its exact read counts are timing-sensitive.

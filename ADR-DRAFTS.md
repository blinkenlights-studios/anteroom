# Proposed decisions for the real Anteroom repository

All proposals are open for review. Tests establish the Linux tracer behavior with local fakes. They do not establish vendor, OS or network guarantees. See [findings](FINDINGS.md) for the contract changes.

## A1 · Route all agent messages through the core

- **Context.** A worker can commission another worker. The chief needs to see the exchange and the owner needs to stop loops.
- **Decision.** Admit each message at the goal owner. Check sender, recipient, membership, breaker and budget. Keep one current chief across projects and pin that chief on existing goals.
- **Consequences.** Workers retain autonomy inside their grants. An owner outage delays new messages. A chief change leaves earlier work with the original chief until an explicit handover.
- **Rejected.** Direct peer links would bypass the common budget and leave gaps in the thread.
- **Evidence.** `authority_and_pinned_chief` and `through_anteroom` exercise commissioning, chief visibility and a refused sender.

## A2 · Offer one MCP interface and a CLI fallback

- **Context.** Hosts differ in how they install tools. Some offer only command execution.
- **Decision.** Expose send_message, read_thread, ask_president and report_done over local stdio. Route the CLI through the same checks. Ship [short instructions](skills/anteroom/SKILL.md).
- **Consequences.** Tools require no vendor SDK in the owner. Hosts still control tool access. Reading a thread can acknowledge pickup.
- **Rejected.** Separate tools per host would duplicate authorization rules. A generic command tool would grant more authority than messaging needs.
- **Evidence.** `bound_tools_and_cli` initializes MCP, discovers the four schemas, calls the tools and reads the same thread from the CLI.

## A3 · Use provider delivery routes

- **Context.** Incoming agents may have no Anteroom plugin. Some sessions are already working.
- **Decision.** Use Infinitary say for the first mate and task steer for the exact active working crew. Resume the configured Hermes session and use prompt.submit with a stable submission ID. Respect a held queue.
- **Consequences.** Providers control turn scheduling. Infinitary can steer within a turn or at its next opportunity. An admission proves queueing or launch. Lost proof can leave a message unknown indefinitely.
- **Rejected.** Hermes A2A uses a forwarded conversation identity. It cannot substitute for the selected existing conversation. Simulated keystrokes cannot verify the target.
- **Evidence.** `say_and_steer_once_even_on_uncertainty` and `exact_hermes_queue` cover direct arguments, a closed task, queue state and wrong-session receipts.

## A4 · Store messages before waking recipients

- **Context.** Subscriptions can drop, cursors can expire and the owner can die during a call.
- **Decision.** Store intent and its journal transition together. Commit a launch marker before external I/O. Use Infinitary watch to wake full card and task reads. Skip known telemetry. Save cursors after success. Resume Hermes subscriptions from their watermarks and reload after gaps.
- **Consequences.** Unlaunched work survives offline periods. Poll during stream outages. Preserve stale rows on incomplete reads. Never replay an uncertain launch without proof.
- **Rejected.** Parsing watch summaries as authoritative changes loses content. Blind retries can steer twice.
- **Evidence.** `watch_reloads_and_polls_without_advancing_on_failure`, `observes_unsolicited_settlement`, `reconnect_resumes_saved_watermark` and `durable_dispatch_and_independent_receipts`.

## A5 · Wake urgent work promptly and bound loops

- **Context.** An urgent question should reach its intended recipient without stopping unrelated work.
- **Decision.** Prioritize urgent entries. Wake idle recipients immediately and let busy providers queue or steer. Never force an interrupt. An urgent escalation to the President creates a local ask with one generic push stub.
- **Consequences.** Cap every goal by deadline, total messages and sender turns. A sender change begins a turn. Changing an ID cannot bypass those limits. A retained question accepts a human text reply on the screen channel.
- **Rejected.** Treating urgency as a new grant would bypass the owner's controls. A message count alone leaves slow loops open.
- **Evidence.** `budgets_expiry_and_reply_binding`, `urgent_local_inbox_is_atomic` and `through_anteroom` exercise all caps and a single escalation.

## A6 · Bind one identity per launch

- **Context.** MCP metadata and tool arguments are controlled by callers. A shared integration can serve multiple callers.
- **Decision.** Give each isolated instance one owner-issued binding. Derive the principal at the broker. Rotate bindings on restart. Reserve the President for trusted screen actions.
- **Consequences.** A launcher must isolate instances, bindings and screen access. The tracer trusts the local account. A shared integration cannot distinguish individual crews by itself.
- **Rejected.** A sender argument, socket pathname or client name alone permits impersonation.
- **Evidence.** `bound_tools_and_cli` rejects supplied senders and old launch bindings after restart. Production isolation needs an OS-level test.

## Notes · Keep information out of Needs you

- **Context.** Live FYI cards inflated the waiting count even with no actions.
- **Decision.** Project a note with its title, source key, revision and freshness. Read full detail by key. Give it no ask ID or controls. Count only asks.
- **Consequences.** Screens must recognize the new variant. Version the production schema before rollout. Missing-version decisions still remain read-only asks.
- **Rejected.** A disabled question still looks like work requiring an answer. Dropping a note loses useful context.
- **Evidence.** `notes_are_informational` and `live_script_only_reads_and_redacts` distinguish note and ask counts and prevent actions.

## Readiness · Probe both listeners

- **Context.** A killed owner leaves socket files behind. The codec may still be writing.
- **Decision.** Require a ready reply from both channels matching the launched PID. Handle a closed codec output pipe as shutdown. Check source health separately.
- **Consequences.** A stale path cannot signal readiness. A ready process can still have an offline source. PID matching only establishes startup liveness.
- **Rejected.** Sleeps and existence checks race startup. A persisted ready flag can outlive the process.
- **Evidence.** `readiness_requires_live_owner` and `codec_exits_quietly_on_closed_pipe` cover orphan sockets, restart and reader loss.

## Messages · Version the goal thread contract

- **Context.** Agent commissioning, evidence and replies have different authority from a screen decision.
- **Decision.** Adopt [AgentMessageV1](contracts/agent-message.md) with an immutable ID, bound sender, member or goal destination, goal ID, kind, urgency, optional reply link, expiry and body. Track delivery, pickup and answer separately.
- **Consequences.** Repeating content under the same ID returns its receipt. Changed content fails. Only the named recipient can link a direct answer in the same goal. Goal posts are visible to members without a broadcast.
- **Rejected.** Reusing a human decision envelope would blur consent. A single delivered flag would obscure what happened after a wake.
- **Evidence.** `npm test`, `durable_dispatch_and_independent_receipts` and `budgets_expiry_and_reply_binding` cover schema errors, deduplication and reply authority.

## Voice · Separate release from recognition

- **Context.** Recognition can finish before the human releases push-to-talk.
- **Decision.** Only the host release queues a plain message. Allow three seconds to undo before dispatch. Require a distinct confirmation of any Anteroom action.
- **Consequences.** The host owns a monotonic timer and cancels on edit or loss of the host. The owner still checks the exact offer. Audio capture and native UI remain separate work.
- **Rejected.** Acting on final recognition alone mistakes text for consent. Sending immediately to the provider makes undo unreliable.
- **Evidence.** `release_undo_and_explicit_action_confirmation` and `voice_binds_editable_text_and_never_sends` use a simulated host and clock.

## Later

Keep one Infinitary identity for the shared connection. All crews share its tools, goals and pickup receipts. We cannot attribute a read, restrict one crew's tools or revoke one crew independently. For separate grants, require authenticated crew sessions with isolated credentials, per-crew tool checks and no access to sibling bindings or screen sockets. Test two crews on one host. Revoke one and verify it cannot read, send or borrow the other's binding while the other keeps working.

# One chief, one place to decide

**Give the President one conversation with a chief who owns the outcome.** Start with Infinitary’s first mate. The chief can delegate, steer, compare results and finish work within its grants. Anteroom keeps the record and makes sure a decision only the President can take always gets through.

## How delegation works today

- **Infinitary.** The first mate can [plan a parent and dependent steps](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/docs/sequences.md#L91-L99). Its [spawn tool](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/src/core/pi/crewTools.ts#L602-L616) takes the goal, original words, constraints and project. A task ID comes back first. Results arrive later in the first mate’s inbox.
- [Steering](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/src/core/pi/crewTools.ts#L789-L805) can request a specific response or just give guidance. The host [routes reports by recorded state](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/src/core/orchestrator/reportSort.ts#L418-L455). A blocked dependency can wake the first mate to pass a finding to another crew.
- **A report needn’t become a card.** [Internal steps](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/src/core/pi/crewTools.ts#L348-L350) can feed the next step quietly. [The first mate or a supervised crew](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/src/core/orchestrator/cardEmit.ts#L35-L47) can publish the answer. Other agents can [contribute to that card](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/docs/card-threads.md#L582-L616) without acquiring its decision rights. This is the most useful precedent for Anteroom.
- **Claude Projects** uses a [persistent coordinator](https://code.claude.com/docs/en/claude-projects) that answers directly, reuses a worker thread or starts several. Workers report back. Full results stay in their threads and Overview surfaces waits and failures.
- **Claude Duet** offers [one ongoing conversation, topic channels with shared memory and a task list](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet). It can [start or message projects and Code sessions](https://claude.com/resources/articles/claude-duet-waitlist-lifted). Those channels organize the person’s conversations. [Claude Code agent teams](https://code.claude.com/docs/en/agent-teams) document the peer model explicitly, with teammate mailboxes, a shared task list and a lead that synthesizes results.
- **Hermes v1.0.2** can [delegate isolated work and collect summaries](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/tools/delegate_task_tool.py#L44-L66). Its separate [agent forwarding path](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_a2a.py#L79-L138) binds a conversation to agent, tenant, peer and context, and tracks each input. Verify availability and attribution on the chosen gateway before offering that route.

## Who runs the work

**The chief decides what to do.** Give it a goal and a definition of done. It checks existing work, assigns the missing pieces, answers routine questions, follows up on stalls and reconciles conflicting evidence. It returns one result with links to the work. If blocked, it gives one recommendation, the unresolved choice, the consequence of waiting and the deadline.

**Anteroom owns coordination records and enforcement.** Record the original instruction, responsible chief, parent and child IDs, dependencies, exact source targets, grants, receipts and outstanding decisions. The source remains authoritative for its tasks and offers. Keep a task as “requested” until its source returns an ID. Keep incomplete results visibly partial.

- **Infinitary chief.** Send the President’s words to the first mate. Let it run its native crews. Mirror their task relationships and cards without creating a duplicate task for each observation.
- **Hermes chief.** Pin one profile and session. Let it use native delegation where enabled. Show only children the adapter can identify. Keep an unobservable child’s result under the chief with its evidence.
- **Mixed fleet.** One chief can ask another source’s coordinator to run a branch through an authenticated agent route. The receiving agent checks its own grants. If only a human route exists, show a handoff for the President to send. Never simulate agent traffic with the President’s account.
- **Anteroom as chief.** Offer a first-party agent with its own identity, model and grants. Keep the Rust core responsible for routing, checks and records. With no chief selected, show the directory and direct inbox without pretending anything is being managed.
- **Swap or outage.** A swap routes new requests to the new chief. Offer a separate handover of open goals, evidence and waits. Freeze duplicate dispatch, preserve original owners and require the successor to accept. If the chief goes offline, show direct decisions and deadlines immediately.

For example, “Fix duplicate uploads” goes to Vela. Echo investigates the retry path. Atlas checks the reproduction in Hermes. Atlas can send its failing case straight to Echo. Vela compares both results and reports once. If Atlas needs a human command approval, the original Hermes command appears once in Inbox and links back to the same goal.

## Agent channels

**Yes to direct messages and shared task threads. Defer a separate rooms tab.** A channel is a private thread attached to one goal, with named participants, a responsible chief and a closing condition. Start it automatically on the first handoff. Archive it with the goal. A project can group these threads without sharing their contents.

1. Address one worker or the chief. Include sender, recipient, goal, task, message ID, reply-to ID, expiry and any permitted evidence references. Send only the relevant excerpt. Membership alone grants no right to read other projects or start work.
2. Distinguish guidance, a request expecting a response, a finding and an escalation. Only a matching response satisfies the request. A peer can answer a factual question. A new assignment or spending commitment goes through the chief.
3. Add a versioned agent-message contract and [journal events](../contracts/intake-and-journal.md) for contributions and membership. Persist before dispatch. Order within each owner by sequence, link across owners by ID and deduplicate by message ID. Use a [mailbox](../primitives/mailbox.md) per target. Track pickup separately from the answer.
4. The [relay](../contracts/relay-envelope.md) carries a sealed, expiring wake reference. Authenticated participants fetch authorized history from the owner. Keep commands and transcripts off the relay. Buzz could transport wakes later.
5. Bound exchanges by time, cost and number of turns. A repeated unresolved request returns to the chief with the disagreement. The President sees the thread on demand and gets interrupted only when the chief needs a decision.

## Full autonomy and the President’s authority

**Honor the running agent’s actual grants.** Start Infinitary at full autonomy within its configured scope. Let it choose crews, replan and perform granted actions without a second Anteroom prompt. Selecting it as chief adds no credentials. A new destination needs a permitted route. A worker cannot borrow the chief’s identity.

The distinction matters because [Infinitary’s captain CLI](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/docs/axi-commands.md#L179-L200) acts as the person. An agent using it could manufacture a human decision. A malicious attachment could also trick a powerful chief into disclosing another project’s files, or a delegation loop could exhaust quota.

**Always put these in front of the President**

- A source’s human-only approval, a request beyond current authority or an unresolved choice about intent. Only a trusted, control-granted screen may submit a [one-shot decision](../contracts/decision-channel.md). A recommendation cannot close the original ask.
- Changes to the chief, grants, device control, trust or the permitted scope of data sharing. The President remains the sole owner. New devices start read-only. Hide locked details, then unlock and reload.
- A consequential action with an unknown outcome, conflicting ownership, or a deadline the chief cannot meet. Stop affected writes and reconcile before continuing. Never silently retry or let a failed chief hide the ask.

Show the initiating agent, delegated authority, actual executor and source receipt separately. Offer **Pause delegation** to block new dispatches and show which running jobs still need a source-side stop. Anteroom cannot veto actions an external agent can already take independently. Any absolute limit must also be enforced at that source.

## Voice changes

**Push-to-talk sends on release.** Show the bound recipient and mode while held. Release is the owner’s send gesture. Show the final words, destination and **Undo** for three seconds locally, then dispatch. No default draft screen. Offer slide-to-cancel, optional read-back and opt-in review by agent or destination.

- Extend [voice-input](../contracts/voice-input.md) to distinguish dictation, push-to-talk and live turns. The trusted host must match one release to one valid final transcript for the same utterance and destination. Handle either arrival order exactly once. Silence, cancellation, stale binding, lost permission or a late final after timeout sends nothing.
- Update [proposed ADR 0006](../docs/adr/0006-send-by-default-review-on-request.md), [reply delivery](../contracts/reply-delivery.md) and the draft review rules together. Record the gesture and cancellable outbox state. Recheck route, grant, expiry and content after Undo expires. Fail closed on disconnect. Add a distinct **Steer** route for active crews because [follow-up](../contracts/follow-up.md) requires an idle session.
- **Live voice may propose actions.** Show the exact operation, executor, destination, consequential parameters and scope in an on-screen dialog. Confirm once or cancel. Editing, expiry or a changed offer invalidates confirmation. A spoken “yes” cannot press a button.
- **The dialog must precede execution.** A fully autonomous chief could act as soon as it hears “ship it.” Use a live session restricted to proposing actions. If the source cannot enforce that, keep live interpretation local and confirm the outbound instruction before the chief receives it. Interrupt stops speech immediately. Show separately whether any running work stopped.

## The next screens

**Agents · Inbox · Cockpit · Panels · More**. Open on Agents. Inbox carries only the count of decisions needing the President.

- **Agents** puts one large chief at the top with source, current scope, latest summary, message field, attachment, hold-to-talk and Live call. Below it, smaller expandable rows show project → goal → task → worker, with state and last update. Tap a worker for evidence or an explicit **Steer**. Keep the main composer addressed to the chief.
- **Android** keeps the chief composer within thumb reach and collapses branches. **Mac** keeps the tree on the left and the chief conversation open beside it. Selecting a branch reveals its thread without changing the main recipient.
- **Inbox** opens on a stack with one complete card, the next edge visible and a position count. Show the chief’s recommendation alongside the original source, agent, exact ask, evidence and expiry. Paging only browses. A compact **Stack / List** switch preserves the focused ask.
- **List** shows one row per occurrence. Open a sheet on Android or an inspector on Mac. One filter button reveals agent, project and state, sort by deadline, age, agent or project, and grouping by agent, project or task tree. Show a count and Clear only when filters apply. Keep overdue and stale warnings visible even when filtered.

## Questions for the President

1. **One chief across projects.** Should a project ever have a separate chief the President must address directly?
2. **Start with the first mate and prove one Hermes handoff.** Is there a first workflow you would choose over the upload-fix example?
3. **Allow peers to exchange evidence within a goal.** Should a worker also be able to commission another worker without returning to the chief?
4. **Keep native autonomy intact and reserve human-only decisions.** Which actions, if any, should be removed from Infinitary’s existing grants even when it runs outside Anteroom?
5. **Treat push-to-talk like typed instructions, with three seconds to undo.** Should an explicit action spoken by push-to-talk also get the live-call confirmation dialog?
6. **Leave existing work with its chief until a handover is accepted.** Should swapping chiefs offer to pause all open goals first?
7. **Put completed work in the chief’s conversation and decisions in Inbox.** Should requested deliverables also have a separate review stack?

# Chief-first preview · missing agreements

The preview uses fictional data. ADR 0005 still limits release one. The proposed ADR 0006 and the current voice contract need changes before the product can send push-to-talk messages on release.

One President owns the record. New devices start read-only. One chief serves all projects with the running agent’s actual grants, including full Infinitary autonomy. A swap redirects new requests. Existing goals stay with the original chief until a handover is accepted.

## Coverage

| Contract | Where to look and what to check |
|---|---|
| [Adapter capabilities](../../contracts/adapter-capabilities.md) | More → Sources shows each adapter’s verbs, control off and confirmation limits. |
| [Ask hold](../../contracts/ask-hold.md) | Inbox shows expiry and fallback consequences. A live connection held by the core is **not shown**. Both examples use source-owned requests. |
| [Core-to-core sync](../../contracts/core-to-core-sync.md) | Devices & sync shows Mac ownership, copies, freshness and conflict recovery. |
| [Create task](../../contracts/create-task.md) | New task → Preview → receipt shows the reviewed route and operation. The first mate receives a request. A provider creation receipt is still missing. |
| [Decision channel](../../contracts/decision-channel.md) | Inbox, inline card, unlocked alert and voice dialog share one claim. Try both devices at once. |
| [Follow-up](../../contracts/follow-up.md) | Agents → Directory → Mira → Send shows an idle session turn. Steering an active crew needs its own route. |
| [Intake and journal](../../contracts/intake-and-journal.md) | Journal shows owner sequence and append-only outcomes. Sources shows stale observations. |
| [Local channels](../../contracts/local-channels.md) | Devices & sync → Transport names intake, decision and administration paths. Caller checks happen below the UI. |
| [Nostr edge](../../contracts/nostr-edge.md) | **Not shown.** No Nostr adapter in this trial. Keep mapping at the edge and settle the missing event-time mapping before enabling it. |
| [Plugin manifest](../../contracts/plugin-manifest.md) | Marketplace → Review lens → Install shows protocol, process boundary and explicit access. |
| [Relay envelope](../../contracts/relay-envelope.md) | Devices & sync shows an example sealed wake, expiry and three receipt states. The notification preview simulates pickup. |
| [Reply delivery](../../contracts/reply-delivery.md) | Sage’s write-in → Review answer → receipt, plus unknown outcome recovery. A card action alone cannot prove general reply delivery. |
| [Snapshot and cursor](../../contracts/snapshot-and-cursor.md) | Inbox on both devices, source freshness, Devices & sync cursor and conflict reload. |
| [Source route](../../contracts/source-route.md) | Sources, native card, changed offer, stale rows and Journal. |
| [Transport](../../contracts/transport.md) | Devices & sync → local Mac, remote phone, read-only Linux, revoke and bridge outage. |
| [Voice input](../../contracts/voice-input.md) | New task → Dictate fits the editable field contract. Hold to talk, Undo and Live call go beyond it. |

| Primitive | Screen evidence |
|---|---|
| Actor | Chief picker, goal participants, sender and recipient, account switcher. |
| Endpoint | New task shows project, crew key or profile and session. |
| Device | Devices & sync shows owner, mode, expiry, enrollment and revocation. |
| Source | Sources shows enrolled origins and per-source health. |
| Adapter | Sources shows CLI or gateway, capabilities and send conditions. |
| Event | Journal shows ordered decision, message, policy and receipt facts. |
| Ask | Inbox and thread show the question, choices, command, deadline and target. |
| Item | Stack and List focus the same occurrence. Changed cards need fresh review. FYIs stay in the summary. |
| Mailbox | Task receipt and Journal correlate a recorded request with pickup. The internal wake reference stays off-screen. |
| Draft | Typed chat, task dictation and Sage’s write-in. Voice sends have a separate undo window. |
| Operation | Task receipt and decision journal show operation number, actor and result. |
| Delivery level | Journal and receipts distinguish recorded, picked up and reply seen. No demo adapter proves an intermediate rung. |
| Grant and policy | Grants & policy separates read, send and create. Review stays mandatory for decisions. |

## Missing agreements

- Add an agent-message contract for a private thread per goal. Bind chief, participants, source task IDs, sender, recipient, intent, message and reply IDs, expiry and evidence scope. Journal before dispatch. Deduplicate by ID and distinguish pickup from completion.
- Allow worker-to-worker commissions in that thread. Check each worker’s own grants, budget, depth and cycle limits. Keep every assignment visible to the chief. An agent cannot impersonate the President or settle a human-only ask.
- Add **Pause delegation** to orchestration. Persist the goal’s paused state and recheck it before every new dispatch, including peer commissions. Keep existing work and approvals visible. Native stops and enforcement require provider support.
- Bind a goal to its original chief. During handover, pause dispatch, transfer evidence and outstanding asks, record the successor’s acceptance and retain the audit trail. Handover screens are deferred.
- Extend intake and item kinds with **note**. The tracer counted 14 FYIs as questions. Only explicit actionable offers enter Needs you, badges, metrics and decision alerts. Keep Sage’s write-in as an ask. Unknown kinds stay read-only.
- Define **Completed** as a per-goal view of source-confirmed task outcomes with author, time and evidence references. Approval, pickup and a passing test each prove different things. Show partial work separately from goal completion.
- A later project-management layer may need definitions of done, dependencies, milestones, due dates, ownership history, reopened work, review state and cross-goal progress. Decide later whether finished work needs its own review stack.
- Extend adapter capabilities for discovery, session history, streaming and attachment limits. Add a distinct active-task Steer route. Add a native render contract with explicit action IDs and a read-only fallback.
- Extend voice input, reply delivery and ADR 0006. Match one release and one final transcript to the same target. Hold the message locally for 3 s so the sender can undo it, then recheck authority. Dictation stays editable. Keep live turns separate from execution. Spoken actions need an on-screen confirmation bound to the offer and its expiry.
- Add notification policy to relay envelope. Redact on lock, deduplicate wakes, honor quiet hours and revalidate on unlock. Extend transport and sync for pairing, recovery, settings and panel copies.
- Define read-only panel queries, metric periods and missing data. Extend plugin manifest for catalog trust, verification, upgrades, uninstall, themes and skills.
- Define workspace roles, SSO, shared configuration and external agent grants. Add local search, export, retention and deletion rules to intake and journal.

## Limits of the published interfaces

- Infinitary [say](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/src/core/axi/captainCommands.ts#L762-L859) focuses one first mate. Project context cannot select a different mate. It takes text files, returns acceptance or a bounded last-turn match, and supplies neither token streaming nor a guaranteed new task ID.
- [task steer](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/src/core/axi/captainCommands.ts#L700-L714) acknowledges steering by key and text. It has no attachment, general chat receipt or caller idempotency key. Never replay an uncertain steer.
- [task list, card list and api](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/docs/axi-commands.md#L187-L201) expose lanes and cards with bounded results. Neither supplies universal presence. The API excludes window-only operations and attributes changes to the captain through the command.
- Infinitary [task costs](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/docs/contract.json#L116965-L117010) use fixed periods. Today’s per-agent spend and comparable cross-provider quotas need separate evidence.
- Hermes v1.0.2 [active list](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_active_list.py#L17-L65) covers live sessions of that authority. Waiting alone cannot identify an approval. [Submission](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_controls.py#L1003-L1032) needs an attached session and can queue work, so it cannot by itself guarantee an idle-only send.
- Hermes [Webapp tickets](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/hermes_cli/web_routers/webapp.py#L330-L346) separate gateway, transcription and speech sockets. JSON-RPC alone cannot carry the whole duplex call. Neither provider supplies Anteroom’s cross-source chief, paired-device authority or portable plugin grants.
- Hermes has [agent forwarding](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_a2a.py#L79-L109). A deployed, authorized path from the first mate or crew into that gateway and a correlated return path are unproven. Never substitute the captain’s identity.

## Open questions and suggested defaults

1. When should a goal count as complete? Require the chief to reconcile evidence against the requested outcome. A denied verification leaves the goal blocked.
2. Should finished items need acknowledgment? Start with evidence in Completed. Create an ask only for a specific outstanding human decision.
3. What should resume do with queued commissions? Revalidate each request and drop obsolete ones before dispatch.
4. Which device can resolve a conflict? The owner reloads the authoritative source. Freeze disputed writes until reconciled.
5. How should unknown costs appear? Show coverage per source and mark missing values unavailable.

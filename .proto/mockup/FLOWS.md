# Anteroom walkthrough

Open `index.html` directly. Both frames share fictional records and keep separate navigation and drafts. Choose **Android**, **Mac** or **Both**. **Reset** or reload restores the starting state.
The microphone, waveform, file attachment, alerts, pairing and source calls are simulated. The JSON export downloads the local demo journal. No account, network, microphone or build is required.
Use **More** for administration and **Search** or ⌘K to jump to an ask, agent, thread, panel or setting. Use the visible buttons when a browser reserves a shortcut.

## First real workflow to prove

The upload fix is a fictional replay of an in-flight goal. Start on **Agents → Goal thread**. Trace the handoff and commission, then open Atlas’s Hermes ask. Switch between **Stack** and **List** on the same occurrence. Choose **Allow once → Confirm** on either device. Return to **Agents → Completed** for the test evidence and Vela’s single report. Denying leaves verification open.

| Hop | Real mechanism | Missing today |
|---|---|---|
| President → Vela | Record the goal and original words on the owner Mac. Send [`say`](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/src/core/axi/captainCommands.ts#L762-L859) to the focused Infinitary first mate with project context. | Verify first-mate identity. Acceptance alone supplies no guaranteed child key or end-to-end goal ID. |
| Vela → Echo | The first mate uses [`spawn_crewmate`](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/src/core/pi/crewTools.ts#L602-L616). Mirror the returned task ID and later native report. | Correlate parent, child and evidence with the local goal. Keep unconfirmed assignments requested. |
| Vela → Atlas, then Echo → Atlas | Use one authorized Hermes Lab context. [`a2a.forward`](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_a2a.py#L79-L109) binds agent, tenant, peer and context with a stable input ID. Route Echo’s commission through the same authorized coordinator with explicit sender attribution. | Prove gateway access, a trusted agent identity, peer attribution and reverse delivery. Changing peer can create another session. Until supported, offer the President a reviewed handoff via `session.create`, `session.resume` and `prompt.submit`. |
| Hermes → one Inbox occurrence | Attach to the exact session. Merge [resume prompts](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_controls.py#L849-L859), `approval.request`, replay and settlement by source authority, profile, session, execution generation and prompt ID. | Build durable deduplication and recovery across reconnects. Link the goal, recommendation and alert to this same record. A waiting session or FYI creates no ask. |
| President → Hermes | Pin the exact offer, claim once on the Mac and send `approval.respond` on the attached connection as in path 5. Reconcile `approval.settled` across devices. | Implement device checks, atomic claims and status recovery. An already resolved prompt supplies no proof our answer won. Never blindly retry. |
| Atlas and Echo → Vela → President | Follow Hermes events and [terminal receipt](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_controls.py#L1057-L1074) where available. Join the result to Echo’s native report. Vela compares evidence and returns one result in the chief conversation. | Add a trusted result route back to the first mate. Persist one publication per goal revision, attach evidence in Completed and suppress duplicate reports on replay. A command approval cannot prove a test passed. |

Use **Pause delegation** to block new assignments through Anteroom while existing source jobs continue. Switch chiefs under **More** to see original ownership persist. Open **Filter** to narrow by agent, project or state. Sort by deadline, age, agent or project. Group by agent, project or task tree. Vale’s FYI stays in the summary.

## Eight paths and their proposed bridge routes

1. **Find an agent.** Open **Agents → Directory**. Filter Infinitary by state, group by project or sort by name. Search CITY or a task key. Switch to Hermes for sessions grouped under Lab and Editorial profiles.
   - Read Infinitary `project list`, `task list --project <key> --json` and `task show <key>`. Expand limits to the returned counts. Combine lane, task and quota evidence. Keep the first mate above crews.
   - Get authorized [Hermes profiles](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/hermes_cli/web_routers/profiles.py#L1005-L1009). Per profile, mint a [one-use gateway ticket](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/hermes_cli/web_routers/webapp.py#L330-L346) with `POST /api/webapp/socket-ticket?socket=gateway&profile=<profile>` and open `/api/ws`. Check `runtime.describe`, page `session.list` with stored scope, then overlay `session.active_list`.

2. **Message the orchestrator.** Use the chief composer on **Agents**. Open a worker under ANT and inspect evidence. **Steer** opens an explicit task target. The main composer still addresses Vela. Close the task sheet and return to Vela’s chat. Attach the sample brief, type and send. Try Undo, then watch pickup and the streamed reply. Expand the native PR card inline. On Android, the conversation icon opens history. Pick another chief in **More → Chief of staff**.
   - Read [first-mate history](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/docs/contract.json#L1547-L1586) via `api inf:conversation:thread`. Use `say <words> --project ANT --wait --json` with an optional vetted text file. Refresh the transcript after a watch event. Treat the bounded reply as a whole message.
   - For a crew read `task crewmate <key>`, then `task steer <key> <words>` after checking eligibility. For Hermes, [resume](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_controls.py#L816-L862) the exact session, check idle and input state, then `prompt.submit` with session ID, text and unique submission ID. Follow events, recover with `session.events.since` and check `prompt.receipt` by admission ID.

3. **Start a task by voice.** Use the floating **+** or **New task** (⌘N). Choose a first mate and project, a named crew, or a new or existing Hermes session. Choose **Dictate**, allow the simulated microphone and capture a sample. Use the transcript, edit it, preview, send and open the receipt’s thread.
   - Use on-device speech recognition first. Bind the utterance to the current field and destination. Drop cancelled or late results. Task dictation fills the field for explicit review.
   - Use the route from step 2. New Hermes sessions need `session.create` with a stable request ID before attach and submit. Check separate creation and delivery grants. A first-mate request needs a returned task key before claiming creation.

4. **Send by voice and talk hands-free.** On Agents, hold the mic and release for **Sent · Undo 3 s**. A tap simulates a full utterance. Use the chevron to choose an approval, denial or card action, then hold again. **Live call** also proposes a decision automatically or via **Propose action**. Cancel or confirm on screen. Try interrupt, mute, end and the silence and outage switches.
   - Match one trusted release to one final transcript for the same destination. Stage messages locally during Undo. Recheck the route and grant before dispatch. For actions, bind the dialog to the exact offer and revision. Use a proposal-only session or local interpretation so an autonomous chief cannot execute before Confirm.
   - Start with local voice activity detection, on-device recognition and speech synthesis. Send conversation only on a verified proposal-only route. Stop playback immediately on interrupt. Request [session.interrupt](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_controls.py#L1108-L1119) only for an authorized Hermes generation. Never equate silencing audio with stopping crew work.
   - Optional Hermes audio requires separate `transcribe-stream` and `speak-stream` tickets and consent to send audio. Keep approvals on the visible decision path.

5. **Act from a notification.** Choose **Demo → Notification while locked**. Compare the Android lock screen and Mac banner. Open the ask or choose **Allow once** or **Deny**. Unlock the phone, inspect the command and confirm. The other alert becomes stale.
   - Set eligibility in **More → Settings → Notifications**. The bridge [publishes](https://docs.ntfy.sh/publish/) a sealed, expiring wake reference to a private, access-controlled self-hosted ntfy topic over Tailscale. A [subscriber](https://docs.ntfy.sh/subscribe/api/) fetches fresh state before displaying local actions. No command, approval URL or decision travels in the alert.
   - For Hermes attach with `session.resume`, inspect pending prompts, then [approval.respond](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_controls.py#L1142-L1146) with the exact session, generation, prompt ID and offered choice. Only `resolved` proves acceptance.

6. **Ask for a panel.** Open **Panels**, choose “PRs waiting on me” or type “Crews stuck on quota”, then **Create & pin**. Open it on the other device. Select an ask or crew. Try **Cockpit → Quota → Coda → Open thread**.
   - Compile words to a bounded local query over complete card, task and session snapshots. The mockup uses keywords. Store the query and pin locally. Use Infinitary `api inf:quota:snapshot` and `api inf:usage:task-costs`, plus Hermes `session.stats` and `session.account_usage` where supported. Label period, coverage and unavailable values.

7. **Pair a device.** Choose **Demo → First run → Start setup**. Connect and authorize one source. Choose **Pair phone**, then enter the displayed code on Android via **Pair with a code**, or simulate both ends in the pairing sheet. Verify and finish.
   - On Mac open **More → Devices & sync**. Grant control separately, then revoke the lost phone. The owner would verify a short-lived challenge, bind a device key, authenticate each connection and serve read-only snapshots by owner cursor. Recheck revocation and grants before any decision. Pairing belongs to Anteroom.

8. **Install a plugin.** Open **More → Marketplace → Plugins → Review lens**. Inspect access, choose **Install**, then **Allow & install**. Check both devices. Browse skills, agents and themes too.
   - A future local installer would verify the package and versioned manifest, request exact grants and start a separate restricted process over a local socket or standard I/O. No provider installation call is implied.

## Decisions and failures

- Try PR #42, Nova’s multi-select, Sage’s write-in and Pico’s stalled review. Compare **More → Receipts** and **Journal**. Search by agent or answer. Check the competing screen while confirming.
- Take an Infinitary watch cursor before `card list --json`, refresh on change and fetch `card show <id> --full --json`. Recheck the exact offer before [card act](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/docs/axi-commands.md#L187-L202) with original version, action ID and repeated typed answers. Claim once in SQLite before launching either provider call.
- In **Demo**, choose an unknown outcome and check status without resending. Try another answer elsewhere or a changed offer and reload. Combine empty inbox with Hermes offline. Unavailable data stays stale.
- Toggle Vela offline, Echo over quota, missing renderer, expired Hermes sign-in or sync conflict. Recover through Sources or Devices. **Next message failed** simulates a proven failure before transmission, so Retry is safe.
- **More → Settings** covers account, tiers, appearance, voice, notifications, local data, export and sponsorship. Switch to Pro or Team/Enterprise to preview shared configuration and a read-only user.

## Real prototype estimate

One builder, incremental engineering hours for the two-device trial. Assumes source access, an awake Mac, a private tailnet, supported local speech models and physical devices for verification. Excludes external approvals, provider changes and production distribution. These estimates cover the reviewed handoff. Automatic cross-source commissioning and return need a separate estimate once the agent route is proven.

| Tier | Hours | Deliverable and exit check |
|---|---:|---|
| Must-have | 44–64 | Inbox and receipts, agents, chat, new task, push-to-talk and private ntfy push. Verify both source identities, one real decision per provider, a spoken message, undo, an action confirmation, delivery, retry safety and a locked notification. |
| Next | 32–50 | Hands-free live voice with interruption and recovery, pinned panels and cockpit drill-down. Test noisy input, disconnects, partial usage and stale data. |
| Later | 48–80 | Marketplace, tiers and sync trial with manifests, role boundaries, pairing, revocation and conflicts. Enterprise identity and production hosting need separate validation. |

For the trial only, deliver an Android APK, a macOS Flutter app and a local Dart bridge started with `dart run bin/bridge.dart` from its directory. Use loopback on Mac and private Tailscale Serve HTTPS on Android. Keep the product’s shared Rust core and native screens as specified in ADR 0001.

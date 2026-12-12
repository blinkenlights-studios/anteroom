# One queue, two real decisions

**Pick Anteroom.** Put one Infinitary card and one Hermes approval on both screens. Answer the card on Android. The Mac should show its receipt and leave the Hermes question exactly where you were reading it.

## What I’d borrow

- Stitch `phone-1` shows question, source and state together. `inbox-1` keeps the queue beside the inspector. Keep the black panels and cyan selection. Lose the clipped filters and tiny labels. Let questions wrap where `phone-3` cuts them off.
- Hermes Conduit’s gold highlight, two-line phone previews and persistent desktop sidebar make chats easy to revisit. Borrow that spacing. Its bot rail and chat titles make me hunt for decisions. Conduit Mobile’s Bots, Rooms and Conversations split attention further.
- Follow Kyllene’s Android panel with the reason and command above Deny and Allow once. Hermex puts five choices, including Always allow, within thumb range. Drop the broader grants and Hermes WebUI’s third pane of files.

## The smallest useful loop

1. **Needs you** mixes pending asks, soonest known expiry first, then oldest waiting. Show agent, project or session, age and each source’s last refresh.
2. Open the same Flutter detail as an Android sheet or Mac inspector. Show the exact ask, evidence and known timeout consequences. Preserve Infinitary’s buttons, multi-selects and write-ins. Require the full Hermes command. Leave incomplete, redacted or unsupported asks in the original app.
3. Review action and recipient, then confirm as President. No default, swipe or bulk action. Show “Decision accepted” only on source confirmation. The work itself may still fail.

Refresh on open, resume, pull and every few seconds while visible. Skip chat, dashboards, voice, push, offline sends and a separate sync service.

## One bridge on the Mac

A Dart process under the President’s login can share Flutter’s row model and outlive the Mac window. Expose only list, detail and decide.

- **Infinitary.** Run the fixed `infinitary-axi` executable directly with argument arrays. Take a watch cursor, read `card list --json` up to the full count, then `card show <id> --full --json`. Treat `watch --only cards --after <cursor> --json` as a reason to reread.
- Recheck the offer. Use `card act <id> <action> --version <v>` with the original version and repeated `--answer name=value`. Refuse unversioned cards. The [captain CLI](https://github.com/infinitary-labs/infinitary-apps/blob/c9229d1e0a6e202b149d770233681644d402ceb4/docs/axi-commands.md#L179-L202) acts as the person and marks the press “From infinitary-axi”.

- **Hermes v1.0.2. Leave port 8642 off initially.** Its [run API](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/platforms/api_server_authority_runs.py#L52-L135) looks up API-owned runs. For a known run, GET `/v1/runs/{id}` returns pending controls and POST `/v1/runs/{id}/approval` takes `request_id`, `execution_generation` and `choice`. That won’t discover existing Webapp asks.
- Use the existing Webapp over Tailscale. With the President’s login, get a [one-use ticket](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/hermes_cli/web_routers/webapp.py#L330-L355) via `POST /api/webapp/socket-ticket?socket=gateway`. Connect to `/api/ws` and poll [`session.active_list`](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_active_list.py) over JSON-RPC for waiting sessions.
- [`session.resume`](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_controls.py#L817-L862) with `omit_messages=true` subscribes and returns prompts. Keep only approvals. Track [`approval.request` and `approval.settled`](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_pending_controls.py#L19-L112). Rebuild from snapshots after reconnect.
- On that [subscribed connection](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_authority.py#L1414-L1434), send [`approval.respond`](https://github.com/NousResearch/hermes-agent/blob/v1.0.2/gateway/session_controls.py#L1142-L1146) with `session_id`, `execution_generation`, `prompt_id` and offered `choice` of `once` or `deny`. Only `resolved` confirms our answer. `already_resolved` means someone got there first.

## Real buttons change the risk

- Mac app via loopback, Android via [Tailscale Serve HTTPS](https://tailscale.com/docs/features/tailscale-serve) to the same loopback listener. No Funnel or shell proxy. Restrict grants to the President’s devices. Require a revocable credential in secure storage per device, even locally. Keep Hermes login on the Mac. Never log bodies, arguments or credentials.
- Validate IDs, typed answers and offered actions server-side. Before calling either source, atomically claim the exact source, session, request and revision in SQLite. Record the authenticated President, device, reviewed payload hash, operation ID and result. Refuse competing taps, changed payloads and stale or expired offers.
- On timeout after sending, show **Outcome unknown** and reconcile by reading. Never replay. If the Mac sleeps, both feeds go stale on Android. If one source fails, disable its buttons and keep the other usable. Never show “All clear” on a partial read.

## What the President needs to provide

Keep the Mac awake with Infinitary running and its command integration enabled. Authorize the phone for Tailscale and APK installation, allow private HTTPS, and sign the bridge into the intended Hermes profile with manual approvals. Supply one harmless real ask per source.
Verify who each source records. A bridge receipt can name the President, but Hermes may record a profile identity. If attribution or the live subscription fails, keep that action in the source and call the trial incomplete.

On this Apple Silicon Mac, Flutter Doctor passed Nix Flutter 3.50.1 and Android SDK 36.1.0. adb 37.0.0, Java 21 and CocoaPods 1.17.0 are present. Xcode 27.2 needs first-launch components. Finish setup in Xcode and rerun Doctor.
Local CLI help and list returned `NO_CHANNEL` in the sandbox. Card shape and attribution are based on published source. No buttons pressed or VM contacted.

## One builder, roughly 12–18 hours after access

1. **2–3 h** — Finish setup, read a live card and find a pending approval from an already running Hermes session. Verify reconnect.
2. **4–6 h** — Wire the private bridge, both decision paths and SQLite claims.
3. **4–6 h** — Build the queue, inspector, sheet and receipts. Install on both devices.
4. **2–3 h** — Have the President answer one harmless ask on each device and inspect both native records. Try simultaneous taps, a changed offer and Mac sleep. Check for duplicate presses and false success.

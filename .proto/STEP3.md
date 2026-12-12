# Step 3: the final, fully featured mockup (from the admiral, for the President)

The President reviewed `mockup/index.html` (it's live as a private artifact). Their feedback: inbox-only is half the product. They now want the **absolute final, fully featured version** of the mockups, everything Anteroom is meant to become, so we find the gaps now, before any Flutter or core work locks things in. Their standing direction: "no cuts, live voice". Don't build Flutter yet. Extend the mockup.

## Read first (all read-only)
- In this repo: `docs/vision.md`, `contracts/*.md`, `primitives/*.md`, `docs/adr/`. They are the feature list. Every contract and primitive should end up visible somewhere on screen, or appear in GAPS.md.
- The design system and screens the President already saw: `/Users/Shared/mac_pixels_shared/handoffs/anteroom-design-system-2026-12-10/` and `anteroom-reference-screens-2026-12-10/` (with its index.md). Keep the black, sleek sci-fi look.
- The exec cockpit pack: `~/Downloads/executive-factory-cockpits-v2/` (the President's own work; use it as input, not as a spec).

## The mockup: same offline rules, shared fake state, no external resources
You may split it into several HTML files under `mockup/` with a shared nav if one file gets too big. Keep `index.html` as the entry point.

**Talk and start (round 2 asks)**
1. **Agents directory:**
   - Infinitary: the first mate (orchestrator) at the top, then crews and tasks by project (fake ANT, CITY, CHAT), each with its state: working, waiting, stuck on limit, done.
   - Hermes: its sessions and profiles.
   - Search, filter, sort and groups.
2. **Thread / chat with one agent:**
   - history, with asks inline as cards you can answer in place;
   - composer, attachments, streaming replies;
   - which agent and source you're talking to;
   - delivery state: sending, delivered, failed with retry.
3. **New task composer** from anywhere (floating + on Android, ⌘N on the Mac):
   - target: a first mate for a project, a specific crew (steer), or Hermes (new or existing session);
   - type or dictate;
   - preview who gets what, send, receipt.
4. **Voice:**
   - push-to-talk dictation with a live transcript, edit, send;
   - **live voice**: hands-free full screen, waveform, both sides' rolling transcript, interrupt, mute, end, and which agent is listening;
   - states: mic permission, no network to the bridge.
5. **Push:**
   - a lock-screen preview on Android and a Mac banner, with quick actions (open; Allow once / Deny on a simple Hermes approval, still through review);
   - settings: which agents may notify, urgency, quiet hours;
   - self-hosted ntfy over Tailscale, with a small "how it works" note.

**The rest of the full product**

6. **Orchestrator slot:** any agent can be chief of staff (ours, Hermes, an Infinitary first mate, others). Show how you pick it and swap it.
7. **Native rich responses:** an agent's own rich output rendered natively through a render contract, e.g. an Infinitary card with its actions. Show the fallback when a renderer is missing.
8. **Panels:** "ask for any panel". You ask in words and a panel appears and is pinned (like Infinitary's personal panels), e.g. "PRs waiting on me" or "crews stuck on quota".
9. **Exec cockpit:** KPIs across agents and projects (asks waiting, time to answer, crews busy or stuck, spend and quota), with drill-down to a list and then to one item.
10. **Devices and sync:** this device's record, other paired devices (Mac, phone, Linux box), what's synced and when, a pairing flow (QR or code), and a lost-device revoke.
11. **Grants and policy:** what each agent may do without asking, what always needs review, and an audit log/journal of every decision and reply, searchable.
12. **Sources and adapters:** add or remove a source (Infinitary, Hermes, others greyed out "coming"), its health and capabilities, and re-auth.
13. **Marketplace skeleton:** plugins, skills, agents and themes; browse, details, install, and "what this can access".
14. **Tiers:** Personal, Pro (several users, shared config) and Team/Enterprise (SSO, bring your own agents, on-prem). Show what changes on screen for each, e.g. a user switcher and team roles. No pricing.
15. **Onboarding:** first run, connecting the first source, pairing a phone, and the empty states.
16. **Global search and command palette** (⌘K): asks, agents, threads, panels and settings.
17. **Settings:** account, appearance and themes, voice, notifications, privacy and local data, export, and about/donate (Ko-fi or GitHub Sponsors).
18. **Demo menu edge states:** add agent offline, message failed, voice can't hear, notification while locked, sync conflict between two devices, source auth expired, renderer missing, and over quota.

Mac and Android layouts for each, side by side or with a toggle, like now.

## Write `mockup/GAPS.md`: the point of this round (no more than about 80 lines)
- **Coverage table:** every contract and primitive in the repo → the screen(s) that show it, or "not shown" with why.
- **Gaps:** features on screen that no contract or primitive covers yet, and contracts with no screen. Each in one line, with a suggested home (new contract, extend X, or drop).
- **Not possible with today's sources:** what Infinitary (`say`, `task steer`, `task list`, `card list`, its API) or the Hermes v1.0.2 Webapp gateway can't do yet. Cite the source file like you did before.
- **Hard questions:** up to 10 product questions the President must answer, each with your pick.

## Update `FLOWS.md` (no more than about 80 lines)
- Flows for: find an agent; message the orchestrator; a new task by voice; a live-voice session; act from a notification; ask for a panel; pair a device; install a plugin.
- For each, the real mechanism the bridge would use: Infinitary CLI and API; the Hermes Webapp gateway JSON-RPC; on-device speech-to-text first; ntfy.
- A revised **build scope** for the real prototype in tiers: must-have (inbox, agents, chat, new task, push-to-talk, ntfy push), next (live voice, panels, cockpit), later (marketplace, tiers, sync). Give hours per tier.

Keep it inside `.proto/`. No pushes. Fictional data only. Say "done" when the mockup, GAPS.md and FLOWS.md are all updated.

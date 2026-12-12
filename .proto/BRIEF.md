# Anteroom one-shot throwaway prototype: brainstorm brief (from the admiral, Vela)

You're in a throwaway worktree on branch `tracer/oneshot_app`. It is never merged. Read everything first, then give your opinion. **Don't build yet.** No pushes, no PRs, and never read or print secrets or keys.

## What Anteroom is
"One list for every agent you run: each agent's asks wait in one place until you answer." The real repo here is early: contracts (JSON schemas for relay envelope, decision, voice and sync messages, plus flow checks), a Rust workspace, and a storage spec. None of it is a usable app yet.

## The President's goal
A fast, one-shot, throwaway prototype they can use on **Android (their phone) and Mac** with real agents:
- **Infinitary** (the agent-crew app on this Mac): its "cards", which are asks and decisions with buttons.
- **Hermes** (an agent on an OCI VM, reachable over Tailscale).
Keep the machinery minimal: no specs, no CI gates, no test theatre. The point is to feel the product.

## Already decided by the President
- **Stack:** Flutter (an Android app plus a macOS app).
- **Sources:** Infinitary cards plus Hermes approvals, both from the start.
- **Answers:** real cards from the start. Buttons act for real, recorded as the President.
- **Look: still open.** Either Anteroom's own design, or modelled on the Hermes Conduit mobile and desktop apps. They want your opinion.

## Facts you'll need
- **Infinitary CLI:** `/Applications/Infinitary.app/Contents/Resources/axi-bin/infinitary-axi`. Run it with `--help`.
  - `card list`, `card show <id> --full`, and `card act <id> <action> --version <v> [--answer name=value]`.
  - `watch --only cards`, plus `api list` for the full contract.
  - The phone can't run this CLI, so a small bridge on this Mac is probably needed.
  - Please only *read* with it for now: card list and show. **Don't press any buttons.**
- **Hermes:** v1.0.2 runs on `oci-edge-01`.
  - Its Webapp is at `http://100.86.61.103:9120/` (Tailscale only). Approvals are manual.
  - Its API server (port 8642) is currently **off**. Turning it on, tailnet-only with a key, is a change the President would make on the VM.
  - Work out from Hermes's own docs or source what API the approvals would need. Don't call the VM.
- **This Mac:** Apple Silicon. Check whether Flutter, Android SDK, adb and Xcode are actually available here (`which`, `flutter doctor` if present). Other projects use a nix-provided Flutter.

## Design material (all local)
- Anteroom design notes, design pass and mockups: `/Users/cassie/workspace/admiral_lavish/anteroom-design-30c84ad5/`. See `design-notes.md`, `design-pass/`, `mockups/`, `features.md`, `comparison.md` and `exec-views.md`.
- Reference screenshots of other tools: `/Users/Shared/mac_pixels_shared/handoffs/anteroom-reference-screens-2026-12-10/`. Each folder has an `index.md`. For this question, look closely at `hermes-conduit/`, `conduit-mobile/`, `hermex/`, `kyllene/` and `hermes-webui/`.
- Contracts in this repo: `contracts/` (what an "ask" and a "decision" look like in the real design).

## What I want from you
Write it to `.proto/OPINION.md` (keep it under about 80 lines), then say "done" in this pane:
1. **Look:** Anteroom's own design or Conduit-like? Give pros and cons and your pick, based on the actual screens you looked at.
2. **The smallest prototype worth trying:** screens, flows, and what to leave out.
3. **Architecture:** the Flutter app, the bridge on the Mac (language, how it reads and acts on Infinitary, how it reaches Hermes), and how the phone reaches the bridge.
4. **What it needs from the President**, and from this Mac (toolchain gaps).
5. **Risks**, especially from acting on real cards from the start, and how to keep the bridge safe on the tailnet.
6. **A rough plan:** steps and time, as a single builder.
Push back on anything in this brief you think is wrong.

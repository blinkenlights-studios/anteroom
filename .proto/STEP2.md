# Step 2: clickable HTML mockup first (from the admiral, for the President)

The President read OPINION.md. Before any Flutter build, they want to **see what we'll get**: a clickable HTML mockup of the screens and flows. Don't start the Flutter app or the bridge yet.

Decided:
- The look is Anteroom's own design, borrowing only layout ideas from the reference screens, as you proposed.
- You (Astra xhigh) will build the whole prototype later.
- Xcode first-launch is done: the President ran it, and it installed fine.

## Make
`.proto/mockup/index.html`: a single self-contained file (inline CSS and JS, no network, no external fonts or CDNs) that opens straight in a browser.
- **Two frames side by side:** an Android phone (about 412×915) and a Mac window (about 1280×800). They share one fake state, so answering on the phone updates the Mac view live.
- **Realistic fake data:** about 6 asks. Mix 3–4 Infinitary cards (a decision with 2 buttons and a recommended one, one with a multi-select question, one with a write-in, one "standing still" card) with 2 Hermes approvals (a shell command with its reason, choices Allow once / Deny). Use plausible text from this fleet (PR reviews, a fix round, an npm command). No real ids, secrets or emails.
- **Flows to click through:**
  1. The "Needs you" list (sorted by the soonest expiry, then oldest), each row showing its source, agent and age.
  2. Open the detail: a sheet on the phone, a side panel on the Mac.
  3. Review, then confirm, then "Decision accepted" (after a fake short delay).
  4. Edge states, reachable with a small "demo" toggle: **Outcome unknown** (timeout); **Already answered elsewhere**; **Card changed, reload**; **Hermes offline**, where its rows are greyed and Infinitary still works; and an empty state that never claims "All clear" when a source is down.
  5. A small receipts view: what was answered, where and when.
- **Look:** use the Anteroom design material in `/Users/cassie/workspace/admiral_lavish/anteroom-design-30c84ad5/` (`design-notes.md`, `design-pass/`, `mockups/`). Name the colours and type you took from it in a comment at the top. Keep it readable: wrap long questions and use no tiny labels.
- Also write `.proto/mockup/FLOWS.md`, no more than 40 lines: each flow as steps, plus the list of what the real build will deliver (APK, macOS app, bridge, how you'll start it) and what is out of scope.

Keep everything inside `.proto/`. No pushes. Say "done" in this pane when both files are written.

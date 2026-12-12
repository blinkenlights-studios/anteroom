# Step 5: mockup round 4, chief-first (from the admiral, for the President)

The President read DISCUSSION.md and agrees with your model. Their answers to your 7 questions:
1. **One chief across all projects.** Yes.
2. **First workflow:** the first mate plus one Hermes handoff is fine. The upload fix remains a fictional demo.
3. **Workers commission each other:** yes, they can (not only share evidence). The chief still sees it in the goal thread.
4. **Infinitary keeps full autonomy.** Remove nothing.
5. **Push-to-talk and the confirm dialog** (the admiral's pick): a spoken *message* sends on release with the 3 s undo. A spoken *action* that Anteroom itself would execute (approve, deny, card action) gets the same confirm dialog as live voice.
6. **Swapping chiefs:** work stays with the old chief. The old chief can hand over, or the new chief can ask for a handover. Defer the handover screens; just show that open goals stay with their original chief.
7. **A separate review stack for finished work: open.** The President says the bigger problem is seeing what was completed at all, maybe with some project-management help later. Add one small "Done" or "Completed" view per goal to the mockup. Note in GAPS.md what a later project-management layer might need.

## Change the mockup (same file, same offline rules, fictional data)
Follow DISCUSSION.md § The next screens, plus:
- **Nav:** Agents · Inbox · Cockpit · Panels · More. Open on Agents.
- **Agents:**
  - One large chief panel on top: source, scope, latest summary, message field, attachment, hold-to-talk, and a Live call.
  - Below it, a collapsible tree: project → goal → task → worker, with state and last update.
  - Tapping a worker shows its evidence and thread, plus an explicit Steer. The main composer stays addressed to the chief.
  - On the Mac: the tree on the left, the chief conversation beside it. On Android: the composer within thumb reach.
- **Goal threads:**
  - Open one goal and show its private thread: the chief's delegation, workers' messages to each other (including one worker commissioning another), findings and an escalation.
  - Show the consolidated result the chief returns.
  - Show "Pause delegation".
- **Inbox:**
  - Opens as a card stack: one full card, the next card's edge visible, and a position count.
  - A Stack / List switch keeps the focused ask.
  - One filter button reveals filter (agent, project, state), sort (deadline, age, agent, project) and group (agent, project, task tree). Show a count and Clear only when filters apply.
  - The chief's recommendation shows beside the original ask.
- **Completed:** a per-goal view of what got done, with links to the evidence, reachable from the goal and the chief panel.
- **Voice:**
  - Push-to-talk sends on release, then shows "Sent · Undo 3 s".
  - A spoken action opens the confirm dialog.
  - Live voice proposes an action, and an on-screen Confirm executes it.
- **Notes vs asks:** an info-only card (an FYI note) is not an ask. Show notes in the chief's summary or a Notes filter, never as "Needs you". The core tracer found 14 live notes that it was counting as questions.

## Then update
- `GAPS.md`: the agent-message contract (goal threads, commissioning), Pause delegation, a notes kind, the "completed" view and what a later project-management layer might need. Keep the 80-line cap; trim older items if needed.
- `FLOWS.md`: one end-to-end flow for the first real workflow: the President → chief (first mate) → an Infinitary crew plus one Hermes session → a Hermes command approval reaches the Inbox once → the chief reports once. Name the real mechanism for each hop and what's missing today.

No pushes. Say "done" when the mockup, GAPS.md and FLOWS.md are updated.

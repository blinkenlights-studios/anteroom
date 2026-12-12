# Step 4: discussion before the next mockup (from the admiral, for the President)

The President reviewed the full mockup and GAPS.md. **Don't change the mockup this round.** Write `.proto/DISCUSSION.md` with your views, proposals and questions back. A new mockup comes after the President answers.

## The President's answers to your 10 decisions
1. **One owner.** Other devices are read-only until granted. Yes.
2. **Live voice can trigger actions**, behind an on-screen confirmation dialog to start with.
3. **Push-to-talk sends on release.** No draft step by default.
4. **Chatting with an active crew:** yes (Steer).
5. **What a chief of staff may do:** whatever is granted to the running agent. Infinitary starts with full autonomy, so in that case full autonomy.
6. **Locked phone:** hide details and reload after unlock. Yes.
7–10. No change asked; your picks stand unless the discussion below changes them.

## The President's queries
**Orchestrator / chief of staff: "we haven't nailed it yet."**
- The chief should be a real orchestrator. It delegates, and it handles the tasks and agents under it.
- The President talks to **one** orchestrator. The orchestrator:
  - talks to the other agents;
  - resolves what it can;
  - brings up only what it couldn't resolve or lacks the authority for.
- Agents should be able to talk to each other inside Anteroom. Do we need channels, like Slack channels or Buzz rooms?
- **Study how others do it:**
  - Infinitary's orchestration, i.e. how the first mate spawns crews and turns their results into cards (read the source you cited in GAPS.md);
  - Claude's newer projects / multi-agent ("Duet") orchestration, if you can find public docs;
  - any others worth knowing.

  In both Infinitary and Claude, the orchestrator spawns a task or thread to a new agent and brings back a card or a consolidated response.

**Navigation**
- Agents moves to the first tab.
- With an orchestrator set (e.g. the Infinitary first mate), Agents shows **one orchestrator on top**. It gets a way to message it: text box, file attachment, push-to-talk and a live call.
- The other agents sit under it: smaller, as a tree or a similar view.

**Inbox**
- Offer view choices: a **stack of cards** view, with a toggle to a **list** view.
- Add filters, sort and grouping: by agent or project, or a tree view.
- Keep these unobtrusive. Show them only when needed, e.g. behind a filter button or menu.

## What to write in DISCUSSION.md (about 100 lines at most)
1. **Orchestrator model:** how Infinitary (cite the source) and any others you find really do delegation, agent-to-agent talk and consolidation. Then propose a model for Anteroom:
   - What does Anteroom own, and what does the chief agent own?
   - Is the chief always an external agent, or can Anteroom's own core play the part?
   - What happens when the chief is Hermes, or a mix of sources?
2. **Agent-to-agent messaging and channels:** do we need them? What would a channel be? How does it fit with the relay and journal contracts? What's the minimum?
3. **Authority under answer 5:** what full autonomy means once the chief can act for the President. Name the risks plainly, and say what must still always reach the President.
4. **Answers 2 and 3:** what changes in the contracts (voice-input, ADR 0006) now that voice can act and push-to-talk sends on release. Include the safety net you'd want (undo window? confirm dialog?).
5. **Nav and inbox:** a sketch in words (or ASCII) of the Agents-first layout with the orchestrator on top, and of the inbox card-stack and list views with hidden filters, groups and tree.
6. **Questions back to the President:** 5 to 8, each with your pick first.

Read-only research is fine. No code, no mockup edits, no pushes. Say "done" when DISCUSSION.md is written.

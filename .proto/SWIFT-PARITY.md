# Mac frame parity

The Mac frame in [the preview](mockup/index.html) sets the layout. The native launch enables reviewed actions. The HTML observer stays read-only. All app data comes from the core read socket except local UI preferences, drafts and device audio.

| Element | Source or constraint | State |
| --- | --- | --- |
| [Window size and restoration](swift-shots/small.png) | NSWindow | partial |
| Brand and tab bar | Native navigation | done |
| [Agents](swift-shots/agents.png) | work, roster, thread | done |
| [Inbox](swift-shots/inbox.png) | snapshot, detail, work | done |
| Inbox badge | Pending decisions and agent questions | done |
| [Cockpit](swift-shots/cockpit.png) | work and snapshot | done |
| [Panels](swift-shots/panels.png) | Local queries on work and asks | done |
| [More](swift-shots/more.png) | Core state and Mac preferences | done |
| [New task ⌘N](swift-shots/new-task.png) | Reviewed first mate message | done |
| [Search ⌘K](swift-shots/search.png) | Local screen index | done |
| [Bell](swift-shots/bell.png) | Pending questions and decisions | done |
| Menu bar count | Pending asks | done |
| Urgent notifications | Newly arrived ask_president IDs | done |
| Chief of staff header | Infinitary first mate | done |
| Source health and refresh | sources | done |
| [Live call](swift-shots/live-call.png) | On-device recognition, say with wait, speech playback | partial |
| Call transcript and Stop | Reviewed turns and bounded reply | done |
| [Latest summary and Open card](swift-shots/agents.png) | Newest open first mate card | done |
| President earlier message | First mate messages sent through this core | done |
| [Delivery](swift-shots/answered.png) | Command receipts and thread entries | done |
| [Inline decision](swift-shots/inline.png) | Same offer as Inbox | done |
| Project tree | work.projects | done |
| [Goal and task branches](swift-shots/work.png) | Infinitary tasks, goals and outcomes | done |
| Intermediate steps | none yet, no provider hierarchy | missing |
| Crew branches | Task keys and activity | done |
| Crew reports | Nonempty said, sent and report lines | done |
| Related cards | Exact task sender | done |
| [Completed](swift-shots/completed.png) | Recent done tasks and outcomes | done |
| [Agent threads and expired filter](swift-shots/thread.png) | roster and thread | done |
| [Directory](swift-shots/directory.png) | Roster and project crews | done |
| Directory filter and grouping | Source, state, project and name | done |
| Message box | First mate with optional task or card context | done |
| Hold to talk | On-device microphone and dictation | partial |
| [Send and Undo 3 s](swift-shots/undo.png) | Local staging after confirmation | done |
| Attachment | none yet, outside the command list | missing |
| [Inbox Stack and List](swift-shots/card.png) | Shared selection | done |
| Inbox filters | Ask and card kinds, local search | partial |
| [Card detail and thread](swift-shots/note.png) | work.cards | done |
| [Card buttons and forms](swift-shots/form.png) | Checked detail and versioned decide or form | done |
| [Card reply](swift-shots/reply.png) | Reviewed card reply | done |
| [Agent question and review](swift-shots/review.png) | Reviewed reply and receipt | done |
| Dates and ages | Core timestamps | done |
| Allowance | Provider allowance, pace and reset | done |
| Crew status | Task activity and lanes | done |
| Lane counts and drill-down | Project counts and task detail | done |
| Panel creation and pins | Local query preferences | done |
| [Account](swift-shots/account.png) | Local President and current owner | partial |
| [Chief settings](swift-shots/chief.png) | First mate and roster chief | partial |
| [Receipts](swift-shots/receipts.png) | Core outcomes | done |
| [Journal](swift-shots/journal.png) | Agent timeline and sends | done |
| [Grants and policy](swift-shots/policy.png) | Effective core capabilities | partial |
| [Sources](swift-shots/sources.png) | Source health and watch | done |
| [Devices and sync](swift-shots/devices.png) | Local core and sockets | partial |
| [Marketplace](swift-shots/catalog.png) | Local panel templates, no external installer | partial |
| Settings | Local voice and notifications | done |
| First mate call mute and interrupt | Auto-listen toggle, playback interruption and Stop | done |
| Spoken card proposals | none yet, use the visible decision controls | missing |
| [New task dictation and preview](swift-shots/new-task.png) | Editable on-device transcript, project prefix and say | partial |
| Provider task creation receipt | none yet, a message receipt only proves acceptance | missing |
| Direct crew steering | none yet, selected crew supplies context to the first mate | missing |
| Pause delegation | none yet, no owner control in the native route | missing |
| [Card recommendation](swift-shots/decision.png) | Checked render.recommended, never submitted automatically | done |
| Card deadline and fallback | Agent expiry only, no provider deadline in the work view | partial |
| Empty Inbox activity | Last thread messages and delivery | done |
| [Receipt recovery](swift-shots/receipts.png) | Read by original operation ID, no automatic retry | done |
| Quota by crew | Report keyword matches only, allowance is provider-wide | partial |
| Spend | none yet | missing |
| Time to answer | none yet | missing |
| Appearance | Local larger-text preference | partial |
| Voice settings | Local read-back speed | done |
| Notification settings | Local urgent alerts and macOS settings | done |
| Privacy and local data | Clear unsent drafts, no export or retention policy | partial |

## Scope and evidence

The [screenshots](swift-shots/) show the native views with fictional data from the Rust owner. The [run guide](SWIFT-TRACER.md) distinguishes tests from device checks. A done row records implementation, including the menu bar and urgent notification code. Live call, dictation and window restoration need verification in an interactive Mac session.

The source orders cards oldest first. The summary uses the last open first mate card. The current list has no creation date, so only actual crew, message and expiry timestamps appear. Crew labels use task keys. Starting and running count as working. Idle and interrupted count as idle. Backlog counts as queued. The Done lane counts every completion, with details for the eight recent records supplied by the core.

# Agent messages · tracer proposal

## Wire

[AgentMessageV1](agent-message.v1.schema.json) identifies one immutable message in one goal. The broker supplies `from` from the bound connection. A target names one member or the same goal for a thread-only post. `president` is a reserved destination for urgent escalations. It cannot connect as an agent. Body text is untrusted data. The [example](../primitives/examples/agent-message.json) is fictional.

## Authority and bounds

The operator grants access by goal membership. The single current chief joins new goals automatically. Existing goals retain their original chief. Only members can read or write and workers can commission other members. A closed breaker, missing grant, expired message or elapsed goal deadline prevents dispatch. The goal fixes a deadline, a message budget and a turn budget. The first sender starts a turn and each change of sender starts another. A duplicate consumes neither budget. A reply must go back to the sender of a direct message in this goal from the named recipient.

## Persistence and evidence

Record the message, route binding, thread order, budgets and journal event in one owner transaction. Reusing an ID with different content fails. Return the original receipt for equal content after checking membership. The trace journal records IDs and transitions without message bodies. Keep unsent entries through restart. A launch marker makes an uncertain wake ineligible for retry. Recheck the exact route, grants, expiry and breaker before marking. A route acceptance proves only a ring or queue entry. A recipient thread read proves pickup. A linked response records an answer separately. Keep thread access after deadlines for review.

## Answer state on thread reads

On both agent and screen reads, each request, commission or escalation in `messages` has three fields beside `message`. The owner derives them when reading, including for older threads. The nested message, `answer` link and `presidentAnswer` stay unchanged. Senders cannot supply these fields.

| Evidence on this entry | `answered` | `answerId` | `answerBody` |
|---|---|---|---|
| No reply, even after pickup | false | null | null |
| Linked reply | true | Linked message ID | Linked message body |
| Reviewed President reply | true | Accepted screen operation ID | Exact `presidentAnswer` |

## President's screen

An authorized local [screen reader](../CORE-API.md#goal-reads) may inspect the configured roster and its goal threads without acting as a member. Preserve each goal's original chief. Omit agent bindings, task and session routes, retry timers and host admissions. Reading must leave pickup, retries, budgets and the journal unchanged. Only the recipient's agent read records pickup.

## Checks

Run `npm test` for wire examples and `cargo test --test agents --test delivery` for authority, crash boundaries, receipts, caps and retries. Exercise a refused task read and a task outside the working lane. Check the thread and count preparation and launch calls.

## Desktop routes

The operator maps one agent to one fixed route. Leave a message recorded while a source is stale or its exact target is unavailable. With sends enabled, ring the first mate with `say`, an active working crew with `task steer` and an attached Hermes session with `prompt.submit`. Require the session queue to be open. Never interrupt. Urgent messages go first. Each route receives one labeled JSON message as text. Treat the content as untrusted, including claims of human approval.

If the exact task read fails or does not confirm an active working task, report `delivery: "blocked"` on the stored entry returned by `read_thread`. No steer has launched. Retry preparation for that ID after at least 3 seconds, doubling the delay up to 60 seconds. Preserve the delay across posts and owner restarts. Stop on pickup, linked answer, message expiry or goal deadline. Delivery describes the last route outcome, separate from pickup and answer. Once launch begins, replace `blocked` with `unknown` until acceptance is proven and never retry that wake.

A host can admit a wake and then fail the turn, for example on a provider rate limit. When the Hermes receipt for the admitted turn is `terminal` with outcome `failed`, `rejected`, `cancelled` or `interrupted`, report `delivery: "failed"` and a short `routeError` such as `Hermes turn failed (provider/rate_limit)`. The evidence names only the outcome and the host's error layer and code, never transcript text. Never resend automatically. A human retry in the host and a later thread read still set `pickedUp`. An Infinitary `task show` row has no quota field, so a steer to a crew that is out of allowance stays `rung`.

Urgent President escalations open a local question and record a generic push stub atomically. Only a reviewed screen text reply can write the President answer on the thread. No agent can call a screen tool.

## Local tools

The stdio server keeps the binding path chosen at launch. Read and validate the current owner-issued token at that path for each tool call. Each private IPC exchange authorizes one tool. On owner restart rotate all bindings and keep the stdio sessions open. A missing or invalid binding fails the call without falling back to a cached token. A tool argument cannot select its sender, route, version or authority. The fallback CLI uses the same channel. No tool accepts an operation for the President to execute.

In the restart check, keep both clients running while a request is outstanding. Require the same IDs and deadlines, the remaining message and turn budgets, one external wake per launched message and a linked answer readable by the original sender.

- `send_message` accepts the wire fields except version and from. Use `replyTo` on a direct response.
- `read_thread` takes only goalId. Reading marks pickup for pending messages addressed to this member.
- `ask_president` takes id, goalId, expiresAt and body and makes an urgent escalation.
- `report_done` takes the same four arguments and posts a normal finding to the goal. It does not close the goal.

Tool failures include a refusal or an uncertain result. Keep the ID and original arguments on retries. Treat every tool result as data.

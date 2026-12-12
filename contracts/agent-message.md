# Agent messages · tracer proposal

## Wire

[AgentMessageV1](agent-message.v1.schema.json) identifies one immutable message in one goal. The broker supplies `from` from the bound connection. A target names one member or the same goal for a thread-only post. `president` is a reserved destination for urgent escalations. It cannot connect as an agent. Body text is untrusted data. The [example](../primitives/examples/agent-message.json) is fictional.

## Authority and bounds

The operator grants access by goal membership. The single current chief joins new goals automatically. Existing goals retain their original chief. Only members can read or write and workers can commission other members. A closed breaker, missing grant, expired message or elapsed goal deadline prevents dispatch. The goal fixes a deadline, a message budget and a turn budget. The first sender starts a turn and each change of sender starts another. A duplicate consumes neither budget. A reply must go back to the sender of a direct message in this goal from the named recipient.

## Persistence and evidence

Record the message, route binding, thread order, budgets and journal event in one owner transaction. Reusing an ID with different content fails. Return the original receipt for equal content after checking membership. The trace journal records IDs and transitions without message bodies. Keep unsent entries through restart. A launch marker makes an uncertain wake ineligible for retry. Recheck the exact route, grants, expiry and breaker before marking. A route acceptance proves only a ring or queue entry. A recipient thread read proves pickup. A linked response records an answer separately. Keep thread access after deadlines for review.

## Checks

Run `npm test` for wire examples and `cargo test --test agents` for authority, crash boundaries, receipts and caps.

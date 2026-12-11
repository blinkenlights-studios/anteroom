# Core-to-core sync

> The Rust core must pass these.

## What crosses

A read-only copy of events and rows moves between cores with a cursor for each owner.

## Status and evidence

Design-only specification. The version 1 schema and examples are validated by `npm test`; no runtime implementation is included in this change.

## Who defines and implements

The owning core defines which records it exposes. The receiving core implements a read-only reader.

## Rules

- Ownership is fixed and never moves during synchronization.
- Copies may lag; they never become authoritative because they arrived later.
- Event order comes from `ownerSequence` within the same authoritative `owner`, not wall-clock timestamps or revision values.
- A cursor records the last validated sequence for its owner; sequences from different owners are independent.
- A replica cannot answer on behalf of the owner.

## Refusals and failure

The receiving core marks an unavailable or incomplete copy stale. It refuses an answer when the owner is offline, the event is contested, or the event was already answered.

## Versions

The sync protocol and event formats are versioned separately. The version 1 sync message must pass [sync-message.v1.schema.json](sync-message.v1.schema.json) and the following semantic checks; schema validation alone does not enforce these relationships:

- Every event has the message `owner` and a distinct `id` within the message. Event `ownerSequence` values strictly increase, and the last equals `cursor` when events are present.
- Each item must match a carried event on `source`, `account`, `object`, `occurrence`, and `revision`. An item without such an event is invalid, including when the event list is empty. Any event kind may match; this identity match does not prove the row's contents or assert that `askId` equals `occurrence`. Revision equality is required for the match, not a shared global counter.
- An empty event list may carry no items; its cursor must equal the receiving core's previously validated position for that owner. The receiver must supply that position when validating an empty message; without it, the message cannot be validated.

Implementations must reject messages that fail either the schema or these semantic checks. The shared conformance fixtures include schema-valid messages that must be rejected by the semantic checks.

## Checks

A future behavioral suite must verify stale copies, duplicate copies, owner refusal, and competing answers without relying on synchronized clocks.

## Related contracts

[Transport](transport.md), [decision channel](decision-channel.md).

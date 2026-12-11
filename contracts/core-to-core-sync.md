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

The sync protocol and event formats are versioned separately. The version 1 sync message is defined by [sync-message.v1.schema.json](sync-message.v1.schema.json), which binds `owner` and `cursor` to the carried `events` and `items` so every carried event matches `owner`, advances `ownerSequence`, and ends at `cursor`.

## Checks

A future behavioral suite must verify stale copies, duplicate copies, owner refusal, and competing answers without relying on synchronized clocks.

## Related contracts

[Transport](transport.md), [decision channel](decision-channel.md).

# Intake and journal

> The Rust core must pass these.

## What crosses

An enrolled source provides a structured observation. The core records a versioned event with a kind, source, authoritative `owner`, `ownerSequence`, identifiers, and revision.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines the event schema. Each source adapter implements the reader and journal format it owns.

## Rules

- Adapters report observations; they do not infer questions from transcript text.
- Unavailable data is stale, never empty, and cannot resolve an event.
- Replaying an event with the same identifiers is idempotent.
- Persist the normalized event before making an external call.
- Reject or omit fields the versioned event format cannot represent; do not silently reinterpret them.
- Every event's nonnegative `ownerSequence` orders its authoritative owner's journal; wall-clock time and revision do not establish event order.
- A journal cursor proves continuity only for the prefix the reader has validated.

## Refusals and failure

A gap, invalid record, or unenrolled source cannot create a fresh answerable event. Preserve existing identifiers and mark affected rows stale when continuity is unknown.

## Versions

The versioned [event primitive](../primitives/event.md) defines the event fields.

## Checks

A future behavioral suite must verify replay, deduplication, durable writes before external calls, continuity loss, and invalid or unrepresentable observations.

## Related primitives

[Event](../primitives/event.md), [source](../primitives/source.md).

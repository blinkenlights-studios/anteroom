# Core-to-core sync

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

A read-only copy of events and rows moves between cores with a cursor for each owner.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The owning core defines which records it exposes. The receiving core implements a read-only reader.

## Rules

- Ownership is fixed and never moves during synchronization.
- Copies may lag; they never become authoritative because they arrived later.
- Event order comes from the owner's sequence, not wall-clock timestamps.
- A replica cannot answer on behalf of the owner.

## Refusals and failure

The receiving core marks an unavailable or incomplete copy stale. It refuses an answer when the owner is offline, the event is contested, or the event was already answered.

## Versions

The sync protocol and event formats are versioned separately.

## Checks

The conformance suite verifies stale copies, duplicate copies, owner refusal, and competing answers without relying on synchronized clocks.

## Related contracts

[Transport](transport.md), [decision channel](decision-channel.md).

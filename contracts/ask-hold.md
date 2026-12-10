# Ask hold

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

A live request, the connection that raised it, and its exact return path are held until a decision or timeout.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core owns the hold and expiry. The source adapter observes the request and returns its result.

## Rules

- Only a request that requires a decision may hold a connection.
- The decision is bound to the live request and the connection that raised it.
- A missing reply is not approval.
- A request already handled by its source is withdrawn and cannot be answered again.
- When the core cannot safely answer, the source's own prompt remains the fallback.

## Refusals and failure

Unknown, stale, expired, or already answered requests are refused. If the source connection disappears, the request is withdrawn. If the hold expires, the source handles the request itself.

## Versions

The held request uses the versioned [ask primitive](../primitives/ask.md).

## Checks

The conformance suite verifies that a hold remains bound to one live request, that an expired or withdrawn request cannot be answered, and that loss of the core never grants approval.

## Related contracts

[Decision channel](decision-channel.md), [snapshot and cursor](snapshot-and-cursor.md).

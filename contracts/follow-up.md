# Follow-up

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

A reviewed draft and operation ID start a new turn in an idle session through a declared send route.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines the envelope and receipt. The target adapter implements the send route and its preconditions.

## Rules

- A follow-up is a new turn, not an answer to a pending ask.
- Sending requires its own grant and an exact target.
- The session must be idle and its input destination empty immediately before sending.
- The adapter reports only the delivery level it can prove.

## Refusals and failure

A busy session, non-empty destination, changed target, or unproven send route is refused. An unknown result is reconciled by operation ID and is never retried blindly.

## Versions

The follow-up request uses the versioned [draft](../primitives/draft.md) and [operation](../primitives/operation.md) primitives.

## Checks

The conformance suite verifies the exact target, idle and empty preconditions, authorization, and unknown-result reconciliation.

## Related contracts

[Reply delivery](reply-delivery.md), [adapter capabilities](adapter-capabilities.md).

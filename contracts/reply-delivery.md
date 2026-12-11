# Reply delivery

> The Rust core must pass these.

## What crosses

The exact pending question, its session and return route, a reviewed draft with revision, hash and expiry, and a unique operation ID go to the target adapter. Pickup and delivery receipts return to the core.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines the operation record and receipt. The target adapter implements the delivery route and reports only evidence it can prove.

## Rules

- Revalidate the exact target, ask, and draft immediately before sending.
- If a reviewed draft selects an option, preserve its ID in `DraftV1.choice`, `OperationV1.payload.choice`, and `OperationV1.sourceContext.answers.choice`; the operation's `draftHash` matches the draft hash.
- A wake-up signal alone proves no delivery.
- Reconcile an uncertain send by operation ID; never resend blindly.
- Use the same route that raised the ask. Never type into an unverified target.
- A source operation does not hold a request open; the source owns its own state.

## Refusals and failure

A superseded, occupied, expired, or unauthorized target is refused. A failure before transmission is a refusal, not an unknown send. A timeout or crash after launch remains unknown until read-only reconciliation proves a later level. A receipt never claims that an unobserved source action completed.

## Versions

The operation record and each adapter route are versioned explicitly.

## Checks

A future behavioral suite must verify exact-target delivery, stale draft rejection, duplicate-operation behavior, and recovery from a lost response without a second send.

## Related primitives

[Mailbox](../primitives/mailbox.md), [draft](../primitives/draft.md), [operation](../primitives/operation.md), [delivery level](../primitives/delivery-level.md).

# Operation

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What it is

An outbound action with a unique operation ID. Repeating identical bytes is idempotent; an unknown outcome is reconciled by ID, never blindly retried.

## Fields in words

The ID, action, draft hash, exact target, reviewed payload, state, and delivery level. A reply target also includes its session and return path. A source operation includes its offer, lifecycle, typed answers, review revision, expiry, and canonical hash.

## Rules

- The operation records the exact target and the payload the owner reviewed.
- A source operation binds the exact offer, lifecycle, typed answers, review revision, expiry, and canonical hash.
- A source validates typed answer values against its answer schema before an operation has an effect.
- Changes to reviewed bytes under the same ID are refused.
- An unknown result remains unknown until a read-only receipt resolves it.
- A thread reply is not proof that the underlying row was settled.

## Who creates and who reads

The core creates an operation when the owner submits an action. The core, target adapter, and screens read it.

## Machine-readable form

[operation.v1.schema.json](operation.v1.schema.json).

## Related contracts

[Reply delivery](../contracts/reply-delivery.md), [delivery level](delivery-level.md).

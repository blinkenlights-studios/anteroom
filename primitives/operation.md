# Operation

> The Rust core must pass these.

## Status and evidence

Design-only specification. The schema and example are validated by `npm test`; this change adds no runtime behavior.

## What it is

An outbound action with a unique operation ID. Repeating identical bytes is idempotent; an unknown outcome is reconciled by ID, never blindly retried.

## Fields in words

The ID, action, draft hash, exact target, reviewed payload, state, and delivery level. A reply target also includes its session and return path. Every source operation includes an occurrence and its offer, lifecycle, options, typed answers, review revision, expiry, and canonical hash. The v1 typed choice fields are `sourceContext.answers.choice` and `payload.choice`; when a draft is reviewed, its `choice` matches both. For mailbox records, those operation paths are under `record`. No other answer or payload field is inferred to be a choice, even when its value matches an offered option ID. A follow-up targets a session without an ask occurrence or source context.

## Rules

- The operation records the exact target and the payload the owner reviewed.
- Every source send binds the exact offer, lifecycle, options, typed answers, review revision, expiry, and canonical hash.
- A typed choice value stores an ID from the operation's `sourceContext.options` list.
- A source operation bound to a reviewed draft preserves its `choice` value and draft hash.
- A source validates typed answer values against its answer schema before an operation has an effect.
- Changes to reviewed bytes under the same ID are refused.
- An unknown result remains unknown until a read-only receipt resolves it.
- A thread reply is not proof that the underlying row was settled.

## Who creates and who reads

The core creates an operation when the owner submits an action. The core, target adapter, and screens read it.

## Machine-readable form

[operation.v1.schema.json](operation.v1.schema.json). Run `npm ci --ignore-scripts` and `npm test` from the repository root to validate every version 1 schema, example, and rejection fixture with the pinned AJV and fast-check dependencies.

## Related contracts

[Reply delivery](../contracts/reply-delivery.md), [delivery level](delivery-level.md).

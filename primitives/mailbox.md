# Mailbox

> The Rust core must pass these.

## Status and evidence

Design-only specification. The schema and example are validated by `npm test`; this change adds no runtime behavior.

## What it is

A durable operation record, a short wake-up signal, and an acknowledgement that delivery was picked up.

## Fields in words

The durable `record`, an optional route-specific `wakeUp` reference with its route and operation ID, and an optional `acknowledgement` tied to the operation ID.

## Rules

- The payload lives in the durable record; the wake-up signal carries only a reference.
- A duplicate wake-up is a no-op.
- A wake-up or acknowledgement reference, when present, uses the durable record's ID.
- Retry only when evidence proves pickup did not occur and a retry cannot duplicate the action.
- If pickup is uncertain, reconcile by operation ID without ringing again.
- A route without a wake-up signal starts its operation once and reads the receipt after restart.

## Who creates and who reads

The core creates one record per target. The target adapter reads it and reports the strongest evidence it can prove.

## Machine-readable form

[mailbox.v1.schema.json](mailbox.v1.schema.json).

## Related contracts

[Reply delivery](../contracts/reply-delivery.md), [delivery level](delivery-level.md).

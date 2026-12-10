# Mailbox

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What it is

A durable operation record, a short wake-up signal, and an acknowledgement that delivery was picked up.

## Fields in words

The durable record, a route-specific wake-up signal, and an acknowledgement tied to the operation ID.

## Rules

- The payload lives in the durable record; the wake-up signal carries only a reference.
- A duplicate wake-up is a no-op.
- Retry only when evidence proves pickup did not occur and a retry cannot duplicate the action.
- If pickup is uncertain, reconcile by operation ID without ringing again.
- A route without a wake-up signal starts its operation once and reads the receipt after restart.

## Who creates and who reads

The core creates one record per target. The target adapter reads it and reports the strongest evidence it can prove.

## Related contracts

[Reply delivery](../contracts/reply-delivery.md), [delivery level](delivery-level.md).

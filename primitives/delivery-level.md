# Delivery level

> The Rust core must pass these.

## What it is

The strongest evidence a send has reached so far, in order:

1. `recorded` — a durable operation record exists.
2. `rung` — the delivery route was activated.
3. `picked up` — the target acknowledged receipt.
4. `reply seen` — the source record confirms the answer.

“Sent” never means “received.”

## Fields in words

The `level` reached (`recorded`, `rung`, `picked up`, or `reply seen`) and non-empty adapter `evidence` for that level.

## Rules

Every adapter declares its maximum provable level. The core records the level as a receipt; screens never display a stronger claim.

## Who creates and who reads

The target adapter supplies evidence. The core records the receipt and every screen reads it.

## Machine-readable form

[delivery-level.v1.schema.json](delivery-level.v1.schema.json).

## Related contracts

[Reply delivery](../contracts/reply-delivery.md), [adapter capabilities](../contracts/adapter-capabilities.md).

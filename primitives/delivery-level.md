# Delivery level

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What it is

The strongest evidence a send has reached so far, in order:

1. `recorded` — a durable operation record exists.
2. `rung` — the delivery route was activated.
3. `picked up` — the target acknowledged receipt.
4. `reply seen` — the source record confirms the answer.

“Sent” never means “received.”

## Fields in words

The level reached and the adapter's evidence for that level.

## Rules

Every adapter declares its maximum provable level. The core records the level as a receipt; screens never display a stronger claim.

## Who creates and who reads

The target adapter supplies evidence. The core records the receipt and every screen reads it.

## Related contracts

[Reply delivery](../contracts/reply-delivery.md), [adapter capabilities](../contracts/adapter-capabilities.md).

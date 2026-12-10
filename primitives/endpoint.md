# Endpoint

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What it is

Where an actor can be reached: a device, account, service instance, session, pane, or thread. Endpoint identity remains separate from actor identity.

## Fields in words

Opaque identifiers for the device and account, service instance, and exact target. Concrete hostnames and personal details do not belong in public fixtures.

## Rules

- A route must match one exact session or source-provided target.
- A disagreement between identity evidence refuses the route; do not guess a replacement target.
- A changed session identifier is resolved only through recorded evidence, never by a display label alone.

## Who creates and who reads

An adapter creates an endpoint from a source observation. The core, mailbox, and screens read it.

## Related contracts

[Adapter capabilities](../contracts/adapter-capabilities.md), [reply delivery](../contracts/reply-delivery.md).

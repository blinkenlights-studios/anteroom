# Endpoint

> The Rust core must pass these.

## What it is

Where an actor can be reached: a device, account, service instance, session, pane, or thread. Endpoint identity remains separate from actor identity.

## Fields in words

Opaque `deviceId`, `accountId`, `serviceInstanceId`, and exact `targetId` identifiers. Concrete hostnames and personal details do not belong in public fixtures.

## Rules

- A route must match one exact session or source-provided target.
- A disagreement between identity evidence refuses the route; do not guess a replacement target.
- A changed session identifier is resolved only through recorded evidence, never by a display label alone.

## Who creates and who reads

An adapter creates an endpoint from a source observation. The core, mailbox, and screens read it.

## Machine-readable form

[endpoint.v1.schema.json](endpoint.v1.schema.json).

## Related contracts

[Adapter capabilities](../contracts/adapter-capabilities.md), [reply delivery](../contracts/reply-delivery.md).

# Adapter

> The Rust core must pass these.

## What it is

An integration that reads from, writes to, or confirms an action for one source and run mode. An adapter declares the capabilities it offers.

## Fields in words

Its `source` and `runMode`, declared `capabilities` (`signals`, `asks`, `sends`, and `control`), and `sendRoutes`. Each send route has `preconditions` and a `maxDeliveryLevel` it can prove.

## Rules

- A harness is an adapter, not an actor.
- A new adapter is isolated behind the declared protocol; it does not require source-specific core behavior.
- Control is off by default.
- An adapter never claims a delivery level it cannot prove.

## Who creates and who reads

A project maintainer defines an adapter for a supported source. The core reads and enforces its manifest.

## Machine-readable form

[adapter.v1.schema.json](adapter.v1.schema.json).

## Related contracts

[Adapter capabilities](../contracts/adapter-capabilities.md), [source route](../contracts/source-route.md).

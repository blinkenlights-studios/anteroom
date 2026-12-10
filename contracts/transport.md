# Transport

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

A transport connects a screen to its core or carries an authorized read-only copy between cores.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines a transport port and the messages it accepts. Each transport implements that port.

## Rules

- A local connection is the first transport; remote transport is optional.
- Reachability does not grant authority. Every device authenticates with its own identity and grants.
- A remote core uses a read-only copy unless the owner authorizes a specific operation.
- Revocation is checked at the receiving core, not inferred from network membership.
- If current trust or revocation cannot be established, the receiving core refuses remote access.

## Refusals and failure

A revoked or unverified device, unknown identity, expired grant, or unsupported protocol is refused even when the network is reachable. Loss of transport marks remote data stale.

## Versions

Each transport protocol is versioned independently from core events.

## Checks

The conformance suite verifies identity, grant checks, revocation, stale-state reporting, and refusal of writes through a read-only connection.

## Related primitives

[Device](../primitives/device.md), [source](../primitives/source.md).

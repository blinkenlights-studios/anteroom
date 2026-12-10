# Local channels

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

Local intake, decisions, and administration travel over separate channels on one device.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines and serves the channels. Source adapters use intake, trusted screens use decisions, and an owner-controlled administration interface manages enrollment and policy.

## Rules

- A source process and a decision screen never share an authority-bearing channel.
- Local channel access is restricted to the intended operating-system account.
- Intake cannot submit a decision or administer policy.
- A local path is not proof of caller identity; decisions require the trusted-screen checks in the [decision channel](decision-channel.md).

## Refusals and failure

A caller using the wrong channel or lacking the required identity is refused. If trust cannot be established, the channel grants no authority.

## Versions

Channel messages use the versioned contract for their operation.

## Checks

The conformance suite verifies channel separation, caller identity, and refusal of requests that cross channel boundaries.

## Related contracts

[Decision channel](decision-channel.md), [adapter capabilities](adapter-capabilities.md).

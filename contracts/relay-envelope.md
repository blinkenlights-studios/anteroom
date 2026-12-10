# Relay envelope

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

An approved device identity and scoped, sealed envelope enter a bounded encrypted queue with an expiry and correlated receipt.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines the envelope and receipt. The relay transports sealed bytes. The device verifies and collects them.

## Rules

- Authenticate each device and authorize both enqueue and pickup.
- Stored, displayed, and collected are separate states.
- Reconnect from a cursor and purge expired content.
- The relay holds no record and carries no commands.

## Refusals and failure

Expired content is purged. A response that arrives after its ask expires is reported as expired. An untrusted or revoked device is refused.

## Versions

The envelope version is independent of the transport.

## Checks

The conformance suite verifies encryption boundaries, expiry, authorization on both sides, cursor recovery, and that the relay cannot read or execute an envelope.

## Related contracts

[Transport](transport.md), [core-to-core sync](core-to-core-sync.md).

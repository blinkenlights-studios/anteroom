# Relay envelope

> The Rust core must pass these.

## What crosses

An approved device identity and scoped, sealed envelope enter a bounded encrypted queue with an expiry and correlated receipt.

## Status and evidence

Design-only specification. The version 1 schema and example are validated by `npm test`; no runtime implementation is included in this change.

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

The version 1 relay envelope is defined by [relay-envelope.v1.schema.json](relay-envelope.v1.schema.json), with `version`, `envelopeId`, `deviceId`, `scope`, `state` (`stored`, `displayed`, `collected`, or `expired`), nonnegative `cursor`, `expiresAt`, opaque `sealedPayload`, `receiptId`, and optional `askId`. `cursor` is an integer from zero through 9007199254740991. `expiresAt` is an RFC 3339 date-time using `T` or `t` as the separator. Collection preserves the stored `sealedPayload`, `expiresAt`, and optional `askId`. The envelope version is independent of the transport.

## Checks

A future behavioral suite must verify encryption boundaries, expiry, authorization on both sides, cursor recovery, and that the relay cannot read or execute an envelope.

## Related contracts

[Transport](transport.md), [core-to-core sync](core-to-core-sync.md).

# Device

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What it is

An enrolled device with its own identity. Enrollment, expiry, and revocation are part of the device record.

## Fields in words

Its identity, the owner who enrolled it, its mode, expiry, and revocation state. Devices are read-only first; control requires a separate grant.

## Rules

- Reading a device is not permission to make changes.
- Grants and revocations are append-only; an old copy cannot revive a revoked device.
- If a core cannot establish current trust or revocation, it refuses remote access until it can verify the device.
- Network reachability does not grant authority.

## Who creates and who reads

The owner enrolls a device through administration. The core checks it on every connection.

## Related contracts

[Transport](../contracts/transport.md), [core-to-core sync](../contracts/core-to-core-sync.md).

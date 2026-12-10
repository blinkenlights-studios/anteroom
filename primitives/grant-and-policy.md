# Grant and policy

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What it is

Authority is denied by default. A grant names the target and action it permits, and approvals are one-shot.

## Fields in words

The target, whether a request reads or changes data, where it reaches, its expiry, and whether it is revoked.

## Rules

- A send reaches only an allowlisted target.
- Writes and creates require distinct grants.
- Every request states whether it reads or changes data and the destination it reaches.
- A one-shot decision never creates a standing grant or automatic approval.
- Policy is enforced by the owner of the authority, not only by a screen.

## Who creates and who reads

The owner creates grants through administration. The core checks each grant immediately before an action.

## Related contracts

[Decision channel](../contracts/decision-channel.md), [create task](../contracts/create-task.md).

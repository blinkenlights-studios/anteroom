# Grant and policy

> The Rust core must pass these.

## What it is

Authority is denied by default. A grant names the target and action it permits, and approvals are one-shot.

## Fields in words

The `target`, `action` (`read` or `change`), `destination`, `expiresAt`, and `revoked` state.

## Rules

- A send reaches only an allowlisted target.
- Writes and creates require distinct grants.
- Every request states whether it reads or changes data and the destination it reaches.
- A one-shot decision never creates a standing grant or automatic approval.
- Policy is enforced by the owner of the authority, not only by a screen.

## Who creates and who reads

The owner creates grants through administration. The core checks each grant immediately before an action.

## Machine-readable form

[grant-and-policy.v1.schema.json](grant-and-policy.v1.schema.json).

## Related contracts

[Decision channel](../contracts/decision-channel.md), [create task](../contracts/create-task.md).

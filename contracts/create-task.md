# Create task

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

A deliberate create request carries an actor kind, account, destination, fields, preview revision, and unique command ID. The target returns an identifier or link.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines the request envelope and authorization. The target adapter implements the create operation.

## Rules

- Creating an item requires a distinct grant and a deliberate action.
- The core validates the reviewed destination and fields immediately before sending.
- Each request has an idempotency key.

## Refusals and failure

An expired grant, changed preview, or unsupported destination is refused. If the result is unknown, reconcile by command ID before deciding whether another attempt is safe; never create twice blindly.

## Versions

The create request and its receipt are versioned independently.

## Checks

The conformance suite verifies authorization, preview revision checks, idempotency, and reconciliation after a lost response.

## Related primitives

[Grant and policy](../primitives/grant-and-policy.md), [operation](../primitives/operation.md).

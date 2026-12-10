# Decision channel

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

A screen submits one explicit decision for an exact pending action. The owner returns the result.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The source defines the pending action and owns the result. The core checks authority and records the decision. The screen presents the action and the available choices.

## Rules

- Decisions are one-shot. There is no permanent allow, implicit default, or timeout approval.
- A decision is not a reply, and a missing response is not a grant.
- Intake, decisions, and administration use separate channels.
- Only a trusted screen may decide; a source process cannot approve its own request.
- The request binds the exact action and revision. The core claims it durably before launching an effect.
- Repeating an operation ID with identical bytes returns its receipt; reusing that ID with changed bytes is refused.

## Refusals and failure

An untrusted caller, stale action, changed revision, expired offer, or second competing claim is refused without effect. If the result is unknown after launch, reconcile by operation ID and never send again blindly.

## Versions

The decision envelope is versioned independently from the source action.

## Checks

The conformance suite verifies untrusted callers, stale actions, duplicate decisions, changed payloads under one operation ID, and uncertain outcomes.

## Related contracts

[Local channels](local-channels.md), [ask hold](ask-hold.md), [source route](source-route.md).

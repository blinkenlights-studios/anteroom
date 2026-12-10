# Voice input

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

A voice adapter sends `begin`, `final`, `cancel`, or `error` with an utterance identifier and field binding. Only recognized text crosses the boundary.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The host screen defines the field binding and destination. The voice adapter implements recognition.

## Rules

- The host owns the destination; the adapter owns recognition.
- A final result is editable text, never a send or approval.
- A stale binding leaves the existing draft untouched.

## Refusals and failure

An unknown or stale binding is refused without changing the draft. Cancellation and recognition errors do not submit text.

## Versions

The voice message is versioned independently from the target field.

## Checks

The conformance suite verifies field binding, editable output, cancellation, error handling, and that recognized text cannot send or approve an action.

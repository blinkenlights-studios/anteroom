# Adapter capabilities

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

An adapter declares which capabilities it offers: signals, asks, sends, and control.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines the capability vocabulary. Each adapter implements only the capabilities it declares.

## Rules

- The core calls an adapter through declared capabilities, not adapter-specific behavior.
- Every send route declares its preconditions and the delivery level it can prove.
- Control is disabled by default.
- A reader that does not declare a capability cannot be used for it.

## Refusals and failure

An undeclared capability is unavailable. A conformance test rejects an adapter that claims a delivery level it cannot prove.

## Versions

The capability manifest is versioned independently from event payloads.

## Checks

The shared conformance suite verifies that adapters refuse undeclared actions and never report a stronger delivery level than their evidence supports.

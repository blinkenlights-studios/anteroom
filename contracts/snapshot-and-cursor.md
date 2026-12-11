# Snapshot and cursor

> The Rust core must pass these.

## What crosses

A read-scoped snapshot of waiting rows and a cursor move from the core to a screen.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines the snapshot and cursor. Each screen implements a read-only view.

## Rules

- Every screen derives the same row identity from the full source, account, object, and occurrence key.
- A live observation may decorate an existing row but cannot create a durable row.
- Freshness is tracked per source. A missing or incomplete read is stale, not empty.
- The cursor records the last validated `ownerSequence` for each owner; ordering never depends on clocks, and sequences from different owners are independent.
- Filtering and display state do not change source state.
- A missing event or expired cursor triggers a full reload, never a partial success.

## Refusals and failure

Reader loss, journal discontinuity, invalid records, and failed storage transactions preserve existing row identities and mark affected data stale. A waiting row without a live source request cannot be answered from a screen. A screen may open only the exact target proven by the source.

## Versions

The version 1 snapshot is defined by [snapshot.v1.schema.json](snapshot.v1.schema.json) and the [item primitive](../primitives/item.md).

## Checks

A future behavioral suite must verify identical row identities across screens, cursor continuity, full reload after gaps, stale handling, and preservation of the last good snapshot after a failed transaction.

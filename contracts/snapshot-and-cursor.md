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

## Desktop work view

The tracer's authorized read channel accepts `{"op":"work"}` only with Infinitary configured. [WorkV1](work.v1.schema.json) is a display projection alongside the snapshot. Reading it never calls a provider, acknowledges pickup or grants a decision. Omit repository, host, path, routing and credential fields.

- Group task keys by the project prefix before the final dash. Coalesce repeated project rows with the same key and name. A conflicting name makes the list stale. Keep unknown prefixes visible. Count all lanes, displaying backlog as queued. Include working, waiting and queued tasks and the first eight done tasks in provider order across projects. Keep only nonblank `said`, `sent` and `report` lines before selecting the six newest per task. Project activity is the newest visible line time or null.
- Keep open cards in source order. The newest open card (last in source order) from `your first mate` supplies `chiefCardId`, otherwise null. An exact `from` task key relates a card to a task. Body, thread and option labels are inert display text. An ID or text mention confers no authority.
- Optional `allowance` holds only provider, left, pace and resets strings. Null or absent means unavailable. An empty list means no providers. A failed allowance read leaves the other data usable.
- Refresh the lists on startup, on a card push or watch gap, and after a quiet minute. Reuse successful details while key, title, lane and activity agree. Mark missing detail stale and retry it at startup or on the minute check. A missing crew read keeps the latest task description and any prior lines marked stale. A failed list read preserves the last good projects as stale. Card health remains separately visible in `sources`.
- Check counts, ordering, cached reads, stale retention, channel separation and absence of writes with a fictional command source.

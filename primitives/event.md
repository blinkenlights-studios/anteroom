# Event

> The Rust core must pass these.

## Status and evidence

Design-only specification. The schema and example are validated by `npm test`; this change adds no runtime behavior.

## What it is

One versioned, append-only fact from a source: what happened, not what a screen should show. Views are derived from events.

|Kind|Meaning|
|---|---|
|`question`|A source asks the owner a question.|
|`approval`|A source requests a one-shot decision.|
|`status`|A source reports a state or observation.|
|`answered`|The source confirms that an answer was consumed.|
|`operation`|The core records an outbound action and its operation ID.|
|`receipt`|Evidence changes the delivery level of an operation.|
|`seen`, `opened`, `snoozed`|Display-level attention facts for a row.|

## Fields in words

Version, kind, source, `owner` (the single authoritative owner), `ownerSequence`, identifiers, revision, and a typed payload. Question payload options use the same stable option IDs and labels as asks. The nonnegative `ownerSequence` orders events only within that owner's journal.

## Rules

- Source adapters report observations; they do not infer questions from transcript text.
- Unavailable input is stale, never empty, and cannot resolve a row.
- Display-level events are durable so screens agree after a restart.
- Record an answer only when the source proves it; otherwise record a non-waiting state.

## Who creates and who reads

Source adapters emit observations. The core records observations and outbound actions; its projections read events.

## Machine-readable form

[event.v1.schema.json](event.v1.schema.json).

## Related contracts

[Intake and journal](../contracts/intake-and-journal.md), [snapshot and cursor](../contracts/snapshot-and-cursor.md).

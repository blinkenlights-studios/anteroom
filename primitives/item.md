# Item

> The Rust core must pass these.

## Status and evidence

Design-only specification. The schema and example are validated by `npm test`; this change adds no runtime behavior.

## What it is

One “Needs you” row per source occurrence. It is keyed by source, account, object, and occurrence. A reopened question is a new occurrence, not a revived row.

## Fields in words

Its key, revision, freshness, kind, identity evidence, and—when appropriate—ask ID, session state, and last message.

## Rules

- In the desktop tracer, a note carries a title in lastMessage and no ask ID. Only ask rows count toward Needs you. Read notes by occurrence and revision.
- Only the source resolves an ask. Snoozing changes display state only.
- A revised question retires its old occurrence and opens a new one.
- Session identity is based on recorded evidence, not a display name or one rotating identifier.
- Freshness is per source. A source reader outage makes its rows stale.
- Source-specific display facts travel beside the versioned item and never change its schema.

## Who creates and who reads

The core derives items from events. Every screen reads the same keys.

## Machine-readable form

[item.v1.schema.json](item.v1.schema.json).

## Related contracts

[Snapshot and cursor](../contracts/snapshot-and-cursor.md), [event](event.md).

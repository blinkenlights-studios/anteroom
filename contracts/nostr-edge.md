# Nostr edge

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

An event maps to a Nostr record at the edge and maps back through a dedicated adapter.

|Core value|Nostr field|Rule|
|---|---|---|
|Canonical event identifier|`tags`|Carry the core identifier in a structured tag so it remains stable across the wire mapping.|
|Nostr event identifier|`id`|Use the identifier computed from the serialized Nostr event; deduplicate relay replay by it.|
|Actor identity|`pubkey`|Verify the actor's signature before accepting the event.|
|Event time|`created_at`|Use Unix seconds; use the revision for ordering within one second.|
|Event kind|`kind`|The adapter owns the mapping and any registration.|
|Source and occurrence identifiers|`tags`|Use structured tags; do not put secrets in tags.|
|Event payload|`content`|Encode the agreed payload; avoid sensitive data on public relays.|
|Canonical signature|`sig`|Verify before forwarding into the core.|

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The edge adapter defines the wire mapping. The core uses its own event format and never depends on Nostr fields.

## Rules

- Each event revision maps to a distinct append-only record.
- A signature is not encryption. Public records may be difficult to erase, so sensitive retention remains in the owner's local record.
- The adapter is versioned and tested for round-trip fidelity.
- Buzz, when used, is an edge transport and does not define core behavior.

## Refusals and failure

The adapter refuses an invalid signature, an unsupported kind, or an event that cannot be mapped without changing its meaning.

## Versions

The edge mapping has its own version, separate from core event versions.

## Checks

The conformance suite verifies round trips, signature rejection, and that revisions remain distinct.

## Related contracts

[Relay envelope](relay-envelope.md), [intake and journal](intake-and-journal.md).

# Ask

> The Rust core must pass these.

## What it is

A live question held open by a source, with its return path and the options the source supplied.

## Fields in words

The version, request ID, source, session ID, owner, revision, expiry, return path, kind, title, detail, and options. Each option has a stable ID, a non-empty label, and optional detail.

## Rules

- One owner is assigned when the source is enrolled; ownership never moves.
- The first valid answer accepted by the owner wins.
- Only a live ask can hold a connection. A status event cannot hold it.
- If the source already owns the question, it is a row without a held request; only the source resolves it.
- Option IDs are unique within one ask.
- If the core stops holding an ask, the source's own prompt remains the fallback.

## Who creates and who reads

An adapter creates an ask when the source provides a held request. The core and screens read it; the decision channel submits the owner's decision.

## Machine-readable form

[ask.v1.schema.json](ask.v1.schema.json).

## Related contracts

[Ask hold](../contracts/ask-hold.md), [source route](../contracts/source-route.md).

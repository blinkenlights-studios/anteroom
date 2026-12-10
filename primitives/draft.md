# Draft

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What it is

A reply held as a draft for review before sending. It is bound to the exact question, session, recipient, and expiry, with a revision and hash.

## Fields in words

The question, session, recipient, exact text, revision, hash, expiry, review state, ask ID, and occurrence ID.

## Rules

- The owner sees the exact content and recipient before sending.
- Editing the content or target invalidates the earlier review.
- Revalidate the target, revision, hash, and expiry immediately before sending.
- A draft is never an approval or a send.

## Who creates and who reads

A screen creates a draft when the owner starts a reply. The core validates it before the mailbox sends it.

## Machine-readable form

[draft.v1.schema.json](draft.v1.schema.json).

## Related contracts

[Reply delivery](../contracts/reply-delivery.md), [operation](operation.md).

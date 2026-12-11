# Draft

> The Rust core must pass these.

## Status and evidence

Design-only specification. The schema and example are validated by `npm test`; this change adds no runtime behavior.

## What it is

A reply or follow-up held as a draft for review before sending. It is bound to the exact session, recipient, and expiry, with a revision and hash. A reply is also bound to its question and ask occurrence.

## Fields in words

The kind, session, recipient, exact text, revision, hash, expiry, and review state. A draft targeted by voice input also carries its destination `fieldId`. A reply also has a question, ask ID, and occurrence ID, and may carry the selected option ID in `choice`. A follow-up uses kind `follow-up` and has none of those ask bindings or a choice; an omitted kind denotes a reply.

## Rules

- The owner sees the exact content and recipient before sending.
- Editing the content or target invalidates the earlier review.
- Revalidate the target, revision, hash, and expiry immediately before sending.
- When a draft carries `choice`, the operation preserves that offered option ID in `payload.choice` and `sourceContext.answers.choice`; the operation's `draftHash` matches the draft's hash.
- A draft is never an approval or a send.

## Who creates and who reads

A screen creates a draft when the owner starts a reply or follow-up. The core validates it before the mailbox sends it.

## Machine-readable form

[draft.v1.schema.json](draft.v1.schema.json).

## Related contracts

[Reply delivery](../contracts/reply-delivery.md), [operation](operation.md).

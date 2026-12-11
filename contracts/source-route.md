# Source route

> The Rust core must pass these.

## What crosses

A core-owned reader obtains complete snapshots, cursors, and typed receipts through a source's declared command contract. A reviewed operation returns through the [decision channel](decision-channel.md).

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The source defines its reads, change notifications, and receipts. The core owns one reader, its persisted rows, and the proof it accepts. A screen presents review before any write.

## Rules

- One reader per source is started and stopped with the core; it is the only writer of that source's rows.
- Invoke the configured source command by its absolute executable path with direct arguments, never through a shell. The executable path and arguments are not chosen by a screen, card, source response, project, or search path.
- Cap and drain output, decode it as structured data, and enforce a deadline. Do not log arguments, responses, message text, or credentials.
- Reject empty, malformed, duplicate, NUL-bearing, or leading-dash identifiers.
- Establish a cursor before the first full read. Every change or recovery uses a fresh complete read; a quiet watch is only a heartbeat.
- Validate a complete snapshot and durably commit its changes before publishing rows or advancing the cursor.
- Identify a row by source, account, object, and occurrence. Grouping and display labels are not authority.
- An unchanged occurrence adds no event. A revision retires the old occurrence and opens a new one. A closure retires only the exact row.
- Record an answer only when the source proves it. Otherwise record a non-waiting state.
- Bind every send to the exact offer, lifecycle, options, typed answers, review revision, expiry, and canonical hash. A typed choice is the literal `choice` at `sourceContext.answers.choice` or `payload.choice`; a reviewed draft's `choice` and hash bind to those operation values. The [operation primitive](../primitives/operation.md) defines the paths and mailbox nesting; other answer or payload fields are not inferred as choices. Claim it durably before launch. Immediately before launch, read the current source facts and compare them with the reviewed offer, lifecycle, and hash; refuse a changed, missing, or ended target.
- A repeated operation ID with the same bytes returns its receipt. The same ID with changed bytes is refused. A second screen loses to the first claim.
- Report only proven delivery levels: recorded, rung, picked up, and reply seen. A timeout after launch is unknown and requires read-only reconciliation.
- Prefer a source-checked send. Any unchecked send is an experimental opt-in, disabled by default, and cannot be retried blindly.

## Refusals and failure

Reader or store loss keeps rows stale and disables sends. Missing lists never mean closure. Invalid or partial reads do not change data or advance the cursor. An ended, unsupported, or offer-less item cannot be answered from a screen. An unknown send remains unknown until a receipt read resolves it; never submit it again blindly.

## Versions

The reader follows the source's protocol version and refuses a version below its declared read floor. The reviewed operation is versioned separately. See the shared [versioning rule](README.md#shared-rules).

## Checks

A future behavioral suite must cover row parity, stale and reload behavior, revision and closure refusal, typed answers, durable claims, untrusted callers, competing screens, timeouts, crashes, unsupported versions, and the no-replay rule.

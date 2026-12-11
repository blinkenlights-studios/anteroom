# Storage ports and scenarios

> The Rust core must pass these.

## Status and scope

This is a design specification, not evidence of an implementation. The shared
scenario files describe observable behavior, not a database layout. SQLite backs
the journal and ask store; a file adapter backs the reply mailbox. Each adapter
must pass the scenarios for its port. A future server store must pass the same
applicable scenarios.

## Journal

The journal stores validated events in their authoritative owner's sequence.
Sequences for different owners are independent; neither time nor revision
orders them. Replaying the same event identifiers is idempotent. A gap or an
invalid record makes the affected data `stale`; it must not create a fresh
answerable event. A cursor describes only the validated continuous prefix.
The last good snapshot and its row identities survive a failed transaction;
a discontinuity requires a full reload, not a partial success.

## Ask store

The owner accepts only a valid answer for the exact live ask. The first valid
answer wins; a later competing answer is `already answered` and has no effect.
A missing reply is not approval. A stale, expired, withdrawn or unknown ask
cannot be answered. The source's own prompt remains the fallback when the core
no longer holds the ask.

## Reply mailbox

The payload belongs to a durable operation record; a wake-up carries only a
reference to that record. A duplicate wake-up is a no-op. Wake-ups and
acknowledgements refer to the record's operation ID. If pickup or a send is
uncertain, reconcile by operation ID without blindly sending again. A route
without a wake-up starts its operation once and reads its receipt after restart.
Repeating an operation ID with identical bytes returns its receipt; changing
bytes under the same ID is refused.

## Durability and recovery

Persist the normalized event or operation claim before any external call. A
failure before transmission is a refusal; a timeout or crash after launch is
unknown until read-only reconciliation establishes a later delivery level. A
wake-up alone is not proof of delivery. A failed transaction retains the last
good snapshot rather than publishing a partial update. Recovery must not lose
an acknowledged write or cause a second send.

## Scenario format

[StorageScenarioV1](storage-scenario.v1.schema.json) describes a named sequence
of operations, arguments and expected outcomes for one named port. Outcomes use `ok` or one of the
nine refusal words from [shared rules](README.md#shared-rules). A named crash
failpoint causes a controlled interruption, not a timed delay; reopen restarts
the store.
The JSON schema checks the scenario's shape; it does not execute storage
behavior. The future adapter-neutral runner must execute the steps and compare
observable results and state, including after reopening. Each scenario starts
with an empty store unless its steps establish state. The runner starts its test
clock at `2029-01-01T00:00:00Z`. A step's optional `at` advances it to the given
UTC time before the operation; the clock cannot move backwards. Steps cannot
address a different port. The scenarios use only fictional identifiers and data
from public contract examples.

A runner must reject a scenario it cannot interpret rather than silently skip a
step. `append-event` stores an event; `read-journal` returns an owner's ordered
validated prefix. `open-ask` stores a held ask; `answer-ask` returns the result
of submitting its choice. `record-operation` persists the mailbox record;
`wake` signals its operation ID; and `reconcile` reads its delivery state.
`write-snapshot` commits a snapshot. `inspect` reads observable state without
making an external call. When present, `eventIds` is the ordered validated
prefix, `answer` is the stored winning choice, and `snapshot` is the last good
snapshot. `externalCalls` and `wakeUps` are cumulative counts observed by the
test harness, not claims about delivery. Omitted expected fields make no
assertion about those fields.

A step with `reopen: true` closes and reopens the store before the next step.
A `crash` outcome records an interruption, not a refusal word. It requires a
named failpoint and reopening before the next step. `before-commit` interrupts
before the transaction commits; `after-commit-before-ack` interrupts after the
write commits but before acknowledgement; `after-launch-before-receipt`
interrupts after an external call starts and before a receipt is observed. A
runner must provide a deterministic failpoint rather than approximate it with
a delay. A scenario requiring a port or failpoint an adapter does not provide
is not a passing scenario.

## Sources

[Intake and journal](intake-and-journal.md), [snapshot and cursor](snapshot-and-cursor.md),
[ask hold](ask-hold.md), [decision channel](decision-channel.md),
[reply delivery](reply-delivery.md), and [mailbox](../primitives/mailbox.md).

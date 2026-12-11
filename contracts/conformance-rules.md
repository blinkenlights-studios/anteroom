# Cross-field and flow conformance rules

This page maps the Node checks to existing contract text; it does not add requirements. Stable IDs name checks by source and field. `GAP-` IDs record assertions whose contract meaning is not explicit; they are not rules for a Rust implementation.

Fixture paths are repository-root-relative unless they are filenames under `primitives/flows`; those names are relative to that directory. The first two sections map [semantic-rules.cjs](../primitives/semantic-rules.cjs) and [draft-choice-binding.cjs](../primitives/draft-choice-binding.cjs); the flow section maps [check-flows.cjs](../primitives/check-flows.cjs). The suites also build rejected cases in memory in [check-conformance.cjs](../primitives/check-conformance.cjs) and [check-flow-properties.cjs](../primitives/check-flow-properties.cjs); these are not named JSON fixtures. Each entry distinguishes checked-in fixtures, in-memory cases, and whether the thrown message is pinned.

## Semantic checks

- **SEM-OPTION-IDS**
  - Rule: Option IDs are unique within an ask ([Ask](../primitives/ask.md)).
  - Fixture: `primitives/examples/invalid/ask-semantic-duplicate-option-id.json`.
  - Exact Node error: `options contains duplicate option IDs`.
- **SEM-OPTION-SHAPE**
  - Rule: Option lists contain option objects with string IDs; the versioned schemas check this shape before semantic validation.
  - Fixture: No semantic-only fixture; schema-invalid shapes are rejected first.
  - Observed Node messages (not pinned by tests): `options must contain option objects with IDs`; `payload.options must contain option objects with IDs`; `sourceContext.options must contain option objects with IDs`; `record.sourceContext.options must contain option objects with IDs`.
- **SEM-SOURCE-OPTIONS**
  - Rule: Every source operation includes options ([Operation](../primitives/operation.md)).
  - Fixture: No semantic-only fixture; the schemas reject missing `sourceContext.options` first.
  - Observed Node messages (not pinned by tests): `sourceContext.options is required for a source operation`; `record.sourceContext.options is required for a source operation`.
- **GAP-OPTION-IDS-COPIES**
  - Rule: The checker applies the same uniqueness rule to event payload, source-operation, and mailbox-record option lists. Contract text does not explicitly extend the ask rule to these copied lists.
  - Fixture: No named JSON fixture; `check-conformance.cjs` generates duplicate lists for these paths (seed `20261215`).
  - Exact Node error: `payload.options contains duplicate option IDs`.
  - Exact Node error: `sourceContext.options contains duplicate option IDs`.
  - Exact Node error: `record.sourceContext.options contains duplicate option IDs`.
- **SEM-CHOICE-ANSWER**
  - Rule: A typed choice is an ID in the operation's `sourceContext.options` ([Operation](../primitives/operation.md)).
  - Fixture: `primitives/examples/invalid/operation-semantic-unoffered-choice-answer.json`; `primitives/examples/invalid/mailbox-semantic-unoffered-choice-answer.json`.
  - Exact Node error: `sourceContext.answers.choice must be an offered option ID`.
  - Exact Node error in a mailbox record: `record.sourceContext.answers.choice must be an offered option ID`.
- **SEM-CHOICE-PAYLOAD**
  - Rule: A typed payload choice is an ID in the operation's `sourceContext.options` ([Operation](../primitives/operation.md)).
  - Fixture: `primitives/examples/invalid/operation-semantic-unoffered-choice-payload.json`; `primitives/examples/invalid/mailbox-semantic-unoffered-choice-payload.json`.
  - Exact Node error: `payload.choice must be an offered option ID`.
  - Exact Node error in a mailbox record: `record.payload.choice must be an offered option ID`.
- **SEM-MAILBOX-WAKEUP-ID**
  - Rule: A present wake-up reference uses the durable mailbox record ID ([Mailbox](../primitives/mailbox.md)).
  - Fixture: `primitives/examples/invalid/mailbox-semantic-mismatched-wakeup-operation-id.json`.
  - Exact Node error: `wakeUp.operationId must match record.id`.
- **SEM-MAILBOX-ACK-ID**
  - Rule: A present acknowledgement reference uses the durable mailbox record ID ([Mailbox](../primitives/mailbox.md)).
  - Fixture: `primitives/examples/invalid/mailbox-semantic-mismatched-acknowledgement-operation-id.json`.
  - Exact Node error: `acknowledgement.operationId must match record.id`.

The option-shape and source-options entries map the semantic helper's direct-call guards. The schema checks in `check-conformance.cjs` reject those malformed or missing fields before invoking the helper.

## Draft-to-operation checks

- **DRAFT-HASH**
  - Rule: The operation's `draftHash` equals the reviewed draft's `hash` ([Reply delivery](reply-delivery.md)).
  - Fixture: `primitives/flows/hash-broken.json`; generated mismatch cases in `check-conformance.cjs` (`draftHashMismatchCases`, seed `20261222`).
  - Exact helper error: `operation.draftHash must match draft.hash`.
  - Flow test match: `/reviewed choice binding/` (unanchored; does not pin the full error message).
- **DRAFT-CHOICE**
  - Rule: When a reviewed draft carries a choice, preserve its offered option ID in `operation.payload.choice` and `operation.sourceContext.answers.choice` ([Draft](../primitives/draft.md), [Operation](../primitives/operation.md)).
  - Fixture: `primitives/examples/bindings/draft-operation-choice-mismatch.json`; `primitives/flows/choice-broken.json`; generated matching cases in `check-conformance.cjs` (seed `20261221`).
  - Exact helper error: `draft.choice, operation.payload.choice, and operation.sourceContext.answers.choice must be present together and match`.
  - Flow test match: `/reviewed choice binding/` (unanchored; does not pin the full error message).
- **GAP-DRAFT-CHOICE-PRESENCE**
  - Rule: When the draft has no choice, the helper rejects operation choice fields; the contract does not state whether operation-only choices are invalid.
  - Fixture: In-memory partial-presence cases in `check-conformance.cjs` (`choiceBindingCases`, seed `20261220`) and `check-flow-properties.cjs`; no named JSON fixture isolates missing fields.
  - Exact helper error: `draft.choice, operation.payload.choice, and operation.sourceContext.answers.choice must be present together and match`.
  - Flow test match: `/reviewed choice binding/` (unanchored; does not pin the full error message).

## Flow assertion map

Each ID below maps to one assertion expression in [check-flows.cjs](../primitives/check-flows.cjs). A `GAP-` entry describes what the checker compares without stating it as a new contract rule.

### Shared flow checks

- **FLOW-STEP-ORDER** (`check-flows.cjs:25`): the flow's schema sequence matches its declared sequence.
  Fixture and error: the valid flow files pass; no broken fixture targets order; authored message: `step order`.
- **FLOW-STEP-SCHEMA** (`check-flows.cjs:27`): every message validates against its declared schema.
  Fixture and error: `check-flow-properties.cjs` sets each flow step's version to 2 and asserts rejection; it does not pin the thrown message. The checker formats schema failures as `<schema>: <serialized schema errors>`.
- **FLOW-STEP-SEMANTICS** (`check-flows.cjs:28`): every message has no semantic errors.
  Fixture and error: `check-flow-properties.cjs` duplicates option IDs in memory and asserts `/semantic contract failure/`; the checker message is `<schema>: semantic contract failure`.

### Intake flow

- **FLOW-INTAKE-KIND** (`check-flows.cjs:36`): the first event has kind `question` ([Event](../primitives/event.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **GAP-INTAKE-SOURCE** (`check-flows.cjs:37`): the event source equals the ask source.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-INTAKE-OWNER** (`check-flows.cjs:38`): the event owner equals the ask owner.
  Fixture and error: `check-flow-properties.cjs` changes the ask owner to `core-2` in memory and matches `/intake owner/` (unanchored; not an exact-message requirement). `owner-broken.json` changes the receipt owner instead.
- **GAP-INTAKE-SESSION** (`check-flows.cjs:39`): the event object equals the ask session ID.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-INTAKE-REVISION** (`check-flows.cjs:40`): the event revision equals the ask revision.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-INTAKE-TITLE** (`check-flows.cjs:41`): the event question equals the ask title.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-INTAKE-OPTIONS** (`check-flows.cjs:42`): the event payload options equal the ask options in full.
  Contract basis: [Event](../primitives/event.md) specifies the same stable IDs and labels, but not this complete equality; no broken fixture targets it.
- **FLOW-INTAKE-ITEM-KEY** (`check-flows.cjs:43`): event source, account, object, and occurrence equal the derived item's key.
  Contract basis: [Item](../primitives/item.md) and [Snapshot and cursor](snapshot-and-cursor.md) define this four-part row identity; `intake.json` passes; no broken fixture targets it.
- **GAP-INTAKE-ITEM-KIND** (`check-flows.cjs:44`): the derived item kind is `ask`.
  Fixture and error: `intake.json` passes; no broken fixture targets this event-to-item mapping; Node has no authored message.
- **GAP-INTAKE-ITEM-ASK-ID** (`check-flows.cjs:45`): the item's `askId` equals the ask ID.
  Fixture and error: `intake-broken.json` changes only this binding; the generated ask-ID property in `check-flow-properties.cjs` also rejects mismatches but does not pin the thrown message. The broken-flow test matches `/intake ask ID/` (unanchored; not an exact-message requirement).
- **GAP-INTAKE-ITEM-REVISION** (`check-flows.cjs:46`): the item's revision equals the ask revision.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-ASK-ID** (`check-flows.cjs:47`): the reply draft's ask ID equals the ask ID ([Draft](../primitives/draft.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-OCCURRENCE** (`check-flows.cjs:48`): the draft occurrence equals the item's occurrence ([Draft](../primitives/draft.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-SESSION** (`check-flows.cjs:49`): the draft session equals the ask session ([Draft](../primitives/draft.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-INTAKE-DRAFT-RECIPIENT** (`check-flows.cjs:50`): the draft recipient equals the ask source. The contract binds a draft to a recipient but does not explicitly equate it with the ask source.
  Fixture and error: `intake.json` passes; no named fixture or property mutation targets this equality; Node has no authored message.
- **GAP-INTAKE-DRAFT-QUESTION** (`check-flows.cjs:51`): the draft question equals the ask title; [Draft](../primitives/draft.md) binds a draft to its question but does not require equality with the ask title.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-EXPIRY** (`check-flows.cjs:52`): the draft expiry equals the ask expiry ([Draft](../primitives/draft.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-REVIEWED** (`check-flows.cjs:53`): the draft is marked reviewed ([Reply delivery](reply-delivery.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-INTAKE-DRAFT-CHOICE** (`check-flows.cjs:54`): the reviewed intake choice satisfies the supported `DRAFT-CHOICE` binding; operation choice fields without a draft choice are recorded as `GAP-DRAFT-CHOICE-PRESENCE`.
  Fixture and error: `choice-broken.json` and `hash-broken.json`; `check-flow-properties.cjs` also varies choice-field presence in memory. The flow test matches `/reviewed choice binding/` (unanchored; not an exact-message requirement).
- **GAP-INTAKE-OFFER** (`check-flows.cjs:55`): operation offer equals the ask ID. [Source route](source-route.md) requires binding to the exact offer but does not define that offer as the ask ID.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-INTAKE-LIFECYCLE** (`check-flows.cjs:56`): the operation lifecycle is `open` for the live ask; the contract does not define this lifecycle value.
  Fixture and error: `intake.json` passes; no named fixture or property mutation targets this assertion; Node has no authored message.
- **FLOW-INTAKE-REVIEW-REVISION** (`check-flows.cjs:57`): operation review revision equals the ask revision ([Source route](source-route.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-OP-EXPIRY** (`check-flows.cjs:58`): operation expiry equals the ask expiry ([Source route](source-route.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-OP-OPTIONS** (`check-flows.cjs:59`): operation options equal the ask options ([Source route](source-route.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-OFFERED-CHOICE** (`check-flows.cjs:60`): the selected choice is offered ([Operation](../primitives/operation.md)).
  Fixture and error: no flow fixture reaches a failure here; the semantic fixture `operation-semantic-unoffered-choice-payload.json` checks the same payload rule; authored message: `choice must be offered`.
- **FLOW-INTAKE-CHOICE-FIELDS** (`check-flows.cjs:61`): source-context answer choice equals payload choice ([Reply delivery](reply-delivery.md)).
  Fixture and error: `intake.json` passes; `choice-broken.json` fails the earlier draft-binding assertion; no fixture isolates this equality; Node has no authored message.
- **GAP-INTAKE-OP-TARGET** (`check-flows.cjs:62`): operation target source, account, object, and occurrence equal the item key.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-INTAKE-OP-STATE** (`check-flows.cjs:63`): operation state is `recorded`.
  Fixture and error: `intake.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **GAP-INTAKE-RECEIPT-ID** (`check-flows.cjs:64`): receipt payload operation ID equals the operation ID.
  Contract pages require reconciliation by operation ID but do not name this receipt payload field; `intake.json` passes; no broken fixture targets it; Node has no authored message.
- **FLOW-INTAKE-RECEIPT-KIND** (`check-flows.cjs:65`): the returned event has kind `receipt` ([Event](../primitives/event.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **GAP-INTAKE-RECEIPT-OWNER** (`check-flows.cjs:66`): receipt owner equals the question event owner.
  Fixture and error: `owner-broken.json`; `check-flow-properties.cjs` varies the owner in memory (seed `20261219`). The tests match `/receipt owner/` (unanchored; not an exact-message requirement).
- **GAP-INTAKE-RECEIPT-SEQUENCE** (`check-flows.cjs:67`): receipt owner sequence is greater than the question event sequence.
  Fixture and error: `sequence-broken.json`; `check-flow-properties.cjs` varies both values in memory (seed `20261220`). The tests match `/owner sequence must advance/` (unanchored; not an exact-message requirement).
- **FLOW-INTAKE-DELIVERY-LEVEL** (`check-flows.cjs:68`): receipt level is `picked up` when the target acknowledges pickup ([Delivery level](../primitives/delivery-level.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **GAP-INTAKE-RECEIPT-KEY** (`check-flows.cjs:69`): receipt source, account, object, and occurrence equal the derived item's key.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.

### Snapshot flow

- **GAP-SNAPSHOT-OWNER-COUNT** (`check-flows.cjs:72`): the first snapshot cursor has exactly one owner.
  Fixture and error: `snapshots.json` passes; no broken fixture targets owner count; Node has no authored message.
- **GAP-SNAPSHOT-OWNER-SET** (`check-flows.cjs:73`): the next snapshot cursor has the same owner keys.
  Contract basis: [Snapshot and cursor](snapshot-and-cursor.md) specifies per-owner cursors, not equality of owner sets between snapshots; no broken fixture targets this assertion.
- **GAP-SNAPSHOT-STRICT-ADVANCE** (`check-flows.cjs:74`): every owner cursor strictly advances between these snapshots.
  Fixture and error: `snapshots-broken.json`; the broken-flow test matches `/cursor must advance/` (unanchored; not an exact-message requirement). The contract defines the last validated sequence but not this strict-advance condition.
- **GAP-SNAPSHOT-ITEMS** (`check-flows.cjs:75`): both snapshots contain identical items.
  Fixture and error: `snapshots.json` passes; no broken fixture targets item equality; Node has no authored message.

### Delivery flow

- **FLOW-DELIVERY-KIND** (`check-flows.cjs:77`): the draft kind is `follow-up` ([Follow-up](follow-up.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-DELIVERY-REVIEWED** (`check-flows.cjs:78`): the follow-up draft is marked reviewed ([Follow-up](follow-up.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **GAP-DELIVERY-ACTION** (`check-flows.cjs:79`): the flow binds a follow-up draft to an operation whose action is `follow-up`; the [Operation schema](../primitives/operation.v1.schema.json) permits this value, but the contract does not state this cross-field relation.
  Fixture and error: `delivery.json` passes; no named fixture or property mutation targets this assertion; Node has no authored message.
- **FLOW-DELIVERY-DRAFT-HASH** (`check-flows.cjs:80`): operation draft hash equals the draft hash ([Reply delivery](reply-delivery.md)).
  Fixture and error: `check-flow-properties.cjs` mutates the draft hash in memory and asserts rejection without pinning the thrown message (test label: `follow-up must bind draft hash`). `check-conformance.cjs` also generates hash mismatches (seed `20261222`); `hash-broken.json` reaches the flow test's unanchored `/reviewed choice binding/` match.
- **FLOW-DELIVERY-SESSION** (`check-flows.cjs:81`): operation target session equals the draft session ([Follow-up](follow-up.md)).
  Fixture and error: `check-flow-properties.cjs` mutates the draft session in memory and asserts rejection without pinning the thrown message (test label: `follow-up must bind draft session`).
- **FLOW-DELIVERY-SOURCE** (`check-flows.cjs:82`): operation target source equals the draft recipient ([Follow-up](follow-up.md)).
  Fixture and error: `check-flow-properties.cjs` mutates the draft recipient in memory and asserts rejection without pinning the thrown message (test label: `follow-up must bind draft recipient`).
- **FLOW-DELIVERY-TEXT** (`check-flows.cjs:83`): operation payload text equals the reviewed draft text ([Draft](../primitives/draft.md)).
  Fixture and error: `check-flow-properties.cjs` mutates the draft text in memory and asserts rejection without pinning the thrown message (test label: `follow-up must bind draft text`).
- **GAP-DELIVERY-STATE** (`check-flows.cjs:84`): operation state is `recorded`.
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-DELIVERY-LEVEL-RECORDED** (`check-flows.cjs:85`): the operation delivery level is `recorded` ([Delivery level](../primitives/delivery-level.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-DELIVERY-RECEIPT-KIND** (`check-flows.cjs:86`): the returned event has kind `receipt` ([Event](../primitives/event.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **GAP-DELIVERY-RECEIPT-ID** (`check-flows.cjs:87`): receipt payload operation ID equals the operation ID.
  Fixture and error: `delivery-broken.json`; the broken-flow test matches `/delivery receipt ID/` (unanchored; not an exact-message requirement). Contract pages do not name this receipt payload field.
- **GAP-DELIVERY-RECEIPT-SESSION** (`check-flows.cjs:88`): receipt object equals the operation target session.
  Fixture and error: `delivery.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-DELIVERY-RECEIPT-TARGET** (`check-flows.cjs:89`): receipt source, account, and object equal the operation target.
  Fixture and error: `delivery.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-DELIVERY-RECEIPT-LEVEL** (`check-flows.cjs:90`): receipt level is `picked up` ([Delivery level](../primitives/delivery-level.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.

## Existing broken-flow assertion matches

The `assert.throws` checks in `check-flows.cjs` match these unanchored regular expressions against the thrown messages. They do not pin the full error text:

- **GAP-INTAKE-ITEM-ASK-ID**
  - Rule: Item ask ID differs.
  - Source assertion: `check-flows.cjs:104`.
  - Fixture: `primitives/flows/intake-broken.json`.
  - Expected message match: `/intake ask ID/`.
- **GAP-INTAKE-RECEIPT-OWNER**
  - Rule: Receipt owner differs.
  - Source assertion: `check-flows.cjs:116`.
  - Fixture: `primitives/flows/owner-broken.json`.
  - Expected message match: `/receipt owner/`.
- **GAP-INTAKE-RECEIPT-SEQUENCE**
  - Rule: The receipt owner sequence does not advance.
  - Source assertion: `check-flows.cjs:116`.
  - Fixture: `primitives/flows/sequence-broken.json`.
  - Expected message match: `/owner sequence must advance/`.
- **FLOW-INTAKE-DRAFT-CHOICE**
  - Rule: The draft and operation choices disagree.
  - Source assertion: `check-flows.cjs:116`.
  - Fixture: `primitives/flows/choice-broken.json`.
  - Expected message match: `/reviewed choice binding/`.
- **DRAFT-HASH**
  - Rule: Operation draft hash differs.
  - Source assertion: `check-flows.cjs:116`.
  - Fixture: `primitives/flows/hash-broken.json`.
  - Expected message match: `/reviewed choice binding/`.
- **GAP-SNAPSHOT-STRICT-ADVANCE**
  - Rule: Cursor does not advance.
  - Source assertion: `check-flows.cjs:104`.
  - Fixture: `primitives/flows/snapshots-broken.json`.
  - Expected message match: `/cursor must advance/`.
- **GAP-DELIVERY-RECEIPT-ID**
  - Rule: Receipt operation ID differs.
  - Source assertion: `check-flows.cjs:104`.
  - Fixture: `primitives/flows/delivery-broken.json`.
  - Expected message match: `/delivery receipt ID/`.

The flow rows identify property mutations that reach the corresponding assertion; a mutation rejected by an earlier check does not cover a later row. Rows without a named fixture or listed mutation have no targeted negative case. Some property cases assert only that an exception occurs, not a fixed thrown message. `GAP-` IDs identify contract text that remains unstated; they do not prescribe Rust behavior.

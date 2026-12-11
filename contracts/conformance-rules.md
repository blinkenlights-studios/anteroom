# Cross-field and flow conformance rules

This page maps the Node checks to existing contract text; it does not add requirements. Stable IDs name checks by source and field. `GAP-` IDs record assertions whose contract meaning is not explicit; they are not rules for a Rust implementation.

Fixture paths are relative to the repository root. The first two tables map [semantic-rules.cjs](../primitives/semantic-rules.cjs) and [draft-choice-binding.cjs](../primitives/draft-choice-binding.cjs); the flow section maps [check-flows.cjs](../primitives/check-flows.cjs). Error text is copied from the semantic helper or authored Node assertion. If a check has no rejecting fixture or authored message, the row says so rather than inventing one.

## Semantic checks

| ID | Contract rule and source | Breaking fixture | Exact Node error |
| --- | --- | --- | --- |
| SEM-OPTION-IDS | Option IDs are unique within an ask ([Ask](../primitives/ask.md)). | `primitives/examples/invalid/ask-semantic-duplicate-option-id.json` | `options contains duplicate option IDs` |
| GAP-OPTION-IDS-COPIES | The checker applies the same uniqueness rule to event payload, source-operation, and mailbox-record option lists. Contract text does not explicitly extend the ask rule to these copied lists. | No named JSON fixture covers these paths. | `payload.options contains duplicate option IDs`; `sourceContext.options contains duplicate option IDs`; `record.sourceContext.options contains duplicate option IDs` |
| SEM-CHOICE-ANSWER | A typed choice is an ID in the operation's `sourceContext.options` ([Operation](../primitives/operation.md)). | `primitives/examples/invalid/operation-semantic-unoffered-choice-answer.json`; `primitives/examples/invalid/mailbox-semantic-unoffered-choice-answer.json` | `sourceContext.answers.choice must be an offered option ID`; mailbox records prefix this with `record.`. |
| SEM-CHOICE-PAYLOAD | A typed payload choice is an ID in the operation's `sourceContext.options` ([Operation](../primitives/operation.md)). | `primitives/examples/invalid/operation-semantic-unoffered-choice-payload.json`; `primitives/examples/invalid/mailbox-semantic-unoffered-choice-payload.json` | `payload.choice must be an offered option ID`; mailbox records report `record.payload.choice must be an offered option ID`. |
| SEM-MAILBOX-WAKEUP-ID | A present wake-up reference uses the durable mailbox record ID ([Mailbox](../primitives/mailbox.md)). | `primitives/examples/invalid/mailbox-semantic-mismatched-wakeup-operation-id.json` | `wakeUp.operationId must match record.id` |
| SEM-MAILBOX-ACK-ID | A present acknowledgement reference uses the durable mailbox record ID ([Mailbox](../primitives/mailbox.md)). | `primitives/examples/invalid/mailbox-semantic-mismatched-acknowledgement-operation-id.json` | `acknowledgement.operationId must match record.id` |

The semantic helper also checks option-list shape and requires `sourceContext.options` for a source operation. JSON Schema checks those shapes first; helper messages are `options must contain option objects with IDs`, `payload.options must contain option objects with IDs`, `sourceContext.options must contain option objects with IDs`, and `record.sourceContext.options must contain option objects with IDs`. Missing source options report `sourceContext.options is required for a source operation` or `record.sourceContext.options is required for a source operation`. No dedicated semantic rejection fixture targets these helper-only paths.

## Draft-to-operation checks

| ID | Contract rule and source | Breaking fixture | Exact Node error |
| --- | --- | --- | --- |
| DRAFT-HASH | The operation's `draftHash` equals the reviewed draft's `hash` ([Reply delivery](reply-delivery.md)). | `primitives/flows/hash-broken.json` breaks the flow assertion; no standalone hash-rejection JSON fixture exists. | Helper error: `operation.draftHash must match draft.hash`; flow assertion: `reviewed choice binding`. |
| DRAFT-CHOICE | A reviewed draft choice is either absent everywhere or present and equal in `draft.choice`, `operation.payload.choice`, and `operation.sourceContext.answers.choice` ([Reply delivery](reply-delivery.md)). | `primitives/examples/bindings/draft-operation-choice-mismatch.json`; `primitives/flows/choice-broken.json` | `draft.choice, operation.payload.choice, and operation.sourceContext.answers.choice must be present together and match`; flow assertion: `reviewed choice binding`. |

## Flow assertion map

Each ID below maps to one assertion expression in [check-flows.cjs](../primitives/check-flows.cjs). A `GAP-` entry describes what the checker compares without stating it as a new contract rule.

### Shared flow checks

- **FLOW-STEP-ORDER** (`check-flows.cjs:25`): the flow's schema sequence matches its declared sequence.
  Fixture and error: the valid flow files pass; no broken fixture targets order; authored message: `step order`.
- **FLOW-STEP-SCHEMA** (`check-flows.cjs:27`): every message validates against its declared schema.
  Fixture and error: valid and broken flows pass this precondition; no fixture is intended to break it; authored message template: `<schema>: <serialized schema errors>`.
- **FLOW-STEP-SEMANTICS** (`check-flows.cjs:28`): every message has no semantic errors.
  Fixture and error: flow fixtures pass this precondition; no flow fixture is intended to break it; authored message template: `<schema>: semantic contract failure`.

### Intake flow

- **FLOW-INTAKE-KIND** (`check-flows.cjs:36`): the first event has kind `question` ([Event](../primitives/event.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **GAP-INTAKE-SOURCE** (`check-flows.cjs:37`): the event source equals the ask source.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-INTAKE-OWNER** (`check-flows.cjs:38`): the event owner equals the ask owner.
  Fixture and error: `intake.json` passes; `owner-broken.json` changes the receipt owner instead; authored message for this assertion: `intake owner`.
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
  Fixture and error: `intake-broken.json` changes only this binding; exact Node message: `intake ask ID`.
- **GAP-INTAKE-ITEM-REVISION** (`check-flows.cjs:46`): the item's revision equals the ask revision.
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-ASK-ID** (`check-flows.cjs:47`): the reply draft's ask ID equals the ask ID ([Draft](../primitives/draft.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-OCCURRENCE** (`check-flows.cjs:48`): the draft occurrence equals the item's occurrence ([Draft](../primitives/draft.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-SESSION** (`check-flows.cjs:49`): the draft session equals the ask session ([Draft](../primitives/draft.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-RECIPIENT** (`check-flows.cjs:50`): the draft recipient equals the ask source ([Source route](source-route.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-QUESTION** (`check-flows.cjs:51`): the draft question equals the ask title ([Draft](../primitives/draft.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-EXPIRY** (`check-flows.cjs:52`): the draft expiry equals the ask expiry ([Draft](../primitives/draft.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-DRAFT-REVIEWED** (`check-flows.cjs:53`): the draft is marked reviewed ([Reply delivery](reply-delivery.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-INTAKE-DRAFT-CHOICE** (`check-flows.cjs:54`): the reviewed intake choice satisfies `DRAFT-CHOICE`.
  Fixture and error: `choice-broken.json` and `hash-broken.json`; exact flow assertion: `reviewed choice binding`.
- **FLOW-INTAKE-OFFER** (`check-flows.cjs:55`): operation offer equals the ask ID ([Source route](source-route.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-INTAKE-LIFECYCLE** (`check-flows.cjs:56`): operation lifecycle is `open` for the live ask ([Ask hold](ask-hold.md)).
  Fixture and error: `intake.json` passes; no broken fixture targets this assertion; Node has no authored message.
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
  Fixture and error: `owner-broken.json`; exact Node message: `receipt owner`.
- **GAP-INTAKE-RECEIPT-SEQUENCE** (`check-flows.cjs:67`): receipt owner sequence is greater than the question event sequence.
  Fixture and error: `sequence-broken.json`; exact Node message: `owner sequence must advance`.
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
  Fixture and error: `snapshots-broken.json`; exact Node message: `cursor must advance`. The contract defines the last validated sequence but not this strict-advance condition.
- **GAP-SNAPSHOT-ITEMS** (`check-flows.cjs:75`): both snapshots contain identical items.
  Fixture and error: `snapshots.json` passes; no broken fixture targets item equality; Node has no authored message.

### Delivery flow

- **FLOW-DELIVERY-KIND** (`check-flows.cjs:77`): the draft kind is `follow-up` ([Follow-up](follow-up.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-DELIVERY-REVIEWED** (`check-flows.cjs:78`): the follow-up draft is marked reviewed ([Follow-up](follow-up.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-DELIVERY-ACTION** (`check-flows.cjs:79`): operation action is `follow-up` ([Follow-up](follow-up.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-DELIVERY-DRAFT-HASH** (`check-flows.cjs:80`): operation draft hash equals the draft hash ([Reply delivery](reply-delivery.md)).
  Fixture and error: `delivery.json` passes; no delivery fixture breaks this assertion; Node has no authored message. The helper error is `operation.draftHash must match draft.hash`.
- **FLOW-DELIVERY-SESSION** (`check-flows.cjs:81`): operation target session equals the draft session ([Follow-up](follow-up.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-DELIVERY-SOURCE** (`check-flows.cjs:82`): operation target source equals the draft recipient ([Follow-up](follow-up.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-DELIVERY-TEXT** (`check-flows.cjs:83`): operation payload text equals the reviewed draft text ([Draft](../primitives/draft.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-DELIVERY-STATE** (`check-flows.cjs:84`): operation state is `recorded`.
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-DELIVERY-LEVEL-RECORDED** (`check-flows.cjs:85`): the operation delivery level is `recorded` ([Delivery level](../primitives/delivery-level.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **FLOW-DELIVERY-RECEIPT-KIND** (`check-flows.cjs:86`): the returned event has kind `receipt` ([Event](../primitives/event.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.
- **GAP-DELIVERY-RECEIPT-ID** (`check-flows.cjs:87`): receipt payload operation ID equals the operation ID.
  Fixture and error: `delivery-broken.json`; exact Node message: `delivery receipt ID`. Contract pages do not name this receipt payload field.
- **GAP-DELIVERY-RECEIPT-SESSION** (`check-flows.cjs:88`): receipt object equals the operation target session.
  Fixture and error: `delivery.json` passes; no broken fixture targets this equality; Node has no authored message.
- **GAP-DELIVERY-RECEIPT-TARGET** (`check-flows.cjs:89`): receipt source, account, and object equal the operation target.
  Fixture and error: `delivery.json` passes; no broken fixture targets this equality; Node has no authored message.
- **FLOW-DELIVERY-RECEIPT-LEVEL** (`check-flows.cjs:90`): receipt level is `picked up` ([Delivery level](../primitives/delivery-level.md)).
  Fixture and error: `delivery.json` passes; no broken fixture targets this assertion; Node has no authored message.

## Existing broken-flow assertion messages

The `assert.throws` checks in `check-flows.cjs` require these exact messages from their broken copies:

| Rule ID | Source assertion | Fixture | Deliberate mismatch and exact Node assertion message |
| --- | --- | --- | --- |
| GAP-INTAKE-ITEM-ASK-ID | `check-flows.cjs:104` | `primitives/flows/intake-broken.json` | Item ask ID differs; `intake ask ID`. |
| GAP-INTAKE-RECEIPT-OWNER | `check-flows.cjs:116` | `primitives/flows/owner-broken.json` | Receipt owner differs; `receipt owner`. |
| GAP-INTAKE-RECEIPT-SEQUENCE | `check-flows.cjs:116` | `primitives/flows/sequence-broken.json` | Receipt owner sequence does not advance; `owner sequence must advance`. |
| FLOW-INTAKE-DRAFT-CHOICE | `check-flows.cjs:116` | `primitives/flows/choice-broken.json` | Draft and operation choices disagree; `reviewed choice binding`. |
| DRAFT-HASH | `check-flows.cjs:116` | `primitives/flows/hash-broken.json` | Operation draft hash differs; `reviewed choice binding`. |
| GAP-SNAPSHOT-STRICT-ADVANCE | `check-flows.cjs:104` | `primitives/flows/snapshots-broken.json` | Cursor does not advance; `cursor must advance`. |
| GAP-DELIVERY-RECEIPT-ID | `check-flows.cjs:104` | `primitives/flows/delivery-broken.json` | Receipt operation ID differs; `delivery receipt ID`. |

The other flow assertions pass their valid fixtures but lack a matching broken fixture or authored error message. Unstated contract rules and missing negative cases are tracked separately; do not treat `GAP-` IDs as Rust requirements.

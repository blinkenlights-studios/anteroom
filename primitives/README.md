# Primitives

> Design-only: these are requirements for future product code, not current runtime behavior.

These pages define shared language-neutral nouns. Boundary behavior lives in [contracts](../contracts/README.md). This change adds schemas, examples, and validation only; it does not implement the responsibilities described here.

|Primitive|Meaning|Schema|Example|
|---|---|---|---|
|[Actor](actor.md)|An entity that may send or receive.|[actor.v1.schema.json](actor.v1.schema.json)|[actor.json](examples/actor.json)|
|[Endpoint](endpoint.md)|Where an actor can be reached.|[endpoint.v1.schema.json](endpoint.v1.schema.json)|[endpoint.json](examples/endpoint.json)|
|[Device](device.md)|An enrolled device with its own identity.|[device.v1.schema.json](device.v1.schema.json)|[device.json](examples/device.json)|
|[Source](source.md)|An enrolled origin of observations.|[source.v1.schema.json](source.v1.schema.json)|[source.json](examples/source.json)|
|[Adapter](adapter.md)|A declared integration and its capabilities.|[adapter.v1.schema.json](adapter.v1.schema.json)|[adapter.json](examples/adapter.json)|
|[Event](event.md)|One versioned, append-only fact.|[event.v1.schema.json](event.v1.schema.json)|[event.json](examples/event.json)|
|[Ask](ask.md)|A live question with a return path.|[ask.v1.schema.json](ask.v1.schema.json)|[ask.json](examples/ask.json)|
|[Item](item.md)|One row for one source occurrence.|[item.v1.schema.json](item.v1.schema.json)|[item.json](examples/item.json)|
|[Mailbox](mailbox.md)|A durable operation record and receipt.|[mailbox.v1.schema.json](mailbox.v1.schema.json)|[mailbox.json](examples/mailbox.json)|
|[Draft](draft.md)|A reply or follow-up held for review before sending.|[draft.v1.schema.json](draft.v1.schema.json)|[draft.json](examples/draft.json)|
|[Operation](operation.md)|An outbound action with an ID and state.|[operation.v1.schema.json](operation.v1.schema.json)|[operation.json](examples/operation.json)|
|[Delivery level](delivery-level.md)|The strongest send result proven so far.|[delivery-level.v1.schema.json](delivery-level.v1.schema.json)|[delivery-level.json](examples/delivery-level.json)|
|[Grant and policy](grant-and-policy.md)|Explicit authority, denied by default.|[grant-and-policy.v1.schema.json](grant-and-policy.v1.schema.json)|[grant-and-policy.json](examples/grant-and-policy.json)|
|[Decision channel contract](../contracts/decision-channel.md)|A one-shot decision for an exact pending action.|[decision-envelope.v1.schema.json](../contracts/decision-envelope.v1.schema.json)|[decision-envelope.json](examples/decision-envelope.json)|
|[Snapshot and cursor contract](../contracts/snapshot-and-cursor.md)|A consistent read view and its position.|[snapshot.v1.schema.json](../contracts/snapshot.v1.schema.json)|[snapshot.json](examples/snapshot.json)|

Future readers must validate records against their schema before using them; generated types are not validators. The shared schema and example list is also in [examples](examples/README.md).

The examples are fictional fixtures used by the conformance runner. They contain no real people, accounts, or messages.

# Primitives

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

These pages define shared language-neutral nouns. Boundary behavior lives in [contracts](../contracts/README.md).

|Primitive|Meaning|Schema|
|---|---|---|
|[Actor](actor.md)|An entity that may send or receive.|—|
|[Endpoint](endpoint.md)|Where an actor can be reached.|—|
|[Device](device.md)|An enrolled device with its own identity.|—|
|[Source](source.md)|An enrolled origin of observations.|—|
|[Adapter](adapter.md)|A declared integration and its capabilities.|—|
|[Event](event.md)|One versioned, append-only fact.|[event.v1.schema.json](event.v1.schema.json)|
|[Ask](ask.md)|A live question with a return path.|[ask.v1.schema.json](ask.v1.schema.json)|
|[Item](item.md)|One row for one source occurrence.|[item.v1.schema.json](item.v1.schema.json)|
|[Mailbox](mailbox.md)|A durable operation record and receipt.|—|
|[Draft](draft.md)|A reply or follow-up held for review before sending.|[draft.v1.schema.json](draft.v1.schema.json)|
|[Operation](operation.md)|An outbound action with an ID and state.|[operation.v1.schema.json](operation.v1.schema.json)|
|[Delivery level](delivery-level.md)|The strongest send result proven so far.|—|
|[Grant and policy](grant-and-policy.md)|Explicit authority, denied by default.|—|

The version 1 JSON Schema files sit beside their pages. The version 1 snapshot schema is in [contracts](../contracts/snapshot.v1.schema.json). Readers validate records against the schema before using them; generated types are not validators.

The [examples](examples/) are fictional fixtures shared by format checks. They contain no real people, accounts, or messages.

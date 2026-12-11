# Fictional examples

> The Rust core must pass these.

These examples are synthetic fixtures for the version 1 schemas. Identifiers and message text are fictional; no real people, accounts, or messages are included.

|Example|Schema|
|---|---|
|[actor.json](actor.json)|[actor.v1.schema.json](../actor.v1.schema.json)|
|[adapter.json](adapter.json)|[adapter.v1.schema.json](../adapter.v1.schema.json)|
|[ask.json](ask.json)|[ask.v1.schema.json](../ask.v1.schema.json)|
|[delivery-level.json](delivery-level.json)|[delivery-level.v1.schema.json](../delivery-level.v1.schema.json)|
|[device.json](device.json)|[device.v1.schema.json](../device.v1.schema.json)|
|[draft.json](draft.json)|[draft.v1.schema.json](../draft.v1.schema.json)|
|[endpoint.json](endpoint.json)|[endpoint.v1.schema.json](../endpoint.v1.schema.json)|
|[event.json](event.json)|[event.v1.schema.json](../event.v1.schema.json)|
|[grant-and-policy.json](grant-and-policy.json)|[grant-and-policy.v1.schema.json](../grant-and-policy.v1.schema.json)|
|[item.json](item.json)|[item.v1.schema.json](../item.v1.schema.json)|
|[mailbox.json](mailbox.json)|[mailbox.v1.schema.json](../mailbox.v1.schema.json)|
|[operation.json](operation.json)|[operation.v1.schema.json](../operation.v1.schema.json)|
|[relay-envelope.json](relay-envelope.json)|[relay-envelope.v1.schema.json](../../contracts/relay-envelope.v1.schema.json)|
|[snapshot.json](snapshot.json)|[snapshot.v1.schema.json](../../contracts/snapshot.v1.schema.json)|
|[source.json](source.json)|[source.v1.schema.json](../source.v1.schema.json)|
|[transport.json](transport.json)|[transport.v1.schema.json](../../contracts/transport.v1.schema.json)|

The `invalid/` directory contains schema-rejection fixtures for every schema and semantic choice-rejection fixtures. `bindings/` contains paired draft-operation choice fixtures checked by `check-operation.cjs`. `npm test` runs all of them through the shared conformance runner.

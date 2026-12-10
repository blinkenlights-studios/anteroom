# Actor

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What it is

An entity with an identity that can send or receive. The three kinds are a person, a session, and a service or connector.

## Fields in words

Its kind and stable identity. Its [endpoint](endpoint.md) is kept separate. Signing keys belong to a wire mapping, not the core actor record.

## Rules

- The three actor kinds are distinct and exhaustive.
- An adapter is not an actor.
- An endpoint describes where an actor is reached; it does not change the actor's identity.

## Who creates and who reads

The core creates an actor when an owner enrolls a source or device. The core, adapters, and screens read it.

## Related contracts

[Nostr edge](../contracts/nostr-edge.md).

# ADR 0004: Storage ports and conformance

Status: Accepted

Date: 2026-12-10

## Context

The core needs durable local storage now, while future deployments may need a server-backed store. Storage choices must not change event or ownership semantics.

## Decision

Define storage through a shared port and conformance suite. Use SQLite first. Any later server store must pass the same suite before it can serve as a core store.

## Consequences

The core depends on the storage contract rather than a database implementation. New stores remain optional and cannot weaken ordering, durability, or refusal behavior.

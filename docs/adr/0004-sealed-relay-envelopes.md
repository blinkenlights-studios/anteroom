---
id: ADR-0004
title: Sealed, expiring relay envelopes
status: accepted
date: 2026-12-10
supersedes: []
superseded_by: []
tags: [relay, transport, security]
related: [contracts/relay-envelope.md, contracts/transport.md]
---

# ADR 0004: Sealed, expiring relay envelopes

## Context

A remote device may need a wake-up signal and a bounded way to collect an update. The relay must not become a second record store or an authority for actions.

## Decision

The relay carries sealed, encrypted envelopes with explicit expiry and bounded retention. It stores no record and carries no commands. Nostr and Buzz are edge transports only; the core depends on a transport port, not either service.

## Consequences

The owner remains authoritative. Expired envelopes are removed, and a receipt distinguishes stored, displayed, and collected states.

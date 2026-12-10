# ADR 0005: Sealed, expiring relay envelopes

Status: Accepted

Date: 2026-12-10

## Context

A remote device may need a wake-up signal and a bounded way to collect an update. The relay must not become a second record store or an authority for actions.

## Decision

The relay carries sealed, encrypted envelopes with explicit expiry and bounded retention. It stores no record and carries no commands. Nostr and Buzz are edge transports only; the core depends on a transport port, not either service.

## Consequences

The owner remains authoritative. Expired envelopes are removed, and a receipt distinguishes stored, displayed, and collected states.

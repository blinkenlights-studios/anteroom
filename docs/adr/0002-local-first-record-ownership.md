---
id: ADR-0002
title: Local-first records and event ownership
status: accepted
date: 2026-12-10
supersedes: []
superseded_by: []
tags: [records, ownership, sync]
related: [contracts/core-to-core-sync.md]
---

# ADR 0002: Local-first records and event ownership

## Context

Multiple screens and devices may observe the same work. They need a single, predictable place to resolve conflicting answers without relying on synchronized clocks.

## Decision

Keep the authoritative record local to its owner. Assign exactly one owner to each event, and never move ownership. Replicas are read-only and may lag. The first valid answer accepted by the owner wins; later answers are refused as already answered. Order decisions by the owner's record sequence, not wall-clock time.

## Consequences

A disconnected replica may display stale information but cannot resolve an event. Replication improves reach without creating competing authorities.

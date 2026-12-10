---
id: ADR-0006
title: Send replies by default, review on request
status: proposed
date: 2026-12-11
supersedes: []
superseded_by: []
tags: [replies, voice, ux, config]
related: [contracts/reply-delivery.md, contracts/voice-input.md]
---

# ADR 0006: Send replies by default, review on request

## Context

Answering an agent should take one action, including by live voice or push-to-talk. A reply may still reach another system, so the owner must always see where it goes and be able to stop a mistake.

## Decision

- A reply sends when the owner confirms it: one tap, Enter, or releasing push-to-talk. The destination is shown before and after sending.
- Every sent reply has a short undo window before it leaves the device. The length is a setting.
- Push-to-talk sends on release. An optional spoken read-back can confirm the words first.
- Review before send is a setting, off by default. It can be turned on for everything, per agent, or per destination (for example, anything that posts outside the owner's own tools). When it is on, editing the content or the destination invalidates the review.

## Consequences

The default path is fast. Safety rests on the visible destination, the undo window and the opt-in review setting. The reply-delivery and voice-input contracts must cover the undo window and the review setting before this decision is accepted.

## Options considered

- Draft first by default, with direct and voice send as opt-ins: safer, but slower for the common case and awkward for live voice.
- Send with no undo: simplest, but a mistaken reply can't be stopped.

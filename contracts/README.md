# Contracts

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

These language-neutral pages define what crosses a boundary, who owns it, and how failures are refused. Shared nouns are defined in [primitives](../primitives/README.md). Every specification here is design material; this change adds no product implementation.

|Contract|Boundary|
|---|---|
|[Adapter capabilities](adapter-capabilities.md)|Capabilities a source integration declares.|
|[Ask hold](ask-hold.md)|A live request held until a decision or timeout.|
|[Core-to-core sync](core-to-core-sync.md)|Read-only event and row copies between cores.|
|[Create task](create-task.md)|A deliberate request to create a provider item.|
|[Decision channel](decision-channel.md)|A one-shot decision for an exact pending action.|
|[Follow-up](follow-up.md)|A new turn sent to an idle session.|
|[Intake and journal](intake-and-journal.md)|Source observations converted into durable events.|
|[Local channels](local-channels.md)|Separate local paths for intake, decisions, and administration.|
|[Nostr edge](nostr-edge.md)|Mapping between core events and Nostr records.|
|[Plug-in manifest](plugin-manifest.md)|Capabilities declared by a plug-in.|
|[Relay envelope](relay-envelope.md)|A bounded, encrypted message passed through a relay.|
|[Reply delivery](reply-delivery.md)|A reviewed draft sent to its exact target.|
|[Snapshot and cursor](snapshot-and-cursor.md)|A consistent read view and its position.|
|[Source route](source-route.md)|A core-owned reader and reviewed operation path.|
|[Transport](transport.md)|How a screen or core reaches another core.|
|[Voice input](voice-input.md)|Editable text supplied to a bound field.|

## Shared rules

- Every event has one authoritative owner. Replicas may be stale and cannot resolve an event for its owner.
- Persist a durable write before making an external call.
- Under load, drop status events before higher-priority work; only a live ask may hold a connection.
- Unavailable data is stale, never empty. A missing response is not approval.
- Use the refusal words `stale`, `already answered`, `owner offline`, `contested`, `queued offline`, `unknown`, `expired`, `superseded`, and `refused` consistently.
- A breaking contract change requires a new version. A reader refuses a version it does not understand.
- Examples are fictional and contain no real account or message data.

## Conformance

The shared conformance suite must exercise each contract's rules and refusals against every implementation before that implementation is used. The suite must not treat generated types as input validation.

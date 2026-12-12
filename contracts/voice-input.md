# Voice input

> The Rust core must pass these.

## What crosses

A voice adapter sends `begin`, `final`, `cancel`, or `error` with an utterance identifier and field binding. Only recognized text crosses the boundary.

## Status and evidence

Design-only specification. The version 1 schema, examples, and flow check are validated by `npm test`; no runtime implementation evidence is included.

## Who defines and implements

The host screen defines the field binding and destination. The voice adapter implements recognition.

## Rules

- The host owns the destination; the adapter owns recognition.
- A final result is editable text, never a send or approval.
- A stale binding leaves the existing draft untouched.
- A voice flow's destination draft carries the matching field ID, session, and recipient; its `revision` carries the bound `fieldVersion`. Its ask ID and occurrence match the binding for a reply; both are absent for a follow-up.

## Refusals and failure

An unknown or stale binding is refused without changing the draft. Cancellation and recognition errors do not submit text.

## Versions

The voice message is versioned independently from the target field. Version 1 is defined by [voice-message.v1.schema.json](voice-message.v1.schema.json) (`VoiceMessageV1`), requiring `version` (`1`), `kind` (`begin`, `final`, `cancel`, or `error`), `utteranceId`, and `binding` (`fieldId`, `fieldVersion`, `session`, `recipient`, and optional paired `askId` and `occurrence`). Only `final` carries `text`, only `error` carries `error`, and `begin` and `cancel` carry neither.

## Checks

A future behavioral suite must verify field binding, editable output, cancellation, error handling, and that recognized text cannot send or approve an action.

## Tracer proposal for the host screen

Recognition still only edits the bound draft. The trusted screen owns the separate push-to-talk release gesture. Release authorizes one plain text message to the displayed destination and starts a three-second local undo timer. When it fires, submit the unchanged draft through the existing reply channel. Undo, editing or losing the host cancels it. Any action executed by Anteroom needs a separate confirmation of the exact action. No recognized words can count as that confirmation.

In the Mac tracer release fills the editable field. Every turn, including Live call, needs a visible review and a separate confirmation before the three-second undo window begins. Stop cancels recording, staged turns and playback. A submitted turn cannot be recalled. Only the corresponding reply may play while that call is active.

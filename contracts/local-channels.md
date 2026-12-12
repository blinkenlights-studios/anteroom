# Local channels

> The Rust core must pass these.

## What crosses

Local intake, decisions, and administration travel over separate channels on one device.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines and serves the channels. Source adapters use intake, trusted screens use decisions, and an owner-controlled administration interface manages enrollment and policy.

## Rules

- A source process and a decision screen never share an authority-bearing channel.
- Local channel access is restricted to the intended operating-system account.
- Intake cannot submit a decision or administer policy.
- A local path is not proof of caller identity; decisions require the trusted-screen checks in the [decision channel](decision-channel.md).
- On takeover the exclusive desktop owner retires the previous agent bindings, including those for removed members. Publish fresh bindings only after the read, decision and agent listeners have each answered a frame. A client may send immediately on publication.

## Refusals and failure

A caller using the wrong channel or lacking the required identity is refused. If trust cannot be established, the channel grants no authority.

## Versions

Channel messages use the versioned contract for their operation.

## Checks

Check channel separation, caller identity and refusal of requests that cross channel boundaries. Test the first send on binding appearance without a separate readiness wait, and reject old tokens after restart.

## Related contracts

[Decision channel](decision-channel.md), [adapter capabilities](adapter-capabilities.md).

## Read-only desktop owner

With a roster in read-only mode the screen can still read the roster, questions and historical threads. The roster response includes `readOnly`. Do not publish bindings, accept agent calls, dispatch pending work or accept decisions in this mode. A restart into read-only mode must preserve the previous thread and leave the agent listener unreachable. The [work view](snapshot-and-cursor.md#desktop-work-view) is read-only in every mode.

## Native desktop messages

The native launcher enables the reviewed [message operation](../CORE-API.md#native-messages) on the decision channel. Check source health, the screen grant and any selected task or card before launch. Pin a card to the same open occurrence and revision at confirmation. Use the separate action executable for first mate messages, card replies and versioned card actions. Record a message ID before launch. An identical repeat returns its status and a changed request with that ID fails. An interrupted launch stays unknown. Reads never dispatch. Keep read-only owners unable to launch any action.

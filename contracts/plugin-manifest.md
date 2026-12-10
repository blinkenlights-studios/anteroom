# Plug-in manifest

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What crosses

A plug-in declares a versioned protocol and its capabilities over a local socket or standard input and output.

## Status and evidence

Design-only specification. No implementation evidence is included in this change.

## Who defines and implements

The core defines and enforces the manifest. Each plug-in implements only its declared capabilities.

## Rules

- Capabilities are `read`, `ingest`, `deliver`, `decide`, and `admin`.
- No capability is granted by default.
- Only first-party code runs inside the core; plug-ins run across a declared boundary.
- A plug-in may be released independently, but cannot expand its permissions at runtime.

## Refusals and failure

An action outside the manifest or an unsupported protocol version is refused.

## Versions

The manifest and message protocol are versioned explicitly.

## Checks

The conformance suite verifies that each capability is denied unless declared and that a plug-in cannot exceed its manifest.

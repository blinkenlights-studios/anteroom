# ADR 0001: Shared Rust core

Status: Accepted

Date: 2026-12-10

## Context

The first release must share core behavior across macOS, Linux, iOS, and Android. A platform-specific core would duplicate rules and make contract parity difficult to maintain.

## Decision

Use one shared Rust core. Keep native screens as thin platform layers: SwiftUI on Apple platforms and Kotlin on Android. Pin the Rust toolchain in `rust-toolchain.toml` and use a project-scoped environment; never install it globally.

## Consequences

The shared core owns contract behavior and conformance tests. Windows and web are outside the first-release minimum and require a separate scope decision.

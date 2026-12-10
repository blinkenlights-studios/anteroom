# Source

> Imported 2026-12-10 from internal planning; the Rust core must pass these.

## What it is

An enrolled origin of observations. An unenrolled source is ignored.

## Fields in words

The source's declared adapter and run mode, its endpoint, and the core that owns it.

## Rules

- One core owns each source; ownership is fixed at enrollment.
- If two cores claim one source, mark it contested and refuse sends until the owner resolves the conflict.
- Only the source resolves a row.
- A source read through a command uses one core-owned reader. A write requires the source's guarded operation or an explicit experimental opt-in.

## Who creates and who reads

The owner enrolls a source. The core reads it, records its events, and enforces its policy.

## Related contracts

[Source route](../contracts/source-route.md), [adapter capabilities](../contracts/adapter-capabilities.md).

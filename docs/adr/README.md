# Architecture decision records

One decision per file. Read this table first, then open only the records you need.

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-rust-shared-core.md) | Shared Rust core | accepted |
| [0002](0002-local-first-record-ownership.md) | Local-first records and event ownership | accepted |
| [0003](0003-storage-ports-and-conformance.md) | Storage ports and conformance | accepted |
| [0004](0004-sealed-relay-envelopes.md) | Sealed, expiring relay envelopes | accepted |
| [0005](0005-release-one-scope.md) | Release-one scope | accepted |
| [0006](0006-send-by-default-review-on-request.md) | Send replies by default, review on request | proposed |

## Format

Each record starts with metadata: `id`, `title`, `status` (proposed, accepted, superseded or deprecated), `date`, `supersedes`, `superseded_by`, `tags` and `related` (contract files it touches). Then come three short sections: Context, Decision and Consequences, plus Options considered where there was a real choice.

## Rules

- Keep each record to one screen.
- Never rewrite an accepted record. A new record supersedes it, and both link to each other.
- A proposed record is not yet a rule. Code and contracts follow accepted records only.
- Add each new record to this table in the same change.

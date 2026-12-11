# Contributing to anteroom

Thanks for wanting to help. This repository is in early development and carries the community kit only — there is no product code yet, so most contributions today are documentation, workflows, and issue reports.

Rust formatting, linting, and tests run in CI and inside the repository's Nix development shell.

## Issues first

Open or pick an issue before starting a pull request. Ideas should start in [GitHub Discussions](https://github.com/blinkenlights-studios/anteroom/discussions). The `linked issue` check requires a directive line such as `Refs #123` for an open issue in this repository; `dependabot[bot]` and `github-actions[bot]` pull requests are exempt.

## Asking a question or reporting a problem

- Questions and ideas: [GitHub Discussions](https://github.com/blinkenlights-studios/anteroom/discussions)
- Bugs, feature requests, adapter requests, documentation issues: use the matching issue form
- Security vulnerabilities: private vulnerability reporting per [SECURITY.md](SECURITY.md) — never a public issue

## Opening a pull request

1. Branch from `main`. Keep one logical change per pull request.
2. Write the pull-request title in Conventional Commits form: `type(scope): summary` — for example, `feat(core): queue answers per agent` or `docs: expand contributing guide`. Allowed types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`. The title check rejects anything else. Because merges are squashed, the pull-request title becomes the commit message on `main`.
3. Sign off every commit: `git commit -s`. The DCO check requires a `Signed-off-by` trailer on each commit that matches the commit's author.
4. Push and open the pull request. CI runs the checks below; a maintainer reviews and squashes on merge.

## Checks this repository runs

Every pull request runs these checks:

| Check | What it does |
| --- | --- |
| `schema conformance` | Checks schemas, examples, ordered flows and cross-step bindings using AJV |
| `rust` | Checks the pinned Rust toolchain, `cargo fmt`, `cargo clippy`, and `cargo test` on Linux and macOS |
| `actionlint` | Validates the workflow YAML and the shell fragments inside it |
| `linked issue` | Requires an open-issue directive except for `dependabot[bot]` and `github-actions[bot]`; other bots must also link an issue |
| `markdownlint` | Lints Markdown files against `.markdownlint.jsonc` |
| `typos` | Catches spelling mistakes across the repository |
| `gitleaks` | Scans the git history for committed secrets |
| `conventional commit title` | Validates the pull-request title against Conventional Commits |
| `dco` | Requires a `Signed-off-by` trailer matching the author on every commit (Dependabot's own updates are accepted with their standard sign-off) |

The `linked issue` job runs from [.github/workflows/linked-issue.yml](.github/workflows/linked-issue.yml) on pull-request events. All other checks run from [.github/workflows/ci.yml](.github/workflows/ci.yml) at pinned versions, downloading the binaries from their GitHub releases and verifying each download's SHA-256 checksum before use.

In addition, OSSF Scorecard analyzes the default branch weekly (see [.github/workflows/scorecard.yml](.github/workflows/scorecard.yml)), and Dependabot keeps the pinned GitHub Actions and Cargo dependencies up to date (see [.github/dependabot.yml](.github/dependabot.yml)).

Release automation comes with the first release; how it authenticates gets decided then.

## Running the checks locally

The checks run on Linux x86-64 binaries; on macOS or another architecture, substitute the matching asset from each release page. The versions match the pins in the workflow.

```sh
# linked-issue behavior suite (requires bash, jq and Python 3)
python3 -m unittest discover -s tests -v

# actionlint
curl -fsSL -o actionlint.tar.gz \
  "https://github.com/rhysd/actionlint/releases/download/v1.7.12/actionlint_1.7.12_linux_amd64.tar.gz"
sha256sum actionlint.tar.gz   # 8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8
tar -xzf actionlint.tar.gz actionlint && ./actionlint -color

# markdownlint
npx -y markdownlint-cli2@0.24.2 "**/*.md" "#node_modules"

# typos
curl -fsSL -o typos.tar.gz \
  "https://github.com/crate-ci/typos/releases/download/v1.53.0/typos-v1.53.0-x86_64-unknown-linux-musl.tar.gz"
sha256sum typos.tar.gz   # e9f7ad767336661a22b4977e929bdb8fef3d3d1ddb630e0cace651058e762681
tar -xzf typos.tar.gz && ./typos --hidden --exclude .git

# gitleaks
curl -fsSL -o gitleaks.tar.gz \
  "https://github.com/gitleaks/gitleaks/releases/download/v8.30.1/gitleaks_8.30.1_linux_x64.tar.gz"
sha256sum gitleaks.tar.gz   # 551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb
tar -xzf gitleaks.tar.gz && ./gitleaks detect --no-banner --redact

# rust checks (inside the pinned Nix development shell)
nix develop --command sh -c '
  rustc --version
  cargo fmt --check
  cargo clippy --locked --all-targets -- -D warnings
  cargo test --locked
'
```

## Licence

This repository is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

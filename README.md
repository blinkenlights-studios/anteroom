# anteroom

One list for every agent you run: each agent's asks wait in one place until you answer. Anteroom is early; the application isn't ready to install.

## Status

Anteroom is in early development. The application is not ready to install. Watch the repository or [Discussions](https://github.com/blinkenlights-studios/anteroom/discussions) for progress.

## Rust development environment

The repository pins Rust in `rust-toolchain.toml` and provides it through a Nix development shell. Nix is the only Rust provider; the shell reads the toolchain file through rust-overlay and `flake.lock` pins the Nix inputs. The shell supports Apple Silicon macOS, x86-64 Linux and ARM64 Linux.

Install Nix with flake support on your machine. On older Nix installations, enable flake commands for this invocation without changing global settings:

```sh
nix --extra-experimental-features "nix-command flakes" develop
```

Once flake support is enabled, enter the shell with:

```sh
nix develop
```

The first run fetches the locked Nix inputs and the pinned Rust components. Inside the shell, check the selected tools with:

```sh
rustc --version
cargo --version
rustfmt --version
clippy-driver --version
```

On every supported system, the shell provides a C compiler, linker, GNU Make and pkg-config. Linux shells also include GNU Binutils. No global Rust or mise setup is needed. CMake and Ninja are omitted until a crate in this repository requires them.

## What lives here today

This repository carries the community kit and the product's design foundations:

- [Contributing](CONTRIBUTING.md) — how to propose changes and what the checks expect
- [Code of conduct](CODE_OF_CONDUCT.md)
- [Support](SUPPORT.md) — where to ask questions
- [Security](SECURITY.md) — how to report vulnerabilities privately
- [Design documents](docs/README.md) — the product vision and an index of current and planned material
- Issue forms, a pull-request template, and automation: CI checks, Dependabot, OSSF Scorecard

## Questions and ideas

- Questions and ideas belong in [GitHub Discussions](https://github.com/blinkenlights-studios/anteroom/discussions).
- Bugs, feature requests, adapter requests and documentation issues use the matching issue form.
- Suspected vulnerabilities go through private vulnerability reporting — see [SECURITY.md](SECURITY.md). Never open a public issue for a security problem.

## Contributing

Pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for the pull-request conventions (a Conventional Commits title and a DCO sign-off on every commit) and for the checks this repository runs.

## Licence

This repository is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

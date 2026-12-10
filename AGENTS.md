# Repository instructions

## Public content

This is a public repository. Do not add secrets, private hostnames or IP addresses, computer names, email addresses, personal details, or links to private repositories. The DCO `Signed-off-by` trailer required on each commit is the one exception: it names the commit author. Use fictional examples and generic identifiers. Keep business and commercial material out of this repository.

## Contracts and architecture

- Update and review the language-neutral contract before changing code that crosses its boundary.
- Add or update the shared conformance checks before implementing a contract change.
- Keep the shared core in Rust and support macOS, Linux, iOS, and Android from the first release. Build platform-native screens as thin layers over the shared core.
- When Rust is added, pin its toolchain in `rust-toolchain.toml` and use the repository's Nix development shell. Never install Rust globally.

## Contributions

- Use a Conventional Commit subject and include a DCO `Signed-off-by` trailer on every commit.
- Do not add tool-attribution or co-author lines.
- Write in plain language and keep examples fictional.
- Only the maintainer merges pull requests. Agents never merge, enable auto-merge, or approve a PR to get it merged; open drafts, mark ready when checks pass, and leave the merge to the maintainer.

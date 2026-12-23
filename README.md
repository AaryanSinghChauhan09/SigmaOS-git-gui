# SigmaOS-git-gui

> Terminal git client — session and repository manager for SigmaOS

A TUI/CLI git client: browse repositories, manage pinned/bookmarked repos,
and run common git operations without leaving the terminal.

## Details

- **Kind:** binary (`sigmaos_git_gui`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-git-gui <open|list> [repo-path]
sigmaos-git-gui bookmark / pinned   # manage saved repos
sigmaos-git-gui --help
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-git-gui](https://github.com/AaryanSinghChauhan09/SigmaOS-git-gui)
- [SigmaOS-git-gui](https://github.com/AaryanSinghChauhan09/SigmaOS-git-gui)

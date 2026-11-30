# SigmaOS-git-gui

Terminal git client session and repository manager for SigmaOS.

## Features

- Git session management (open/close, file selection, commit messages)
- Session state machine (Idle → Browsing → Reviewing → Committing → Pushing)
- Repository bookmarks with pinning, persisted to `$XDG_STATE_HOME/sigmaos/git-gui/`
- Full CLI: `open`, `bookmark`, `list`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## See Also

- [SigmaOS Wiki](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging)

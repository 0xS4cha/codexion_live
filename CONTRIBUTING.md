# Contributing

Thanks for your interest in Codexion Live. Bug reports, ideas and pull requests are welcome.

By taking part you agree to follow the [code of conduct](CODE_OF_CONDUCT.md).

## Reporting a bug or suggesting an idea

Open an issue with the templates provided. For a bug, say what you did, what you expected and what happened, with your OS, the bridge version (`./codexion_live --version`) and the command you ran.

Security issues are the exception: report them privately, as described in [SECURITY.md](SECURITY.md).

## Making a change

1. For anything larger than a small fix, open an issue first so we can agree on the approach.
2. Set up the project with [Getting started](docs/getting-started.md).
3. Make your change on a branch, with tests where it makes sense (unit tests live in a `#[cfg(test)] mod tests` at the bottom of each file in `src/`).
4. Run `make check`. It runs what CI runs: `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.
5. Open a pull request that explains what changes and why.

## Conventions

- Code, logs and docs are in English.
- Format with `make fmt`; clippy warnings are errors.
- A change to the WebSocket messages must update `src/protocol.rs` tests and [docs/protocol.md](docs/protocol.md), and stay compatible with the [visualizer](https://github.com/0xS4cha/codexion_visualizer).
- A new option goes in `src/cli.rs` and in the options table of [docs/usage.md](docs/usage.md).
- Comments explain why, not what the code does.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org): `feat(scope): …`, `fix(scope): …`, `docs: …`.

## License

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).

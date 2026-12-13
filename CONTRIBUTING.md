# Contributing to MangoFetch CLI

Thanks for taking the time to contribute.

## Prerequisites

- [Rust](https://rustup.rs/) `stable` toolchain (Edition 2021, with `rustfmt` and `clippy` components)
- [Git](https://git-scm.com/)

No Node.js, pnpm, or frontend tooling is required for CLI development.

## Building the CLI

```bash
git clone https://github.com/julesklord/mangofetch-cli.git
cd mangofetch-cli
cargo build -p mangofetch-cli
```

Run the CLI directly during development:

```bash
cargo run -p mangofetch-cli -- --help
cargo run -p mangofetch-cli -- check
cargo run -p mangofetch-cli -- download https://example.com/video --yes
```

Build a release binary:

```bash
cargo build -p mangofetch-cli --release
```

The binary will be at `target/release/mangofetch` (or `target/release/mangofetch.exe` on Windows).

## Project Structure

```
mangofetch-cli/          # Thin CLI binary crate (clap entrypoint + unit tests)
└── src/
    └── main.rs          # Subcommand dispatch to mangofetch_cli_common
scripts/                 # Live smoke tests (daily_test.py, test_urls.json)
cargo-deny.toml          # License, advisory, and source checks
```

Shared CLI subcommands, themes, progress bars, output formatters, and download engines live in **`mangofetch-cli-common`** and **`mangofetch-core`** inside the [`julesklord/mangofetch`](https://github.com/julesklord/mangofetch) repository. See the [Local Development](README.md#local-development) section in `README.md` for overriding those dependencies with `[patch."https://github.com/julesklord/mangofetch.git"]`.

## Before Opening a Pull Request

Run these checks locally:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
MANGOFETCH_OFFLINE=1 cargo test --workspace --bins --tests
```

All three must pass cleanly before submitting.

## What to Work On

- **CLI wrapper & packaging**: CLI UX, flag ergonomics, test coverage in `mangofetch-cli/src/main.rs`, and `scripts/` tooling.
- **Shared CLI / Core / Extractors**: Shared subcommand behavior belongs in `mangofetch-cli-common`, and platform downloaders implementing `PlatformDownloader` belong in `mangofetch-core` (`julesklord/mangofetch`).
- **Documentation**: Improvements to `README.md`, examples, and `docs/index.html`.

## Commit Style

Follow [Conventional Commits](https://www.conventionalcommits.org/): `feat:`, `fix:`, `refactor:`, `docs:`, `chore:`. Keep the subject under 72 characters.

## Security Issues

Do not file public issues for security problems. See [SECURITY.md](SECURITY.md).

## License

By contributing you agree that your changes are licensed under [GPL-3.0-or-later](LICENSE).

<table border="0">
  <tr>
    <td width="200" align="center" valign="top">
      <img src="docs/assets/logo.svg" width="180" alt="MangoFetch logo">
    </td>
    <td valign="top">
      <h1>mangofetch-cli</h1>
      <p><strong>Fast, Tropical, Pure Rust CLI.</strong><br/>
      <em>The scriptable, non-interactive command-line interface frontend of the mangoSuite.</em></p>
      <p>
        <a href="https://crates.io/crates/mangofetch-cli"><img src="https://img.shields.io/crates/v/mangofetch-cli?style=plastic&color=blue" alt="Crates.io"></a>
        <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue?style=plastic" alt="License GPL-3.0"></a>
        <img src="https://img.shields.io/badge/Built%20With-Rust-red?style=plastic&logo=rust" alt="Built with Rust">
        <img src="https://img.shields.io/badge/Architecture-Asynchronous-brightgreen?style=plastic" alt="Async">
        <img src="https://img.shields.io/badge/Concurrency-Tokio-purple?style=plastic" alt="Tokio">
      </p>
    </td>
  </tr>
</table>

---

<!--toc:start-->
- [Overview](#overview)
- [The mangoSuite](#the-mangosuite)
- [Cross-Platform Compatibility](#cross-platform-compatibility)
- [CLI Installation](#cli-installation)
  - [Via Cargo (Recommended)](#via-cargo-recommended)
  - [From Source](#from-source)
- [Usage & Command Reference](#usage--command-reference)
- [Environment Variables](#environment-variables)
- [Local Development](#local-development)
- [Testing](#testing)
- [License](#license)
<!--toc:end-->

## Overview

`mangofetch-cli` is a thin, scriptable command-line download utility designed for fast, asynchronous execution. It is built for server environments, cron jobs, CI pipelines, and users who prefer a pure CLI without the interactive TUI.

It delegates subcommands, themes, output formatting, and progress bars to **`mangofetch-cli-common`**, powered by the **`mangofetch-core`** engine (`PlatformRegistry::with_default_platforms()`), supporting native extractors, BitTorrent/magnet links, P2P relay transfers, and `yt-dlp` across 1000+ platforms.

## The mangoSuite

`mangofetch-cli` is part of the `mangoSuite` modular stack:
* **[mangofetch](https://github.com/julesklord/mangofetch)**: Core engine SDK (`mangofetch-core`), shared CLI runner (`mangofetch-cli-common`), plugin SDK (`mangofetch-plugin-sdk`), and interactive Ratatui TUI (`mangofetch`).
* **[mangofetch-cli](https://github.com/julesklord/mangofetch-cli)** (This repo): Non-interactive, scriptable pure-CLI frontend (`v0.2.0`).
* **[mangofetch-gui](https://github.com/julesklord/mangofetch-gui)**: Hardware-accelerated desktop GUI built with `egui` & `eframe`.

## Cross-Platform Compatibility

- **Operating Systems:** Windows (10/11), macOS, GNU/Linux, and BSD.
- **Architectures:** AMD64, ARM64, and ARMv7.
- **Atomic Dependency Provisioning:** `mangofetch-core` detects missing tools (`yt-dlp`, `ffmpeg`), downloads standalone binaries into temporary staging files, verifies `--version` and SHA-256 checksums, and commits them atomically.

---

## CLI Installation

### Via Cargo (Recommended)

Install the CLI to your system path:

```zsh
cargo install mangofetch-cli
```

> [!NOTE]
> The compiled binary is named `mangofetch`. Installing both `mangofetch` and `mangofetch-cli` writes to the same `mangofetch` binary name (`cargo install` `--force` replaces the previous binary).

### From Source

```zsh
git clone https://github.com/julesklord/mangofetch-cli.git
cd mangofetch-cli
cargo build --release
```

The release binary will be written to `target/release/mangofetch`.

---

## Usage & Command Reference

A subcommand is required when running `mangofetch-cli`:

```zsh
mangofetch [GLOBAL_FLAGS] <command> [args]
```

**Global Flags:** `-v, --verbose`, `--theme <brutalist|zen|auto>` (default: `auto`), `--ascii-only`, `-h, --help`, `-V, --version`.

### Command List

| Command | Key Options / Args | Description |
| :--- | :--- | :--- |
| `mangofetch download <url>` | `-o/--output`, `-q/--quality`, `--video-format`, `--audio-format`, `--audio-quality`, `-a/--audio-only`, `-y/--yes` | Download media from a URL, magnet link, or `p2p:` code. Exits with status `1` on failure. |
| `mangofetch download-multiple <file>` | `-o/--output`, `--video-format`, `--audio-format`, `--audio-quality`, `-y/--yes` | Batch process links from a text file. |
| `mangofetch info <url>` | `<url>` | View metadata card without downloading. |
| `mangofetch send <file>` | `<file>` | Share a local file via the P2P relay (`p2p:` code). |
| `mangofetch list` | `--active`, `--queued`, `--completed`, `--failed` | View current queue and recovery items. |
| `mangofetch clean` | `--finished`, `--failed`, `--logs` | Clear finished/failed queue entries or old log files (>7d / >100MB). |
| `mangofetch config` | `get <key>`, `set <key> <val>`, `list` | Inspect or update `settings.json`. |
| `mangofetch check` | — | Verify system dependencies (`yt-dlp`, `FFmpeg`). |
| `mangofetch update` | — | Atomically update managed external binaries. |
| `mangofetch logs` | `--tail <lines>` (default `20`) | View recent download and engine logs. |
| `mangofetch about` | `version`, `roadmap`, `changelog`, `terms` | Show version, licensing, changelog, and roadmap details. |

### Quick Examples

```zsh
# Non-interactive video download
mangofetch download "https://www.youtube.com/watch?v=aqz-KE-bpKQ" --yes

# Audio-only extraction with zen theme
mangofetch --theme zen download "https://www.youtube.com/watch?v=aqz-KE-bpKQ" --audio-only -o ./Music --yes
```

---

## Environment Variables

| Variable | Purpose |
| :--- | :--- |
| `MANGOFETCH_DATA_DIR` | Override the application data directory (`settings.json`, `recovery.json`, logs, managed `bin/`). |
| `MANGOFETCH_OFFLINE` | Set `1` or `true` to disable automatic network binary downloads/freshness checks. |
| `MANGOFETCH_RELAY` | Override the default P2P relay address (`relay.tonho.wtf:9009`). |
| `TWITCH_CLIENT_ID` | Optional Twitch GQL client ID for native Twitch metadata lookup (otherwise falls back to `yt-dlp`). |

---

## Local Development

`mangofetch-cli` pulls `mangofetch-cli-common` (and transitively `mangofetch-core` and `mangofetch-plugin-sdk`) from `https://github.com/julesklord/mangofetch.git`. To develop against a local checkout of `mangofetch`, add a `[patch]` section to your workspace `Cargo.toml`:

```toml
[patch."https://github.com/julesklord/mangofetch.git"]
mangofetch-cli-common = { path = "../../forks/mangofetch/mangofetch-cli-common" }
mangofetch-core = { path = "../../forks/mangofetch/mangofetch-core" }
mangofetch-plugin-sdk = { path = "../../forks/mangofetch/mangofetch-plugin-sdk" }
```

---

## Testing

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
MANGOFETCH_OFFLINE=1 cargo test --workspace --bins --tests
```

To run the rotating multi-platform live smoke test script (`scripts/test_urls.json` using `--yes`):

```bash
python3 scripts/daily_test.py
```

---

## License

<p align="center">
  Built by <a href="https://github.com/julesklord">Jules</a> and collaborators.<br>
  Released under the GPL-3.0-or-later License.
</p>

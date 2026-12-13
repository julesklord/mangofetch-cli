# 🗺️ MangoFetch Engineering Roadmap

> **Authoritative Context:** We prioritize modularity, memory safety, and minimal dependency bloat across the `mangoSuite` (`mangofetch-cli` + `mangofetch-core` `v0.8.2`).

## Executive Summary

`mangofetch-cli` provides the dedicated non-interactive CLI frontend for MangoFetch. It now delegates all CLI command parsing, dispatch, formatting, and progress reporting directly to `mangofetch-cli-common` and `mangofetch-core` (from `julesklord/mangofetch`), keeping this crate lean and strictly synchronized with the core engine.

---

## 🟢 Completed Phases (mangoSuite v0.3.x – v0.8.2)

- **[x] Standalone CLI Split (`mangofetch-cli` `v0.1.x` – `v0.2.0`):** Decoupled pure headless CLI execution from the `ratatui` TUI repository for CI, cron jobs, and server automation.
- **[x] Shared `mangofetch-cli-common` Integration & `v0.8.2` Parity:** Eliminated duplicated CLI modules by consuming `mangofetch-cli-common = "0.8.2"` and `PlatformRegistry::with_default_platforms()` directly from `mangofetch-core` `v0.8.2`.
- **[x] Queue & CLI Reliability Fixes:** Wired `--audio-only` through `EnqueueRequest`, scoped `wait_for_queue` exit codes to newly enqueued tasks, and enforced clean non-zero exits on failure.
- **[x] Atomic Binary Provisioning & Error Surfacing:** Synced `mangofetch-core` `v0.8.2` atomic `yt-dlp`/`ffmpeg` updates, auth/cookie/IP error classification, and fallback extractor diagnostics.
- **[x] Automated Smoke Test Refresh:** Updated `scripts/test_urls.json` with verified live URLs across platforms and updated `scripts/daily_test.py` to run non-interactively with `--yes`.

---

## 🟡 Next Up: Parity & Usability (v0.9.x)

- **[ ] GUI & Extractor Parity:** Align `mangofetch-gui` (`egui`/`eframe`) with `mangofetch-core` `v0.8.2` and sync upstream extractor improvements.
- **[ ] Short CLI Aliases (`mango`):** Evaluate optional `mango` short wrapper aliases (`d`, `dm`, `ls`, `cfg`, etc.).
- **[ ] Cookie-Aware Test Matrix:** Extend `scripts/daily_test.py` with optional cookie-profile coverage for login-walled platforms (e.g., Reddit).

---

## 🟠 Ecosystem & Extensibility (v1.0.0)

- **[ ] Plugin SDK Stabilization:** Finalize `ABI_VERSION` guarantees for `mangofetch-plugin-sdk` and plugin management CLI subcommands.
- **[ ] Distributed Swarm & P2P Relay Hardening:** Expand `MANGOFETCH_RELAY` swarm features, resume support, and multi-instance queue coordination.

---

## 🛡️ Continuous Auditing & Quality Standards

1. **Dependency & Advisory Hygiene:** Run `cargo deny check`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings`.
2. **Offline-Safe Testing:** Keep CLI unit tests fast under `MANGOFETCH_OFFLINE=1` alongside isolated live downloads via `MANGOFETCH_DATA_DIR`.
3. **Documentation Alignment:** Keep `README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, and `docs/index.html` aligned with `mangofetch-cli-common` and `mangofetch-core`.

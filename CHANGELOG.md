# Changelog

All notable changes to **PLER** are documented in this file.

## [v0.1.0] - 2026-12-07

### Added
- **Native Rust Desktop GUI (`pler-desktop`)** built with `egui` / `eframe` (zero WebView / zero Electron):
  - DeepSeek Harness-inspired Dark & Light design system (`theme.rs`).
  - 3-column desktop frame with collapsible left sidebar rail, `HeroShell` welcome canvas, streaming conversation timeline, amber `ApprovalPanel`, and right inspector dock (`Diffs`, `Terminal`, `Harness`).
  - In-process embedding of `codex-app-server` + `codex-core` + `exec-server` + OS Sandbox (`backend.rs`).
  - Self-contained `arg0_dispatch()` startup support so the single `pler-desktop` binary handles sandbox & `apply_patch` helpers across Linux, macOS, and Windows.
  - Built-in **9Router Settings** modal with live `/v1/models` fetching and `~/.pler/config.toml` persistence.
- **Built-in 9Router LLM Provider (`9router`)**:
  - Default endpoint `https://router-v2.rafaelvito.online/v1` (OpenAI Responses API SSE streaming).
  - Default model `Astra` with full agentic tool capabilities (`UnifiedExec`, `apply_patch` Freeform, skills, plugins).
  - Support for `PLER_API_KEY` / `NINE_ROUTER_API_KEY` env vars and `experimental_bearer_token` fallback.
- **Isolated Configuration Home (`~/.pler`)** with `PLER_HOME` override support and `pler.config.example.toml` template.
- **CLI Binary (`pler`)** retaining the full Ratatui TUI and headless execution modes.
- **GitHub Actions CI/CD**:
  - Multi-OS CI workflow (`.github/workflows/ci.yml`) for Linux, macOS, and Windows.
  - Automated multi-platform Release workflow (`.github/workflows/release.yml`) publishing stripped release archives and `SHA256SUMS.txt`.

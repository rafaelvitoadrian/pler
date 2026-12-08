# AGENTS.md — Guide for AI Coding Agents & Developers

This file defines the architecture, conventions, build commands, and guardrails for working on **PLER** (`rafaelvitoadrian/pler`).

---

## Project Summary

**PLER** is a native **Rust** Desktop Agent Harness (zero WebView, zero Electron) combining:
1. **Native Desktop GUI (`codex-rs/pler-desktop/`)**: Built with `egui` + `eframe`, porting the 3-column layout and dark/light design tokens of DeepSeek Harness.
2. **Embedded Agent Harness (`codex-rs/core/`, `app-server/`, `exec-server/`, `sandboxing/`)**: Derived from OpenAI Codex (`codex-rs`) and embedded **in-process** via `codex-app-server-client::InProcessAppServerClient`.
3. **Default LLM Router (`9router`)**: Configured in `codex-rs/model-provider-info/src/lib.rs` to stream via OpenAI Responses API (`/v1/responses` SSE) from `https://router-v2.rafaelvito.online/v1` with default model **`Astra`**.
4. **CLI / TUI (`codex-rs/cli/`, `codex-rs/tui/`)**: Standalone `pler` binary with Ratatui TUI and headless `exec`/`review`/`app-server` subcommands.

---

## Key Files & Ownership Map

| Path | Responsibility |
| :--- | :--- |
| `codex-rs/pler-desktop/src/main.rs` | Entrypoint, `#![recursion_limit = "256"]`, `codex_arg0::arg0_dispatch()`, CLI flags, `eframe` window bootstrap. |
| `codex-rs/pler-desktop/src/theme.rs` | DeepSeek Harness dark & light palettes (`PlerPalette`), column geometry constants, `apply_pler_theme()`. |
| `codex-rs/pler-desktop/src/state.rs` | Reactive UI state (`PlerAppState`), streaming delta aggregation, approval queue, unit tests. |
| `codex-rs/pler-desktop/src/backend.rs` | Tokio actor running `InProcessAppServerClient`, 9Router `/v1/models` fetcher, `~/.pler/config.toml` reader/writer. |
| `codex-rs/pler-desktop/src/ui.rs` | 3-column GUI: collapsible Sidebar, HeroShell/ChatView, ApprovalPanel, InputBar, Right Inspector (`Diffs`/`Terminal`/`Harness`), Settings modal. |
| `codex-rs/model-provider-info/src/lib.rs` | Built-in `9router` provider (`NINE_ROUTER_*`), `create_nine_router_provider()`, `PLER_API_KEY` / `NINE_ROUTER_API_KEY` fallback. |
| `codex-rs/core/src/config/mod.rs` | Default `model_provider_id = "9router"` and default `model = "Astra"`. |
| `codex-rs/models-manager/src/model_info.rs` | Fallback `ModelInfo` enabling `UnifiedExec`, `apply_patch` (`Freeform`), skills, and plugins for `Astra` & custom router models. |
| `codex-rs/utils/home-dir/src/lib.rs` | `PLER_HOME` env override and default `~/.pler` home directory. |
| `.github/workflows/ci.yml` | Multi-OS CI (Ubuntu, macOS, Windows). |
| `.github/workflows/release.yml` | Multi-OS Release builds producing Windows `.exe`/`.zip`, macOS `.tar.gz`, Linux `.tar.gz`, and `SHA256SUMS.txt`. |

---

## Build, Test & Verification Commands

Always run Cargo commands from inside **`codex-rs/`** so `rust-toolchain.toml` (`1.99.1`) is automatically selected:

```bash
cd codex-rs

# Fast typecheck for Desktop GUI
cargo check -p pler-desktop

# Run Desktop GUI unit tests
cargo test -p pler-desktop -- --nocapture

# Typecheck CLI / TUI binary
cargo check -p codex-cli --bin pler

# Build release Desktop binary (fast, stripped)
CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_STRIP=symbols \
  cargo build --release -p pler-desktop --bin pler-desktop
```

---

## Coding & Safety Guardrails

1. **Never commit API keys or tokens** — Keep secrets in `~/.pler/config.toml` or `PLER_API_KEY` environment variables; only commit sanitized templates (`pler.config.example.toml`).
2. **Respect workspace clippy lints** — `codex-rs/Cargo.toml` denies `unwrap_used`, `redundant_clone`, `uninlined_format_args`, etc. Use explicit `f32` literals (e.g. `0.5_f32`) for `egui::Stroke::new`.
3. **Keep `#![recursion_limit = "256"]` in `pler-desktop/src/main.rs`** — Required for `--release` builds that monomorphize `codex_app_server::message_processor::MessageProcessor::handle_initialized_client_request`.
4. **Keep V8 sidecar crates excluded by default** — `code-mode-host`, `code-mode-runtime`, `plugin-host`, and `v8-poc` live in `codex-rs/Cargo.toml` `[workspace].exclude` so standard builds do not clone multi-GB Chromium V8 submodules.
5. **Preserve `codex_arg0::arg0_dispatch()` at the start of `main()`** — Allows the single `pler-desktop` binary to execute internal OS sandbox and `apply_patch` helpers on Linux, macOS, and Windows.

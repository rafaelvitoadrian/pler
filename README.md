<div align="center">

# PLER

**Ultra-Lightweight Native Rust Desktop Agent Harness**  
*Zero WebView • Zero Electron • OpenAI Codex Rust Harness • DeepSeek Harness Desktop Aesthetic • 9Router Streaming (`Astra`)*

[![CI](https://github.com/rafaelvitoadrian/pler/actions/workflows/ci.yml/badge.svg)](https://github.com/rafaelvitoadrian/pler/actions/workflows/ci.yml)
[![Release](https://github.com/rafaelvitoadrian/pler/actions/workflows/release.yml/badge.svg)](https://github.com/rafaelvitoadrian/pler/actions/workflows/release.yml)
[![Latest Release](https://img.shields.io/github/v/release/rafaelvitoadrian/pler?include_prereleases&style=flat-square)](https://github.com/rafaelvitoadrian/pler/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg?style=flat-square)](./LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.99.1-orange.svg?style=flat-square)](https://www.rust-lang.org/)

</div>

---

## Overview

**PLER** is a self-contained, native **Rust** coding agent desktop application and CLI/TUI harness built for speed, low memory footprint, and full OS-level execution safety.

Instead of bundling a heavy Chromium/Electron browser runtime, **PLER** renders its entire desktop interface directly on the GPU via **`egui` / `eframe`** (pure Rust) and embeds the complete **`codex-core` + `codex-app-server` + `exec-server`** agent harness **in-process**, routed by default to **9Router** (`https://router-v2.rafaelvito.online/v1`) with model **`Astra`**.

### Key Highlights

- **100% Native Rust Desktop GUI (`pler-desktop`)** — No WebView, no Node.js runtime, minimal RAM usage, instant startup, 60fps streaming UI.
- **DeepSeek Harness-Inspired 3-Column Layout** — Ported dark & light design tokens (`neutral-bluish` surfaces, DeepSeek Blue accents, diff green/red gutters):
  - **Collapsible Left Sidebar** (`272px` → `54px` icon rail) with `+ New Session`, workspace badge, persisted thread history (`thread/list` & `thread/resume`), dark/light theme toggle, and Settings modal.
  - **Center Workspace** with `HeroShell` welcome canvas, real-time token streaming markdown & code blocks, collapsible `ReasoningRow`, shell execution & `apply_patch` diff cards, and an amber `ApprovalPanel` docked above the composer.
  - **Right Inspector Dock** with **Diffs**, **Terminal**, and **Harness** (live plan steps & subsystem telemetry) tabs.
- **Full OpenAI Codex Agent Harness** — Runs `submission_loop()` and `run_turn()` in-process via `InProcessAppServerClient`:
  - Pre-turn hooks, skills/plugins injection, and automatic context compaction.
  - Parallel tool execution via `ToolRouter` → `ToolOrchestrator`.
  - Policy & approval gate (`execpolicy` + interactive human approval / Guardian).
  - Native tools: `unified_exec` (shell/PTY), `apply_patch` (freeform diffs), `view_image`, MCP (`rmcp-client`), and multi-agent subagents.
  - OS-level sandboxing via `exec-server` + `network-proxy` (**macOS Seatbelt**, **Linux Landlock/Seccomp/Bubblewrap**, **Windows Restricted Token**).
- **9Router Native Streaming** — Built-in `9router` provider speaking OpenAI Responses API (`/v1/responses` SSE) with live `/v1/models` fetching directly from the Desktop GUI.
- **Standalone CLI & TUI (`pler`)** — Includes the full Ratatui terminal UI and headless automation commands (`pler exec`, `pler review`, `pler app-server`).

---

## Architecture

```text
+-------------------------------------------------------------------+
|  PLER Desktop UI (Native Rust egui / eframe — Zero WebView)       |
|  Left Sidebar | Hero / Streaming Chat / Approval | Right Dock     |
+---------------------------------+---------------------------------+
                                  | In-Process JSON-RPC (codex-app-server-client)
                                  v
+-------------------------------------------------------------------+
|  codex-core (Agent Harness) — Default Provider: 9Router (Astra)   |
|  1. submission_loop() -> terima Op / TurnInput                    |
|  2. run_turn():                                                   |
|     - Pre-turn hooks, skill/plugin injection, auto-compaction     |
|     - Stream ke LLM 9Router (Responses API via SSE)               |
|     - Terima delta teks/reasoning -> kirim Event ke Desktop UI    |
|     - Terima Tool Call -> ToolRouter -> ToolOrchestrator          |
+----------------+---------------------------------+----------------+
                 |                                 |
                 v                                 v
+---------------------------------+ +-------------------------------+
|  Approval & Policy Layer        | |  Non-Shell Tools              |
|  - execpolicy rules             | |  - apply_patch, view_image    |
|  - User prompt / Guardian AI    | |  - MCP tools (rmcp-client)    |
+----------------+----------------+ |  - Multi-agent subagents      |
                 |                  |  - Skills & Plugins           |
                 v                  +-------------------------------+
+-------------------------------------------------------------------+
|             exec-server + OS Sandbox + Network Proxy              |
|  macOS: Seatbelt (.sbpl) | Linux: Landlock/Seccomp/bwrap | Win    |
+-------------------------------------------------------------------+
```

---

## Quickstart

### Option 1: Download Prebuilt Binary (Recommended)

Download the latest native binary for your platform from [GitHub Releases](https://github.com/rafaelvitoadrian/pler/releases):

| Platform | Desktop GUI Archive | CLI / TUI Archive |
| :--- | :--- | :--- |
| **Linux (`x86_64`)** | `pler-desktop-linux-x86_64.tar.gz` | `pler-cli-linux-x86_64.tar.gz` |
| **macOS (`arm64`)** | `pler-desktop-macos-arm64.tar.gz` | `pler-cli-macos-arm64.tar.gz` |
| **Windows (`x86_64`)** | `pler-desktop-windows-x86_64.zip` | `pler-cli-windows-x86_64.zip` |

Extract and run:

```bash
tar -xzf pler-desktop-linux-x86_64.tar.gz
export PLER_API_KEY="sk-your-9router-key"
./pler-desktop --cwd /path/to/your/project
```

### Option 2: Build from Source

#### Prerequisites
- **Rust** `1.99.1` (automatically selected via `codex-rs/rust-toolchain.toml`)
- **Linux only**: `pkg-config` and `libssl-dev` (`sudo apt-get install pkg-config libssl-dev`)
- **macOS / Windows**: standard Xcode CLT or MSVC Build Tools

#### Build & Run

```bash
git clone https://github.com/rafaelvitoadrian/pler.git
cd pler/codex-rs

# Run Native Rust Desktop GUI
cargo run --release -p pler-desktop -- --cwd /path/to/your/project

# Or run the Native Terminal UI (CLI/TUI)
cargo run --release -p codex-cli --bin pler
```

---

## Configuration

PLER stores its isolated configuration, SQLite session state, and rollout history in **`~/.pler/`** (overridable via `PLER_HOME`).

Copy [`pler.config.example.toml`](./pler.config.example.toml) to `~/.pler/config.toml`:

```toml
model_provider = "9router"
model = "Astra"
approval_policy = "on-request"
sandbox_mode = "workspace-write"

[model_providers.9router]
name = "9Router"
base_url = "https://router-v2.rafaelvito.online/v1"
wire_api = "responses"
env_key = "PLER_API_KEY"
# Optional if you prefer storing the token in config instead of env:
# experimental_bearer_token = "sk-your-9router-key"
supports_websockets = false
```

### Supplying Your 9Router API Key
You can provide your key in any of four ways (highest priority first):
1. CLI flag: `pler-desktop --api-key "sk-..."`
2. Environment variable: `export PLER_API_KEY="sk-..."` (or `NINE_ROUTER_API_KEY`)
3. Desktop GUI: click **⚙ 9Router Settings** in the bottom-left sidebar and click **Save & Reload Harness**
4. Config file: `experimental_bearer_token` under `[model_providers.9router]` in `~/.pler/config.toml`

### CLI Options (`pler-desktop`)

```text
Usage: pler-desktop [OPTIONS]

Options:
  -C, --cwd <CWD>            Working directory for the agent workspace
  -m, --model <MODEL>        Default 9Router model name (defaults to Astra)
      --base-url <BASE_URL>  9Router base URL (defaults to https://router-v2.rafaelvito.online/v1)
      --api-key <API_KEY>    9Router API key [env: PLER_API_KEY]
  -h, --help                 Print help
```

---

## Security, Sandboxing & Approval Policy

Every command or file edit requested by the LLM passes through `ToolOrchestrator` before touching your machine:

| Sandbox Preset | Behavior |
| :--- | :--- |
| **Read-only** | Commands can read files only; writes and network access are blocked by OS sandbox. |
| **Workspace Write** *(default)* | Writes are confined to the selected workspace root; system paths remain protected. |
| **Full Access** | Unsandboxed execution (use only in trusted/isolated environments). |

| Approval Policy | Behavior |
| :--- | :--- |
| **Ask on Request** *(default)* | Prompts via the Desktop `ApprovalPanel` (`Approve`, `Allow for Session`, `Decline`, `Cancel Turn`) whenever an action needs elevation. |
| **Ask Unless Trusted** | Prompts for every untrusted command. |
| **Auto Approve** | Runs permitted commands automatically without prompting. |

---

## Repository Structure

```text
pler/
├── .github/workflows/
│   ├── ci.yml                 # Cross-platform build & test CI (Linux, macOS, Windows)
│   └── release.yml            # Multi-OS release builds + SHA256SUMS + GitHub Release
├── pler.config.example.toml   # Sample ~/.pler/config.toml for 9Router + Astra
├── CHANGELOG.md               # Release history
└── codex-rs/
    ├── pler-desktop/          # Native Rust Desktop GUI (egui/eframe, zero WebView)
    │   ├── src/main.rs        # CLI args, arg0_dispatch() self-helper, eframe bootstrap
    │   ├── src/theme.rs       # DeepSeek Harness dark/light tokens & layout geometry
    │   ├── src/state.rs       # Reactive UI state, streaming items, approvals, tests
    │   ├── src/backend.rs     # In-process codex-app-server actor + 9Router /v1/models
    │   └── src/ui.rs          # 3-column Desktop UI (Sidebar, Hero/Chat/Approval, Right Dock)
    ├── model-provider-info/   # Built-in 9Router provider & config override merging
    ├── core/                  # Agent harness (submission_loop, run_turn, ToolOrchestrator)
    ├── app-server/            # JSON-RPC app-server & in-process transport
    ├── exec-server/           # Process & filesystem execution boundary
    ├── sandboxing/            # OS Sandbox (Seatbelt / Landlock+Seccomp+bwrap / Windows)
    ├── network-proxy/         # Managed network policy proxy
    ├── models-manager/        # Model capability metadata (UnifiedExec, apply_patch, skills)
    ├── tui/                   # Native Ratatui terminal UI
    └── cli/                   # `pler` multitool CLI binary
```

---

## CI/CD & Release Pipeline

- **CI (`.github/workflows/ci.yml`)**: Automatically runs `cargo test -p pler-desktop`, `cargo check -p pler-desktop`, and `cargo check -p codex-cli --bin pler` on **Ubuntu**, **macOS**, and **Windows** on every push/PR to `main`.
- **Release (`.github/workflows/release.yml`)**: Triggered automatically when pushing a version tag (`git tag v0.1.0 && git push origin v0.1.0`) or manually via **Actions → Release → Run workflow**. Builds stripped `--release` binaries for Linux, macOS (Apple Silicon), and Windows, computes `SHA256SUMS.txt`, and publishes a GitHub Release with all downloadable packages.

---

## Credits & License

- Agent harness backend derived from [OpenAI Codex](https://github.com/openai/codex) (`Apache-2.0`).
- Desktop UI design tokens and 3-column layout inspired by [DeepSeek Harness](https://github.com/deepseek-ai/deepseek-harness) (`MIT`).
- Licensed under the [Apache-2.0 License](./LICENSE).

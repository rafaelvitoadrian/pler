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

## Screenshots

### Dark Mode (Default) — 3-Column Desktop Frame & Live Harness Inspector
![PLER Desktop Dark Mode](./docs/assets/pler-desktop-dark.png)

### Light Mode — DeepSeek Harness Palette
![PLER Desktop Light Mode](./docs/assets/pler-desktop-light.png)

### 9Router & Harness Settings Modal
![PLER 9Router Settings](./docs/assets/pler-desktop-settings.png)

---

## Overview

**PLER** is a self-contained, native **Rust** coding agent desktop application and CLI/TUI harness built for speed, low memory footprint, and full OS-level execution safety.

Instead of bundling a heavy Chromium/Electron browser runtime, **PLER** renders its entire desktop interface directly on the GPU via **`egui` / `eframe`** (pure Rust) and embeds the complete **`codex-core` + `codex-app-server` + `exec-server`** agent harness **in-process**, routed by default to **9Router** (`https://router-v2.rafaelvito.online/v1`) with model **`Astra`**.

### Key Highlights

- **100% Native Rust Desktop GUI (`pler-desktop`)** — No WebView, no Node.js runtime, minimal RAM usage, instant startup, 60fps streaming UI.
- **DeepSeek Harness-Inspired 3-Column Layout** — Ported dark & light design tokens (`neutral-bluish` surfaces, DeepSeek Blue accents, diff green/red gutters):
  - **Collapsible Left Sidebar** (`272px` → `54px` icon rail) with `+ New Session`, workspace badge, persisted thread history (`thread/list` & `thread/resume`), Dark/Light theme toggle, and Settings modal.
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

### Option 1: Download Prebuilt `.exe` / Binary (Recommended)

Download directly from [GitHub Releases](https://github.com/rafaelvitoadrian/pler/releases):

| Platform | Desktop GUI | CLI / TUI |
| :--- | :--- | :--- |
| **Windows (`x86_64`)** | **`pler-desktop-windows-x86_64.exe`** *(direct runnable `.exe`)* / `pler-desktop-windows-x86_64.zip` | **`pler-cli-windows-x86_64.exe`** / `pler-cli-windows-x86_64.zip` |
| **macOS (`arm64`)** | `pler-desktop-macos-arm64.tar.gz` | `pler-cli-macos-arm64.tar.gz` |
| **Linux (`x86_64`)** | `pler-desktop-linux-x86_64.tar.gz` | `pler-cli-linux-x86_64.tar.gz` |

#### Run on Windows (`.exe`)
Double-click **`pler-desktop-windows-x86_64.exe`** or launch from PowerShell:
```powershell
$env:PLER_API_KEY="sk-your-9router-key"
.\pler-desktop-windows-x86_64.exe --cwd C:\path\to\your\project
```

#### Run on Linux / macOS
```bash
tar -xzf pler-desktop-linux-x86_64.tar.gz
export PLER_API_KEY="sk-your-9router-key"
./pler-desktop --cwd /path/to/your/project
```

### Option 2: Build from Source

```bash
git clone https://github.com/rafaelvitoadrian/pler.git
cd pler/codex-rs

# Run Native Rust Desktop GUI
cargo run --release -p pler-desktop -- --cwd /path/to/your/project

# Or run the Native Terminal UI (CLI/TUI)
cargo run --release -p codex-cli --bin pler
```

See [docs/install.md](./docs/install.md) for OS-specific build prerequisites.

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
1. **Desktop GUI**: click **⚙ 9Router Settings** in the bottom-left sidebar and click **Save & Reload Harness**.
2. **Environment variable**: `export PLER_API_KEY="sk-..."` (or `NINE_ROUTER_API_KEY`).
3. **CLI flag**: `pler-desktop --api-key "sk-..."`.
4. **Config file**: `experimental_bearer_token` under `[model_providers.9router]` in `~/.pler/config.toml`.

---

## Documentation

- [Getting Started](./docs/getting-started.md) — First-run guide for Windows `.exe`, macOS, and Linux.
- [Installing & Building](./docs/install.md) — Prebuilt downloads and building from source.
- [Configuration](./docs/config.md) — `~/.pler/config.toml`, `9router`, models, and env vars.
- [Sandboxing & Approval Policy](./docs/sandbox.md) — OS sandbox backends and interactive approval gates.
- [AGENTS.md](./AGENTS.md) — Architecture map, build commands, and coding guardrails for AI agents & developers.
- [CONTRIBUTING.md](./CONTRIBUTING.md) — Development workflow, PR guidelines, and automated release steps.
- [SECURITY.md](./SECURITY.md) — Security model and vulnerability disclosure policy.
- [CHANGELOG.md](./CHANGELOG.md) — Version history.

---

## CI/CD & Release Pipeline

- **CI ([`.github/workflows/ci.yml`](./.github/workflows/ci.yml))**: Runs `cargo test -p pler-desktop`, `cargo check -p pler-desktop`, and `cargo check -p codex-cli --bin pler` across **Ubuntu**, **macOS**, and **Windows** on every push/PR to `main`.
- **Release ([`.github/workflows/release.yml`](./.github/workflows/release.yml))**: Triggered on any `v*` tag push or manual `workflow_dispatch`. Builds stripped `--release` binaries for Windows (standalone `.exe` + `.zip`), macOS (`arm64`), and Linux (`x86_64`), generates `SHA256SUMS.txt`, and publishes a GitHub Release automatically.

---

## Credits & License

- Agent harness backend derived from [OpenAI Codex](https://github.com/openai/codex) (`Apache-2.0`).
- Desktop UI design tokens and 3-column layout inspired by [DeepSeek Harness](https://github.com/deepseek-ai/deepseek-harness) (`MIT`).
- Licensed under the [Apache-2.0 License](./LICENSE).

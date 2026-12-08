# Contributing to PLER

Thank you for your interest in contributing to **PLER**! Whether you are improving the native Rust Desktop GUI, extending the Codex-based agent harness, adding new 9Router capabilities, or improving documentation, your contributions are welcome.

---

## Development Setup

### Prerequisites
- **Rust `1.99.1`** via [`rustup`](https://rustup.rs/) (automatically picked up from `codex-rs/rust-toolchain.toml`).
- **Linux**: `pkg-config` and `libssl-dev` (`sudo apt-get install pkg-config libssl-dev`).
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio Build Tools (MSVC C++ workload).

### Clone & Verify Locally

```bash
git clone https://github.com/rafaelvitoadrian/pler.git
cd pler/codex-rs

# Run Desktop GUI tests
cargo test -p pler-desktop -- --nocapture

# Check both Desktop GUI and CLI/TUI
cargo check -p pler-desktop
cargo check -p codex-cli --bin pler

# Launch the Desktop GUI in dev mode
export PLER_API_KEY="sk-your-9router-key"
cargo run -p pler-desktop -- --cwd /path/to/workspace
```

---

## Project Architecture & Where to Make Changes

- **Desktop UI & Theme (`codex-rs/pler-desktop/`)**:
  - Visual tokens & dark/light palettes → `src/theme.rs`
  - UI components (Sidebar, Hero, Chat cards, ApprovalPanel, Right Inspector, Settings modal) → `src/ui.rs`
  - State & streaming reducers → `src/state.rs`
  - Embedded harness RPC bridge → `src/backend.rs`
- **LLM Provider & Routing**:
  - Built-in `9router` provider defaults → `codex-rs/model-provider-info/src/lib.rs`
  - Default provider & model resolution → `codex-rs/core/src/config/mod.rs`
  - Model tool capabilities → `codex-rs/models-manager/src/model_info.rs`
- **Agent Harness Core**:
  - Turn loop & tool orchestration → `codex-rs/core/src/session/` and `codex-rs/core/src/tools/`
  - OS Sandboxing & network proxy → `codex-rs/sandboxing/`, `codex-rs/exec-server/`, `codex-rs/network-proxy/`

---

## Pull Request Guidelines

1. **Branch from `main`** with a descriptive name (`feat/...`, `fix/...`, `docs/...`).
2. **Never commit secrets or real API keys** (keep personal keys in `~/.pler/config.toml` or `PLER_API_KEY`).
3. **Pass all local checks** before opening a PR:
   ```bash
   cd codex-rs
   cargo test -p pler-desktop
   cargo check -p pler-desktop
   cargo check -p codex-cli --bin pler
   ```
4. **Update documentation** (`README.md`, `CHANGELOG.md`, `AGENTS.md`, or `docs/`) when adding user-facing features or configuration options.
5. Ensure the GitHub Actions **CI** workflow (Ubuntu, macOS, Windows) is green on your PR.

---

## Releasing a New Version

Releases are automated via `.github/workflows/release.yml`:

```bash
# Update version in codex-rs/pler-desktop/Cargo.toml & CHANGELOG.md, then:
git tag v0.2.0
git push origin v0.2.0
```

GitHub Actions will automatically build and publish:
- Windows standalone executables (`pler-desktop-windows-x86_64.exe`, `pler-cli-windows-x86_64.exe`) and `.zip` archives
- macOS (`arm64`) `.tar.gz` archives
- Linux (`x86_64`) `.tar.gz` archives
- `SHA256SUMS.txt`

---

## License

By contributing to PLER, you agree that your contributions will be licensed under the [Apache-2.0 License](./LICENSE).

# Installing & Building PLER

## Prebuilt Binaries (Recommended)

Download ready-to-run executables from [GitHub Releases](https://github.com/rafaelvitoadrian/pler/releases):

- **Windows (`x86_64`)**: `pler-desktop-windows-x86_64.exe` (standalone runnable `.exe`), `pler-cli-windows-x86_64.exe`, or `.zip` bundles.
- **macOS (`arm64`)**: `pler-desktop-macos-arm64.tar.gz`, `pler-cli-macos-arm64.tar.gz`.
- **Linux (`x86_64`)**: `pler-desktop-linux-x86_64.tar.gz`, `pler-cli-linux-x86_64.tar.gz`.

Verify integrity with `SHA256SUMS.txt`.

## Building from Source

### Prerequisites
- Rust `1.99.1` (`rustup` automatically reads `codex-rs/rust-toolchain.toml`)
- **Linux**: `sudo apt-get install pkg-config libssl-dev`
- **macOS**: Xcode Command Line Tools
- **Windows**: Visual Studio Build Tools (MSVC C++)

### Build Commands

```bash
git clone https://github.com/rafaelvitoadrian/pler.git
cd pler/codex-rs

# Build Desktop GUI (fast stripped release)
CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_STRIP=symbols \
  cargo build --release -p pler-desktop --bin pler-desktop

# Build CLI / TUI binary
CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_STRIP=symbols \
  cargo build --release -p codex-cli --bin pler
```

Outputs will be in `codex-rs/target/release/pler-desktop` (or `.exe`) and `codex-rs/target/release/pler` (or `.exe`).

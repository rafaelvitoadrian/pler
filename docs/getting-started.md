# Getting Started with PLER

PLER is a native **Rust Desktop Agent Harness** (zero WebView / zero Electron) powered by the OpenAI Codex Rust agent engine (`codex-core`, `exec-server`, OS Sandbox) and **9Router** streaming LLM (`Astra`).

## 1. Download & Launch

### Windows (`.exe`)
1. Download **`pler-desktop-windows-x86_64.exe`** from [GitHub Releases](https://github.com/rafaelvitoadrian/pler/releases).
2. Double-click to launch, or run via PowerShell:
   ```powershell
   $env:PLER_API_KEY="sk-your-9router-key"
   .\pler-desktop-windows-x86_64.exe --cwd C:\path\to\your\project
   ```

### macOS & Linux
Download the `.tar.gz` archive for your platform from [GitHub Releases](https://github.com/rafaelvitoadrian/pler/releases), extract, and run:
```bash
export PLER_API_KEY="sk-your-9router-key"
./pler-desktop --cwd /path/to/your/project
```

## 2. Configure 9Router

Open **⚙ 9Router Settings** in the bottom-left sidebar of PLER Desktop, enter your 9Router API key, choose your model (default: **`Astra`**), and click **Save & Reload Harness**. Settings are persisted to `~/.pler/config.toml`.

## 3. Start Coding

- Pick a starter prompt or type your request in the composer (`Enter` to send, `Shift+Enter` for newline).
- Watch live token streaming, collapsible reasoning, shell outputs, and diffs in the right inspector dock.
- Approve or decline elevated commands directly in the amber **ApprovalPanel**.

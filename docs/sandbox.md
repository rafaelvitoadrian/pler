# Sandboxing & Approval Policy in PLER

PLER inherits the full OS-level sandboxing and approval architecture from OpenAI Codex (`codex-rs/sandboxing/`, `codex-rs/exec-server/`, `codex-rs/network-proxy/`).

## OS-Level Sandbox Backends

- **Linux**: Landlock + Seccomp + Bubblewrap (`bwrap`) + PID namespace.
- **macOS**: Seatbelt (`sandbox-exec` with `.sbpl` policies).
- **Windows**: Restricted Token / AppContainer (`windows-sandbox-rs`).

## Sandbox Presets

1. **`read-only`** — Model can inspect files but cannot modify disk or access network.
2. **`workspace-write`** *(default)* — Writes are restricted to the active workspace directory.
3. **`danger-full-access`** — Disables OS sandbox enforcement (use only in trusted environments).

## Interactive Approval Gate

When `approval_policy = "on-request"` (default), elevated shell commands or patches pause in `ToolOrchestrator` and surface an amber **ApprovalPanel** in `pler-desktop` with four explicit choices:
- **Approve** (run once)
- **Allow for Session** (cache approval for this session)
- **Decline** (reject command, let the agent continue)
- **Cancel Turn** (interrupt the turn immediately)

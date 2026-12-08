# Security Policy

## Security Model in PLER

PLER executes agent-requested shell commands and file edits locally using the OpenAI Codex OS-level sandboxing & policy architecture:

- **OS Sandboxing (`codex-rs/sandboxing/` + `codex-rs/exec-server/`)**:
  - **Linux**: Landlock + Seccomp + Bubblewrap (`bwrap`) / PID namespace isolation.
  - **macOS**: Seatbelt (`sandbox-exec` with `.sbpl` profiles).
  - **Windows**: Restricted Token / AppContainer isolation.
- **Approval Gate (`ApprovalPanel` + `execpolicy`)**:
  - Default mode is `approval_policy = "on-request"` and `sandbox_mode = "workspace-write"`.
  - Any command or patch requiring elevation prompts the user explicitly in the Desktop UI before execution.
- **API Key & Credential Safety**:
  - Never hardcode 9Router or provider API keys in source code or commit `~/.pler/config.toml`.
  - Prefer passing keys via the `PLER_API_KEY` environment variable or storing them locally in `~/.pler/config.toml` with restricted file permissions (`chmod 600 ~/.pler/config.toml`).

## Reporting a Vulnerability

If you discover a security vulnerability in PLER (such as a sandbox escape, approval bypass, or credential leak):

1. **Do not** open a public GitHub issue with exploit details.
2. Report it privately via [GitHub Security Advisories](https://github.com/rafaelvitoadrian/pler/security/advisories/new).
3. Include reproduction steps, affected platform/OS, and potential impact. We will investigate and coordinate a fix promptly.

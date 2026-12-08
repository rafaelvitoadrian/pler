# Configuring PLER

PLER stores its configuration and session state in **`~/.pler/config.toml`** (override with `PLER_HOME`).

## Example `~/.pler/config.toml`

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
# Optional: store bearer token directly instead of using PLER_API_KEY env var
# experimental_bearer_token = "sk-your-9router-key"
supports_websockets = false
```

## Key Settings

| Key | Default | Description |
| :--- | :--- | :--- |
| `model_provider` | `"9router"` | Active LLM provider ID (`9router`, `openai`, `ollama`, `lmstudio`, etc.). |
| `model` | `"Astra"` | Default model slug sent to 9Router (`/v1/responses`). |
| `sandbox_mode` | `"workspace-write"` | OS sandbox policy: `read-only`, `workspace-write`, or `danger-full-access`. |
| `approval_policy` | `"on-request"` | Human approval gate: `on-request`, `untrusted`, or `never`. |
| `PLER_API_KEY` | *(env)* | Bearer token for 9Router (also accepts `NINE_ROUTER_API_KEY`). |
| `PLER_HOME` | `~/.pler` | Directory for `config.toml`, SQLite thread store, and rollout logs. |

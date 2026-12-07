//! Async Tokio actor that embeds the real `codex-app-server` + `codex-core` + `exec-server`
//! harness in-process and bridges it to the native Rust `egui` Desktop GUI.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicI64;
use std::sync::atomic::Ordering;

use anyhow::Context;
use chrono::DateTime;
use codex_app_server_client::DEFAULT_IN_PROCESS_CHANNEL_CAPACITY;
use codex_app_server_client::EmbeddedNetworkPolicy;
use codex_app_server_client::EnvironmentManager;
use codex_app_server_client::ExecServerRuntimeOptions;
use codex_app_server_client::InProcessAppServerClient;
use codex_app_server_client::InProcessClientStartArgs;
use codex_app_server_client::InProcessServerEvent;
use codex_app_server_protocol::AskForApproval as ProtoAskForApproval;
use codex_app_server_protocol::ClientRequest;
use codex_app_server_protocol::CommandExecutionApprovalDecision;
use codex_app_server_protocol::CommandExecutionRequestApprovalResponse;
use codex_app_server_protocol::CommandExecutionStatus;
use codex_app_server_protocol::ConfigWarningNotification;
use codex_app_server_protocol::FileChangeApprovalDecision;
use codex_app_server_protocol::FileChangeRequestApprovalResponse;
use codex_app_server_protocol::McpToolCallStatus;
use codex_app_server_protocol::PatchApplyStatus;
use codex_app_server_protocol::PatchChangeKind;
use codex_app_server_protocol::RequestId;
use codex_app_server_protocol::SandboxMode as ProtoSandboxMode;
use codex_app_server_protocol::ServerNotification;
use codex_app_server_protocol::ServerRequest;
use codex_app_server_protocol::Thread;
use codex_app_server_protocol::ThreadItem;
use codex_app_server_protocol::ThreadItemPayload;
use codex_app_server_protocol::ThreadListParams;
use codex_app_server_protocol::ThreadListResponse;
use codex_app_server_protocol::ThreadResumeParams;
use codex_app_server_protocol::ThreadResumeResponse;
use codex_app_server_protocol::ThreadStartParams;
use codex_app_server_protocol::ThreadStartResponse;
use codex_app_server_protocol::TurnInterruptParams;
use codex_app_server_protocol::TurnInterruptResponse;
use codex_app_server_protocol::TurnStartParams;
use codex_app_server_protocol::TurnStartResponse;
use codex_app_server_protocol::TurnStatus;
use codex_app_server_protocol::UserInput as ProtoUserInput;
use codex_arg0::Arg0DispatchPaths;
use codex_config::CloudConfigBundleLoader;
use codex_config::LoaderOverrides;
use codex_core::config::Config;
use codex_core::config::ConfigBuilder;
use codex_core::config::ConfigOverrides;
use codex_feedback::CodexFeedback;
use codex_model_provider_info::NINE_ROUTER_API_KEY_ENV_VAR;
use codex_model_provider_info::NINE_ROUTER_DEFAULT_BASE_URL;
use codex_model_provider_info::NINE_ROUTER_DEFAULT_MODEL;
use codex_model_provider_info::NINE_ROUTER_PROVIDER_ID;
use codex_protocol::protocol::SessionSource;
use codex_utils_home_dir::find_codex_home;
use serde::Deserialize;
use tokio::sync::mpsc;
use toml::Value as TomlValue;

use crate::state::ApprovalChoice;
use crate::state::ApprovalPreset;
use crate::state::BackendCommand;
use crate::state::ChatEntry;
use crate::state::ChatEntryKind;
use crate::state::FileDiffEntry;
use crate::state::ItemStatus;
use crate::state::PendingApproval;
use crate::state::PendingApprovalKind;
use crate::state::PlanStepState;
use crate::state::RouterSettings;
use crate::state::SandboxPreset;
use crate::state::ThreadSummary;
use crate::state::TokenStats;
use crate::state::UiEvent;
use crate::state::detect_platform_sandbox_label;

static NEXT_REQ_ID: AtomicI64 = AtomicI64::new(1);

fn next_request_id() -> RequestId {
    RequestId::Integer(NEXT_REQ_ID.fetch_add(1, Ordering::Relaxed))
}

#[derive(Deserialize)]
struct RouterModelsResponse {
    #[serde(default)]
    data: Vec<RouterModelEntry>,
}

#[derive(Deserialize)]
struct RouterModelEntry {
    id: String,
}

/// Reads initial 9Router settings from `~/.pler/config.toml` and environment variables.
pub fn load_initial_settings(
    cwd_override: Option<PathBuf>,
    model_override: Option<String>,
    base_url_override: Option<String>,
    api_key_override: Option<String>,
) -> RouterSettings {
    let mut settings = RouterSettings::default();
    if let Some(cwd) = cwd_override {
        settings.cwd = std::fs::canonicalize(&cwd).unwrap_or(cwd);
    }

    if let Ok(home) = find_codex_home() {
        let config_path = home.as_path().join("config.toml");
        if let Ok(raw) = std::fs::read_to_string(&config_path)
            && let Ok(parsed) = raw.parse::<toml::Table>()
        {
            if let Some(model) = parsed.get("model").and_then(TomlValue::as_str)
                && !model.trim().is_empty()
            {
                settings.model = model.to_string();
            }
            if let Some(sandbox) = parsed.get("sandbox_mode").and_then(TomlValue::as_str) {
                settings.sandbox = match sandbox {
                    "read-only" => SandboxPreset::ReadOnly,
                    "danger-full-access" => SandboxPreset::DangerFullAccess,
                    _ => SandboxPreset::WorkspaceWrite,
                };
            }
            if let Some(approval) = parsed.get("approval_policy").and_then(TomlValue::as_str) {
                settings.approval = match approval {
                    "untrusted" => ApprovalPreset::UnlessTrusted,
                    "never" => ApprovalPreset::Never,
                    _ => ApprovalPreset::OnRequest,
                };
            }
            if let Some(provider) = parsed
                .get("model_providers")
                .and_then(TomlValue::as_table)
                .and_then(|providers| providers.get(NINE_ROUTER_PROVIDER_ID))
                .and_then(TomlValue::as_table)
            {
                if let Some(base_url) = provider.get("base_url").and_then(TomlValue::as_str)
                    && !base_url.trim().is_empty()
                {
                    settings.base_url = base_url.to_string();
                }
                if let Some(token) = provider
                    .get("experimental_bearer_token")
                    .and_then(TomlValue::as_str)
                    && !token.trim().is_empty()
                {
                    settings.api_key = token.to_string();
                }
            }
        }
    }

    if settings.api_key.is_empty() {
        if let Ok(env_key) = std::env::var(NINE_ROUTER_API_KEY_ENV_VAR)
            && !env_key.trim().is_empty()
        {
            settings.api_key = env_key;
        } else if let Ok(env_key) = std::env::var("NINE_ROUTER_API_KEY")
            && !env_key.trim().is_empty()
        {
            settings.api_key = env_key;
        }
    }

    if let Some(model) = model_override
        && !model.trim().is_empty()
    {
        settings.model = model;
    }
    if let Some(base_url) = base_url_override
        && !base_url.trim().is_empty()
    {
        settings.base_url = base_url;
    }
    if let Some(api_key) = api_key_override
        && !api_key.trim().is_empty()
    {
        settings.api_key = api_key;
    }

    settings
}

pub fn save_settings_to_config(settings: &RouterSettings) -> anyhow::Result<PathBuf> {
    let home = find_codex_home().context("failed to resolve PLER home directory")?;
    std::fs::create_dir_all(home.as_path())
        .with_context(|| format!("failed to create {}", home.as_path().display()))?;
    let config_path = home.as_path().join("config.toml");

    let mut root: toml::Table = std::fs::read_to_string(&config_path)
        .ok()
        .and_then(|raw| raw.parse::<toml::Table>().ok())
        .unwrap_or_default();

    root.insert(
        "model_provider".to_string(),
        TomlValue::String(NINE_ROUTER_PROVIDER_ID.to_string()),
    );
    root.insert(
        "model".to_string(),
        TomlValue::String(settings.model.trim().to_string()),
    );
    root.insert(
        "sandbox_mode".to_string(),
        TomlValue::String(settings.sandbox.as_config_str().to_string()),
    );
    root.insert(
        "approval_policy".to_string(),
        TomlValue::String(settings.approval.as_config_str().to_string()),
    );

    let providers = root
        .entry("model_providers".to_string())
        .or_insert_with(|| TomlValue::Table(toml::Table::new()));
    if !providers.is_table() {
        *providers = TomlValue::Table(toml::Table::new());
    }
    if let Some(providers_table) = providers.as_table_mut() {
        let mut nine = providers_table
            .get(NINE_ROUTER_PROVIDER_ID)
            .and_then(TomlValue::as_table)
            .cloned()
            .unwrap_or_default();
        nine.insert("name".to_string(), TomlValue::String("9Router".to_string()));
        nine.insert(
            "base_url".to_string(),
            TomlValue::String(settings.base_url.trim().to_string()),
        );
        nine.insert(
            "wire_api".to_string(),
            TomlValue::String("responses".to_string()),
        );
        nine.insert(
            "env_key".to_string(),
            TomlValue::String(NINE_ROUTER_API_KEY_ENV_VAR.to_string()),
        );
        nine.insert("supports_websockets".to_string(), TomlValue::Boolean(false));
        if !settings.api_key.trim().is_empty() {
            nine.insert(
                "experimental_bearer_token".to_string(),
                TomlValue::String(settings.api_key.trim().to_string()),
            );
        } else {
            nine.remove("experimental_bearer_token");
        }
        providers_table.insert(NINE_ROUTER_PROVIDER_ID.to_string(), TomlValue::Table(nine));
    }

    let serialized = toml::to_string_pretty(&root).context("failed to serialize config.toml")?;
    std::fs::write(&config_path, serialized)
        .with_context(|| format!("failed to write {}", config_path.display()))?;
    Ok(config_path)
}

pub fn spawn_backend_actor(
    runtime: &tokio::runtime::Runtime,
    arg0_paths: Arg0DispatchPaths,
    egui_ctx: egui::Context,
    mut cmd_rx: mpsc::UnboundedReceiver<BackendCommand>,
    ui_tx: mpsc::UnboundedSender<UiEvent>,
) {
    runtime.spawn(async move {
        let mut client: Option<InProcessAppServerClient> = None;
        let mut current_settings = RouterSettings::default();

        loop {
            if let Some(active_client) = client.as_mut() {
                tokio::select! {
                    maybe_cmd = cmd_rx.recv() => {
                        let Some(cmd) = maybe_cmd else {
                            break;
                        };
                        handle_command(
                            cmd,
                            &mut client,
                            &mut current_settings,
                            &arg0_paths,
                            &ui_tx,
                            &egui_ctx,
                        ).await;
                    }
                    maybe_event = active_client.next_event() => {
                        match maybe_event {
                            Some(event) => {
                                forward_server_event(event, &ui_tx, &egui_ctx);
                            }
                            None => {
                                client = None;
                                emit(&ui_tx, &egui_ctx, UiEvent::Notice {
                                    is_error: true,
                                    message: "Embedded harness event stream closed.".to_string(),
                                });
                            }
                        }
                    }
                }
            } else {
                let Some(cmd) = cmd_rx.recv().await else {
                    break;
                };
                handle_command(
                    cmd,
                    &mut client,
                    &mut current_settings,
                    &arg0_paths,
                    &ui_tx,
                    &egui_ctx,
                )
                .await;
            }
        }

        if let Some(active_client) = client {
            let _ = active_client.shutdown().await;
        }
    });
}

fn emit(ui_tx: &mpsc::UnboundedSender<UiEvent>, ctx: &egui::Context, event: UiEvent) {
    let _ = ui_tx.send(event);
    ctx.request_repaint();
}

async fn handle_command(
    cmd: BackendCommand,
    client_slot: &mut Option<InProcessAppServerClient>,
    current_settings: &mut RouterSettings,
    arg0_paths: &Arg0DispatchPaths,
    ui_tx: &mpsc::UnboundedSender<UiEvent>,
    egui_ctx: &egui::Context,
) {
    match cmd {
        BackendCommand::Bootstrap(settings) => {
            *current_settings = settings.clone();
            if let Some(prev) = client_slot.take() {
                let _ = prev.shutdown().await;
            }
            match start_in_process_harness(&settings, arg0_paths).await {
                Ok((new_client, config, config_path)) => {
                    let active_model = config
                        .model
                        .clone()
                        .unwrap_or_else(|| NINE_ROUTER_DEFAULT_MODEL.to_string());
                    let base_url = config
                        .model_provider
                        .base_url
                        .clone()
                        .unwrap_or_else(|| NINE_ROUTER_DEFAULT_BASE_URL.to_string());
                    let has_api_key = config.model_provider.experimental_bearer_token.is_some()
                        || config.model_provider.api_key().ok().flatten().is_some();

                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::HarnessReady {
                            platform_sandbox: detect_platform_sandbox_label().to_string(),
                            config_path: config_path.display().to_string(),
                            active_model: active_model.clone(),
                            base_url: base_url.clone(),
                            has_api_key,
                        },
                    );

                    // Fetch live 9Router models in background.
                    let models_tx = ui_tx.clone();
                    let models_ctx = egui_ctx.clone();
                    let fetch_url = base_url;
                    let fetch_key = settings.api_key.clone();
                    tokio::spawn(async move {
                        if let Ok(models) = fetch_router_models(&fetch_url, &fetch_key).await {
                            emit(&models_tx, &models_ctx, UiEvent::ModelsLoaded(models));
                        }
                    });

                    // Load saved threads list.
                    if let Ok(threads) = fetch_thread_list(&new_client).await {
                        emit(ui_tx, egui_ctx, UiEvent::ThreadListLoaded(threads));
                    }

                    *client_slot = Some(new_client);
                }
                Err(err) => {
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::HarnessError(format!("Failed to start PLER harness: {err:#}")),
                    );
                }
            }
        }
        BackendCommand::SaveAndReload(settings) => {
            match save_settings_to_config(&settings) {
                Ok(path) => {
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::Notice {
                            is_error: false,
                            message: format!("Saved configuration to {}", path.display()),
                        },
                    );
                }
                Err(err) => {
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::HarnessError(format!("Failed to save config: {err:#}")),
                    );
                }
            }
            Box::pin(handle_command(
                BackendCommand::Bootstrap(settings),
                client_slot,
                current_settings,
                arg0_paths,
                ui_tx,
                egui_ctx,
            ))
            .await;
        }
        BackendCommand::FetchModels { base_url, api_key } => {
            let models_tx = ui_tx.clone();
            let models_ctx = egui_ctx.clone();
            tokio::spawn(async move {
                match fetch_router_models(&base_url, &api_key).await {
                    Ok(models) => emit(&models_tx, &models_ctx, UiEvent::ModelsLoaded(models)),
                    Err(err) => emit(
                        &models_tx,
                        &models_ctx,
                        UiEvent::Notice {
                            is_error: true,
                            message: format!("Could not fetch 9Router models: {err}"),
                        },
                    ),
                }
            });
        }
        BackendCommand::ListThreads => {
            if let Some(client) = client_slot.as_ref() {
                match fetch_thread_list(client).await {
                    Ok(threads) => emit(ui_tx, egui_ctx, UiEvent::ThreadListLoaded(threads)),
                    Err(err) => emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::Notice {
                            is_error: true,
                            message: format!("Failed to list threads: {err}"),
                        },
                    ),
                }
            }
        }
        BackendCommand::NewThread {
            cwd,
            model,
            sandbox,
            approval,
        } => {
            let Some(client) = client_slot.as_ref() else {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::HarnessError("Harness is not connected yet.".to_string()),
                );
                return;
            };
            match start_new_thread(client, &cwd, &model, sandbox, approval).await {
                Ok(resp) => {
                    let title = resp
                        .thread
                        .name
                        .clone()
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| "New Session".to_string());
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::ThreadActivated {
                            thread_id: resp.thread.id,
                            title,
                            cwd: resp.cwd.to_string(),
                            model: resp.model,
                            items: Vec::new(),
                        },
                    );
                }
                Err(err) => {
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::HarnessError(format!("thread/start failed: {err}")),
                    );
                }
            }
        }
        BackendCommand::ResumeThread { thread_id } => {
            let Some(client) = client_slot.as_ref() else {
                return;
            };
            let req = ClientRequest::ThreadResume {
                request_id: next_request_id(),
                params: ThreadResumeParams {
                    thread_id,
                    model: Some(current_settings.model.clone()),
                    model_provider: Some(NINE_ROUTER_PROVIDER_ID.to_string()),
                    ..ThreadResumeParams::default()
                },
            };
            match client.request_typed::<ThreadResumeResponse>(req).await {
                Ok(resp) => {
                    let title = thread_display_title(&resp.thread);
                    let thread_id = resp.thread.id;
                    let items = resp
                        .thread
                        .turns
                        .into_iter()
                        .flat_map(|turn| turn.items)
                        .filter_map(map_thread_item)
                        .collect();
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::ThreadActivated {
                            thread_id,
                            title,
                            cwd: resp.cwd.to_string(),
                            model: resp.model,
                            items,
                        },
                    );
                }
                Err(err) => {
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::HarnessError(format!("thread/resume failed: {err}")),
                    );
                }
            }
        }
        BackendCommand::SendPrompt {
            thread_id,
            text,
            model,
            cwd,
        } => {
            let Some(client) = client_slot.as_ref() else {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::HarnessError("Harness is not ready yet.".to_string()),
                );
                return;
            };
            let target_thread_id = if thread_id.is_empty() {
                match start_new_thread(
                    client,
                    &cwd,
                    &model,
                    current_settings.sandbox,
                    current_settings.approval,
                )
                .await
                {
                    Ok(resp) => {
                        let preview = truncate_title(&text, 44);
                        emit(
                            ui_tx,
                            egui_ctx,
                            UiEvent::ThreadActivated {
                                thread_id: resp.thread.id.clone(),
                                title: preview,
                                cwd: resp.cwd.to_string(),
                                model: resp.model,
                                items: Vec::new(),
                            },
                        );
                        resp.thread.id
                    }
                    Err(err) => {
                        emit(
                            ui_tx,
                            egui_ctx,
                            UiEvent::HarnessError(format!("thread/start failed: {err}")),
                        );
                        return;
                    }
                }
            } else {
                thread_id
            };

            let req = ClientRequest::TurnStart {
                request_id: next_request_id(),
                params: TurnStartParams {
                    thread_id: target_thread_id.clone(),
                    disabled_plugin_ids: None,
                    client_user_message_id: None,
                    input: vec![ProtoUserInput::Text {
                        text,
                        text_elements: Vec::new(),
                    }],
                    turn_trigger: Some("pler-desktop".to_string()),
                    parent_turn_id: None,
                    root_turn_id: None,
                    tool_output: None,
                    responsesapi_client_metadata: None,
                    responsesapi_client_metadata_patch: None,
                    additional_context: None,
                    environments: None,
                    cwd: Some(cwd),
                    runtime_workspace_roots: None,
                    approval_policy: None,
                    approvals_reviewer: None,
                    sandbox_policy: None,
                    permissions: None,
                    model: Some(model),
                    service_tier: None,
                    service_tier_for_turn: None,
                    effort: None,
                    summary: None,
                    personality: None,
                    output_schema: None,
                    collaboration_mode: None,
                    multi_agent_mode: None,
                    cyber_access_program: None,
                },
            };
            match client.request_typed::<TurnStartResponse>(req).await {
                Ok(resp) => {
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::TurnStarted {
                            thread_id: target_thread_id,
                            turn_id: resp.turn.id,
                        },
                    );
                }
                Err(err) => {
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::HarnessError(format!("turn/start failed: {err}")),
                    );
                }
            }
        }
        BackendCommand::InterruptTurn { thread_id, turn_id } => {
            if let Some(client) = client_slot.as_ref() {
                let req = ClientRequest::TurnInterrupt {
                    request_id: next_request_id(),
                    params: TurnInterruptParams { thread_id, turn_id },
                };
                if let Err(err) = client.request_typed::<TurnInterruptResponse>(req).await {
                    emit(
                        ui_tx,
                        egui_ctx,
                        UiEvent::Notice {
                            is_error: true,
                            message: format!("turn/interrupt failed: {err}"),
                        },
                    );
                }
            }
        }
        BackendCommand::ResolveApproval {
            request_id,
            is_file_change,
            decision,
        } => {
            if let Some(client) = client_slot.as_ref() {
                let result = if is_file_change {
                    let mapped = match decision {
                        ApprovalChoice::Accept => FileChangeApprovalDecision::Accept,
                        ApprovalChoice::AcceptForSession => {
                            FileChangeApprovalDecision::AcceptForSession
                        }
                        ApprovalChoice::Decline => FileChangeApprovalDecision::Decline,
                        ApprovalChoice::Cancel => FileChangeApprovalDecision::Cancel,
                    };
                    serde_json::to_value(FileChangeRequestApprovalResponse { decision: mapped })
                } else {
                    let mapped = match decision {
                        ApprovalChoice::Accept => CommandExecutionApprovalDecision::Accept,
                        ApprovalChoice::AcceptForSession => {
                            CommandExecutionApprovalDecision::AcceptForSession
                        }
                        ApprovalChoice::Decline => CommandExecutionApprovalDecision::Decline,
                        ApprovalChoice::Cancel => CommandExecutionApprovalDecision::Cancel,
                    };
                    serde_json::to_value(CommandExecutionRequestApprovalResponse {
                        decision: mapped,
                    })
                };
                match result {
                    Ok(value) => {
                        if let Err(err) = client
                            .resolve_server_request(request_id.clone(), value)
                            .await
                        {
                            emit(
                                ui_tx,
                                egui_ctx,
                                UiEvent::Notice {
                                    is_error: true,
                                    message: format!("Failed to send approval decision: {err}"),
                                },
                            );
                        } else {
                            emit(ui_tx, egui_ctx, UiEvent::ApprovalResolved(request_id));
                        }
                    }
                    Err(err) => {
                        emit(
                            ui_tx,
                            egui_ctx,
                            UiEvent::Notice {
                                is_error: true,
                                message: format!("Failed to encode approval decision: {err}"),
                            },
                        );
                    }
                }
            }
        }
    }
}

async fn start_in_process_harness(
    settings: &RouterSettings,
    arg0_paths: &Arg0DispatchPaths,
) -> anyhow::Result<(InProcessAppServerClient, Config, PathBuf)> {
    let codex_home = find_codex_home().context("failed to resolve PLER home dir")?;
    std::fs::create_dir_all(codex_home.as_path()).ok();
    let config_path = codex_home.as_path().join("config.toml");

    let mut cli_overrides: Vec<(String, TomlValue)> = vec![
        (
            "model_provider".to_string(),
            TomlValue::String(NINE_ROUTER_PROVIDER_ID.to_string()),
        ),
        (
            "model".to_string(),
            TomlValue::String(settings.model.trim().to_string()),
        ),
        (
            "sandbox_mode".to_string(),
            TomlValue::String(settings.sandbox.as_config_str().to_string()),
        ),
        (
            "approval_policy".to_string(),
            TomlValue::String(settings.approval.as_config_str().to_string()),
        ),
        (
            "model_providers.9router.base_url".to_string(),
            TomlValue::String(settings.base_url.trim().to_string()),
        ),
        (
            "model_providers.9router.supports_websockets".to_string(),
            TomlValue::Boolean(false),
        ),
    ];

    if !settings.api_key.trim().is_empty() {
        cli_overrides.push((
            "model_providers.9router.experimental_bearer_token".to_string(),
            TomlValue::String(settings.api_key.trim().to_string()),
        ));
    }

    let overrides = ConfigOverrides {
        cwd: Some(settings.cwd.clone()),
        model: Some(settings.model.clone()),
        model_provider: Some(NINE_ROUTER_PROVIDER_ID.to_string()),
        ..ConfigOverrides::default()
    };

    let config = ConfigBuilder::default()
        .codex_home(codex_home.to_path_buf())
        .cli_overrides(cli_overrides.clone())
        .harness_overrides(overrides)
        .build()
        .await
        .context("failed to build PLER harness config")?;

    let config_warnings: Vec<ConfigWarningNotification> = config
        .startup_warnings
        .iter()
        .map(|warning| ConfigWarningNotification {
            summary: warning.clone(),
            details: None,
            path: None,
            range: None,
        })
        .collect();

    let local_runtime_paths = ExecServerRuntimeOptions::from_optional_paths(
        arg0_paths.codex_self_exe.clone(),
        arg0_paths.codex_linux_sandbox_exe.clone(),
    )?;
    let embedded_network_policy = EmbeddedNetworkPolicy::default();
    let state_db = codex_core::init_state_db(&config).await;
    let environment_manager = EnvironmentManager::from_codex_home(
        config.codex_home.clone(),
        Some(local_runtime_paths),
        embedded_network_policy.bind(config.http_client_factory()),
    )
    .await?;

    let start_args = InProcessClientStartArgs {
        required_human_approval: true,
        arg0_paths: arg0_paths.clone(),
        config: Arc::new(config.clone()),
        cli_overrides,
        loader_overrides: LoaderOverrides {
            default_cwd: Some(config.cwd.clone()),
            ..LoaderOverrides::default()
        },
        strict_config: false,
        cloud_config_bundle: CloudConfigBundleLoader::default(),
        embedded_network_policy,
        feedback: CodexFeedback::new(),
        log_db: None,
        state_db,
        environment_manager: Arc::new(environment_manager),
        config_warnings,
        session_source: SessionSource::Custom("pler-desktop".to_string()),
        enable_codex_api_key_env: false,
        client_name: "pler-desktop".to_string(),
        client_version: env!("CARGO_PKG_VERSION").to_string(),
        experimental_api: true,
        mcp_server_openai_form_elicitation: false,
        opt_out_notification_methods: Vec::new(),
        channel_capacity: DEFAULT_IN_PROCESS_CHANNEL_CAPACITY,
    };

    let client = InProcessAppServerClient::start(start_args)
        .await
        .context("failed to start in-process app-server")?;

    Ok((client, config, config_path))
}

async fn start_new_thread(
    client: &InProcessAppServerClient,
    cwd: &PathBuf,
    model: &str,
    sandbox: SandboxPreset,
    approval: ApprovalPreset,
) -> Result<ThreadStartResponse, String> {
    let proto_sandbox = match sandbox {
        SandboxPreset::ReadOnly => ProtoSandboxMode::ReadOnly,
        SandboxPreset::WorkspaceWrite => ProtoSandboxMode::WorkspaceWrite,
        SandboxPreset::DangerFullAccess => ProtoSandboxMode::DangerFullAccess,
    };
    let proto_approval = match approval {
        ApprovalPreset::OnRequest => ProtoAskForApproval::OnRequest,
        ApprovalPreset::UnlessTrusted => ProtoAskForApproval::UnlessTrusted,
        ApprovalPreset::Never => ProtoAskForApproval::Never,
    };

    let req = ClientRequest::ThreadStart {
        request_id: next_request_id(),
        params: ThreadStartParams {
            model: Some(model.to_string()),
            model_provider: Some(NINE_ROUTER_PROVIDER_ID.to_string()),
            cwd: Some(cwd.to_string_lossy().to_string()),
            approval_policy: Some(proto_approval),
            sandbox: Some(proto_sandbox),
            ..ThreadStartParams::default()
        },
    };
    client
        .request_typed::<ThreadStartResponse>(req)
        .await
        .map_err(|err| err.to_string())
}

async fn fetch_thread_list(client: &InProcessAppServerClient) -> Result<Vec<ThreadSummary>, String> {
    let req = ClientRequest::ThreadList {
        request_id: next_request_id(),
        params: ThreadListParams {
            include_attached_threads: false,
            current_account_only: false,
            cursor: None,
            limit: Some(40),
            included_thread_ids: None,
            excluded_thread_ids: None,
            sort_key: None,
            sort_direction: None,
            model_providers: None,
            source_kinds: None,
            originators: None,
            archived: Some(false),
            section_id: None,
            project_id: None,
            cwd: None,
            use_state_db_only: false,
            search_term: None,
            parent_thread_id: None,
            ancestor_thread_id: None,
            attached_to_thread_id: None,
        },
    };
    let resp: ThreadListResponse = client
        .request_typed(req)
        .await
        .map_err(|err| err.to_string())?;
    Ok(resp
        .data
        .into_iter()
        .map(|thread| ThreadSummary {
            title: thread_display_title(&thread),
            id: thread.id,
            cwd: thread.cwd.to_string(),
            model: thread
                .model
                .unwrap_or_else(|| NINE_ROUTER_DEFAULT_MODEL.to_string()),
            updated_label: format_unix_timestamp(thread.updated_at),
            is_running: false,
        })
        .collect())
}

async fn fetch_router_models(base_url: &str, api_key: &str) -> anyhow::Result<Vec<String>> {
    let url = format!("{}/models", base_url.trim_end_matches('/'));
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()?;
    let mut req = http.get(&url);
    if !api_key.trim().is_empty() {
        req = req.bearer_auth(api_key.trim());
    }
    let resp = req.send().await?.error_for_status()?;
    let body: RouterModelsResponse = resp.json().await?;
    let mut models: Vec<String> = body.data.into_iter().map(|m| m.id).collect();
    if let Some(pos) = models.iter().position(|m| m == NINE_ROUTER_DEFAULT_MODEL) {
        let astra = models.remove(pos);
        models.insert(0, astra);
    }
    Ok(models)
}

fn forward_server_event(
    event: InProcessServerEvent,
    ui_tx: &mpsc::UnboundedSender<UiEvent>,
    egui_ctx: &egui::Context,
) {
    match event {
        InProcessServerEvent::ServerNotification(notif) => match *notif {
            ServerNotification::AgentMessageDelta(n) => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::AgentDelta {
                        item_id: n.item_id,
                        delta: n.delta,
                    },
                );
            }
            ServerNotification::ReasoningSummaryTextDelta(n) => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::ReasoningDelta {
                        item_id: n.item_id,
                        delta: n.delta,
                        is_summary: true,
                    },
                );
            }
            ServerNotification::ReasoningTextDelta(n) => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::ReasoningDelta {
                        item_id: n.item_id,
                        delta: n.delta,
                        is_summary: false,
                    },
                );
            }
            ServerNotification::CommandExecutionOutputDelta(n) => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::CommandOutputDelta {
                        item_id: n.item_id,
                        delta: n.delta,
                    },
                );
            }
            ServerNotification::ItemStarted(n) => {
                if let Some(entry) = map_thread_item(n.item) {
                    emit(ui_tx, egui_ctx, UiEvent::UpsertItem(entry));
                }
            }
            ServerNotification::ItemCompleted(n) => {
                if let Some(entry) = map_thread_item(n.item) {
                    emit(ui_tx, egui_ctx, UiEvent::UpsertItem(entry));
                }
            }
            ServerNotification::TurnStarted(n) => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::TurnStarted {
                        thread_id: n.thread_id,
                        turn_id: n.turn.id,
                    },
                );
            }
            ServerNotification::TurnCompleted(n) => {
                let err = match n.turn.status {
                    TurnStatus::Failed => n
                        .turn
                        .error
                        .map(|e| e.message)
                        .or_else(|| Some("Turn failed.".to_string())),
                    TurnStatus::Interrupted => Some("Turn interrupted.".to_string()),
                    _ => None,
                };
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::TurnCompleted {
                        thread_id: n.thread_id,
                        turn_id: n.turn.id,
                        error: err,
                    },
                );
            }
            ServerNotification::TurnDiffUpdated(n) => {
                emit(ui_tx, egui_ctx, UiEvent::TurnDiffUpdated(n.diff));
            }
            ServerNotification::TurnPlanUpdated(n) => {
                let steps = n
                    .plan
                    .into_iter()
                    .map(|step| PlanStepState {
                        step: step.step,
                        status: format!("{:?}", step.status),
                    })
                    .collect();
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::TurnPlanUpdated {
                        explanation: n.explanation,
                        steps,
                    },
                );
            }
            ServerNotification::ThreadTokenUsageUpdated(n) => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::TokenUsageUpdated(TokenStats {
                        input_tokens: n.token_usage.total.input_tokens,
                        cached_input_tokens: n.token_usage.total.cached_input_tokens,
                        output_tokens: n.token_usage.total.output_tokens,
                        total_tokens: n.token_usage.total.total_tokens,
                        context_window: n.token_usage.model_context_window,
                    }),
                );
            }
            ServerNotification::Error(n) => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::Notice {
                        is_error: true,
                        message: n.error.message,
                    },
                );
            }
            ServerNotification::Warning(n) => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::Notice {
                        is_error: false,
                        message: n.message,
                    },
                );
            }
            ServerNotification::ServerRequestResolved(n) => {
                emit(ui_tx, egui_ctx, UiEvent::ApprovalResolved(n.request_id));
            }
            _ => {}
        },
        InProcessServerEvent::ServerRequest(req) => match *req {
            ServerRequest::CommandExecutionRequestApproval { request_id, params } => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::ApprovalRequested(PendingApproval {
                        request_id,
                        thread_id: params.thread_id,
                        turn_id: params.turn_id,
                        item_id: params.item_id,
                        kind: PendingApprovalKind::Command {
                            command: params
                                .command
                                .unwrap_or_else(|| "<shell command>".to_string()),
                            cwd: params
                                .cwd
                                .map(|p| p.to_string())
                                .unwrap_or_else(|| ".".to_string()),
                            reason: params.reason,
                        },
                    }),
                );
            }
            ServerRequest::FileChangeRequestApproval { request_id, params } => {
                emit(
                    ui_tx,
                    egui_ctx,
                    UiEvent::ApprovalRequested(PendingApproval {
                        request_id,
                        thread_id: params.thread_id,
                        turn_id: params.turn_id,
                        item_id: params.item_id,
                        kind: PendingApprovalKind::FileChange {
                            reason: params.reason,
                            grant_root: params.grant_root.map(|p| p.display().to_string()),
                        },
                    }),
                );
            }
            other => {
                tracing::debug!("Unhandled server request in PLER desktop: {other:?}");
            }
        },
        InProcessServerEvent::Lagged { skipped } => {
            emit(
                ui_tx,
                egui_ctx,
                UiEvent::Notice {
                    is_error: false,
                    message: format!("Harness event stream lagged ({skipped} events skipped)."),
                },
            );
        }
    }
}

fn map_thread_item(item: ThreadItem) -> Option<ChatEntry> {
    match item.payload {
        ThreadItemPayload::UserMessage { id, content, .. } => {
            let text = content
                .into_iter()
                .filter_map(|part| match part {
                    ProtoUserInput::Text { text, .. } => Some(text),
                    ProtoUserInput::LocalImage { path, .. } => {
                        Some(format!("[Image: {}]", path.display()))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n");
            Some(ChatEntry {
                id,
                kind: ChatEntryKind::UserMessage { text },
            })
        }
        ThreadItemPayload::AgentMessage { id, text, .. } => Some(ChatEntry {
            id,
            kind: ChatEntryKind::AssistantMessage {
                text,
                streaming: false,
            },
        }),
        ThreadItemPayload::Reasoning {
            id,
            summary,
            content,
        } => Some(ChatEntry {
            id,
            kind: ChatEntryKind::Reasoning {
                summary: summary.join("\n"),
                body: content.join("\n"),
                expanded: false,
                streaming: false,
            },
        }),
        ThreadItemPayload::CommandExecution {
            id,
            command,
            cwd,
            status,
            aggregated_output,
            exit_code,
            duration_ms,
            ..
        } => {
            let mapped_status = match status {
                CommandExecutionStatus::InProgress => ItemStatus::Running,
                CommandExecutionStatus::Completed => ItemStatus::Completed,
                CommandExecutionStatus::Failed => ItemStatus::Failed,
                CommandExecutionStatus::Declined => ItemStatus::Declined,
            };
            Some(ChatEntry {
                id,
                kind: ChatEntryKind::CommandExecution {
                    command,
                    cwd: cwd.to_string(),
                    output: aggregated_output.unwrap_or_default(),
                    exit_code,
                    duration_ms,
                    status: mapped_status,
                    expanded: mapped_status == ItemStatus::Running,
                },
            })
        }
        ThreadItemPayload::FileChange {
            id,
            changes,
            status,
        } => {
            let mapped_status = match status {
                PatchApplyStatus::InProgress => ItemStatus::Running,
                PatchApplyStatus::Completed => ItemStatus::Completed,
                PatchApplyStatus::Failed => ItemStatus::Failed,
                PatchApplyStatus::Declined => ItemStatus::Declined,
            };
            let mapped_changes = changes
                .into_iter()
                .map(|c| FileDiffEntry {
                    path: c.path,
                    kind: match c.kind {
                        PatchChangeKind::Add => "ADD".to_string(),
                        PatchChangeKind::Delete => "DEL".to_string(),
                        PatchChangeKind::Update { .. } => "MOD".to_string(),
                    },
                    diff: c.diff,
                })
                .collect();
            Some(ChatEntry {
                id,
                kind: ChatEntryKind::FileChange {
                    changes: mapped_changes,
                    status: mapped_status,
                    expanded: true,
                },
            })
        }
        ThreadItemPayload::McpToolCall {
            id,
            server,
            tool,
            status,
            arguments,
            result,
            error,
            ..
        } => {
            let mapped_status = match status {
                McpToolCallStatus::InProgress => ItemStatus::Running,
                McpToolCallStatus::Completed => ItemStatus::Completed,
                McpToolCallStatus::Failed => ItemStatus::Failed,
            };
            let preview = if let Some(err) = error {
                format!("Error: {}", err.message)
            } else if let Some(res) = result {
                serde_json::to_string_pretty(&res).unwrap_or_default()
            } else {
                String::new()
            };
            Some(ChatEntry {
                id,
                kind: ChatEntryKind::McpToolCall {
                    server,
                    tool,
                    arguments: serde_json::to_string_pretty(&arguments).unwrap_or_default(),
                    result_preview: preview,
                    status: mapped_status,
                    expanded: false,
                },
            })
        }
        ThreadItemPayload::CollabAgentToolCall {
            id,
            tool,
            status,
            prompt,
            ..
        } => {
            let mapped_status = match status {
                codex_app_server_protocol::CollabAgentToolCallStatus::InProgress => {
                    ItemStatus::Running
                }
                codex_app_server_protocol::CollabAgentToolCallStatus::Completed => {
                    ItemStatus::Completed
                }
                codex_app_server_protocol::CollabAgentToolCallStatus::Failed
                | codex_app_server_protocol::CollabAgentToolCallStatus::Interrupted => {
                    ItemStatus::Failed
                }
            };
            Some(ChatEntry {
                id,
                kind: ChatEntryKind::SubAgent {
                    tool: format!("{tool:?}"),
                    prompt: prompt.unwrap_or_default(),
                    status: mapped_status,
                },
            })
        }
        ThreadItemPayload::Plan { id, text } => Some(ChatEntry {
            id,
            kind: ChatEntryKind::Plan { text },
        }),
        ThreadItemPayload::ContextCompaction { id } => Some(ChatEntry {
            id,
            kind: ChatEntryKind::Compaction,
        }),
        _ => None,
    }
}

fn thread_display_title(thread: &Thread) -> String {
    if let Some(name) = thread.name.as_deref()
        && !name.trim().is_empty()
    {
        return truncate_title(name, 42);
    }
    if !thread.preview.trim().is_empty() {
        return truncate_title(&thread.preview, 42);
    }
    format!("Session {}", &thread.id[..thread.id.len().min(8)])
}

fn truncate_title(input: &str, max_chars: usize) -> String {
    let single_line = input.lines().next().unwrap_or("").trim();
    if single_line.chars().count() <= max_chars {
        single_line.to_string()
    } else {
        let truncated: String = single_line.chars().take(max_chars).collect();
        format!("{truncated}…")
    }
}

fn format_unix_timestamp(ts: i64) -> String {
    DateTime::from_timestamp(ts, 0)
        .map(|dt| dt.format("%b %d %H:%M").to_string())
        .unwrap_or_else(|| "saved".to_string())
}

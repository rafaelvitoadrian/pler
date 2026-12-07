//! Application state models for PLER Desktop UI and its communication with the embedded harness.

use codex_app_server_protocol::RequestId;
use codex_model_provider_info::NINE_ROUTER_DEFAULT_BASE_URL;
use codex_model_provider_info::NINE_ROUTER_DEFAULT_MODEL;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::theme::ThemeMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightTab {
    Diffs,
    Terminal,
    Harness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalChoice {
    Accept,
    AcceptForSession,
    Decline,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxPreset {
    ReadOnly,
    WorkspaceWrite,
    DangerFullAccess,
}

impl SandboxPreset {
    pub fn as_config_str(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::WorkspaceWrite => "workspace-write",
            Self::DangerFullAccess => "danger-full-access",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ReadOnly => "Read-only",
            Self::WorkspaceWrite => "Workspace Write",
            Self::DangerFullAccess => "Full Access",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalPreset {
    OnRequest,
    UnlessTrusted,
    Never,
}

impl ApprovalPreset {
    pub fn as_config_str(self) -> &'static str {
        match self {
            Self::OnRequest => "on-request",
            Self::UnlessTrusted => "untrusted",
            Self::Never => "never",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OnRequest => "Ask on Request",
            Self::UnlessTrusted => "Ask Unless Trusted",
            Self::Never => "Auto Approve",
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ThreadSummary {
    pub id: String,
    pub title: String,
    pub cwd: String,
    pub model: String,
    pub updated_label: String,
    pub is_running: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemStatus {
    Running,
    Completed,
    Failed,
    Declined,
}

#[derive(Debug, Clone)]
pub struct FileDiffEntry {
    pub path: String,
    pub kind: String,
    pub diff: String,
}

#[derive(Debug, Clone)]
pub enum ChatEntryKind {
    UserMessage {
        text: String,
    },
    AssistantMessage {
        text: String,
        streaming: bool,
    },
    Reasoning {
        summary: String,
        body: String,
        expanded: bool,
        streaming: bool,
    },
    CommandExecution {
        command: String,
        cwd: String,
        output: String,
        exit_code: Option<i32>,
        duration_ms: Option<i64>,
        status: ItemStatus,
        expanded: bool,
    },
    FileChange {
        changes: Vec<FileDiffEntry>,
        status: ItemStatus,
        expanded: bool,
    },
    McpToolCall {
        server: String,
        tool: String,
        arguments: String,
        result_preview: String,
        status: ItemStatus,
        expanded: bool,
    },
    SubAgent {
        tool: String,
        prompt: String,
        status: ItemStatus,
    },
    Plan {
        text: String,
    },
    Compaction,
    Notice {
        is_error: bool,
        message: String,
    },
}

#[derive(Debug, Clone)]
pub struct ChatEntry {
    pub id: String,
    pub kind: ChatEntryKind,
}

#[derive(Debug, Clone)]
pub struct PlanStepState {
    pub step: String,
    pub status: String,
}

#[derive(Debug, Clone)]
pub enum PendingApprovalKind {
    Command {
        command: String,
        cwd: String,
        reason: Option<String>,
    },
    FileChange {
        reason: Option<String>,
        grant_root: Option<String>,
    },
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct PendingApproval {
    pub request_id: RequestId,
    pub thread_id: String,
    pub turn_id: String,
    pub item_id: String,
    pub kind: PendingApprovalKind,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct TokenStats {
    pub input_tokens: i64,
    pub cached_input_tokens: i64,
    pub output_tokens: i64,
    pub total_tokens: i64,
    pub context_window: Option<i64>,
}

impl Default for TokenStats {
    fn default() -> Self {
        Self {
            input_tokens: 0,
            cached_input_tokens: 0,
            output_tokens: 0,
            total_tokens: 0,
            context_window: Some(272_000),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RouterSettings {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub cwd: PathBuf,
    pub sandbox: SandboxPreset,
    pub approval: ApprovalPreset,
}

impl Default for RouterSettings {
    fn default() -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            base_url: NINE_ROUTER_DEFAULT_BASE_URL.to_string(),
            api_key: String::new(),
            model: NINE_ROUTER_DEFAULT_MODEL.to_string(),
            cwd,
            sandbox: SandboxPreset::WorkspaceWrite,
            approval: ApprovalPreset::OnRequest,
        }
    }
}

/// Commands sent from the egui UI thread to the Tokio harness backend task.
#[derive(Debug)]
pub enum BackendCommand {
    Bootstrap(RouterSettings),
    NewThread {
        cwd: PathBuf,
        model: String,
        sandbox: SandboxPreset,
        approval: ApprovalPreset,
    },
    ListThreads,
    ResumeThread {
        thread_id: String,
    },
    SendPrompt {
        thread_id: String,
        text: String,
        model: String,
        cwd: PathBuf,
    },
    InterruptTurn {
        thread_id: String,
        turn_id: String,
    },
    ResolveApproval {
        request_id: RequestId,
        is_file_change: bool,
        decision: ApprovalChoice,
    },
    FetchModels {
        base_url: String,
        api_key: String,
    },
    SaveAndReload(RouterSettings),
}

/// Events sent from the Tokio harness backend task to the egui UI thread.
#[allow(dead_code)]
#[derive(Debug)]
pub enum UiEvent {
    HarnessReady {
        platform_sandbox: String,
        config_path: String,
        active_model: String,
        base_url: String,
        has_api_key: bool,
    },
    HarnessError(String),
    ModelsLoaded(Vec<String>),
    ThreadListLoaded(Vec<ThreadSummary>),
    ThreadActivated {
        thread_id: String,
        title: String,
        cwd: String,
        model: String,
        items: Vec<ChatEntry>,
    },
    TurnStarted {
        thread_id: String,
        turn_id: String,
    },
    TurnCompleted {
        thread_id: String,
        turn_id: String,
        error: Option<String>,
    },
    AgentDelta {
        item_id: String,
        delta: String,
    },
    ReasoningDelta {
        item_id: String,
        delta: String,
        is_summary: bool,
    },
    CommandOutputDelta {
        item_id: String,
        delta: String,
    },
    UpsertItem(ChatEntry),
    TurnDiffUpdated(String),
    TurnPlanUpdated {
        explanation: Option<String>,
        steps: Vec<PlanStepState>,
    },
    TokenUsageUpdated(TokenStats),
    ApprovalRequested(PendingApproval),
    ApprovalResolved(RequestId),
    Notice {
        is_error: bool,
        message: String,
    },
}

pub struct PlerAppState {
    pub theme: ThemeMode,
    pub sidebar_collapsed: bool,
    pub rightbar_open: bool,
    pub right_tab: RightTab,
    pub settings_open: bool,
    pub show_api_key: bool,

    pub harness_ready: bool,
    pub harness_status: String,
    pub platform_sandbox: String,
    pub config_path: String,
    pub has_api_key: bool,

    pub settings: RouterSettings,
    pub settings_draft: RouterSettings,
    pub available_models: Vec<String>,

    pub threads: Vec<ThreadSummary>,
    pub active_thread_id: Option<String>,
    pub active_turn_id: Option<String>,
    pub entries: Vec<ChatEntry>,
    pub entry_index: HashMap<String, usize>,

    pub composer_text: String,
    pub latest_diff: String,
    pub plan_explanation: Option<String>,
    pub plan_steps: Vec<PlanStepState>,
    pub token_stats: TokenStats,
    pub pending_approvals: Vec<PendingApproval>,
    pub auto_scroll_bottom: bool,
}

impl PlerAppState {
    pub fn new(initial_settings: RouterSettings) -> Self {
        let mut available_models = vec![initial_settings.model.clone()];
        if !available_models.iter().any(|m| m == NINE_ROUTER_DEFAULT_MODEL) {
            available_models.insert(0, NINE_ROUTER_DEFAULT_MODEL.to_string());
        }
        Self {
            theme: ThemeMode::Dark,
            sidebar_collapsed: false,
            rightbar_open: true,
            right_tab: RightTab::Diffs,
            settings_open: false,
            show_api_key: false,
            harness_ready: false,
            harness_status: "Starting PLER harness (codex-core + exec-server)...".to_string(),
            platform_sandbox: detect_platform_sandbox_label().to_string(),
            config_path: String::new(),
            has_api_key: !initial_settings.api_key.trim().is_empty(),
            settings_draft: initial_settings.clone(),
            settings: initial_settings,
            available_models,
            threads: Vec::new(),
            active_thread_id: None,
            active_turn_id: None,
            entries: Vec::new(),
            entry_index: HashMap::new(),
            composer_text: String::new(),
            latest_diff: String::new(),
            plan_explanation: None,
            plan_steps: Vec::new(),
            token_stats: TokenStats::default(),
            pending_approvals: Vec::new(),
            auto_scroll_bottom: false,
        }
    }

    pub fn clear_conversation(&mut self) {
        self.entries.clear();
        self.entry_index.clear();
        self.latest_diff.clear();
        self.plan_explanation = None;
        self.plan_steps.clear();
        self.token_stats = TokenStats::default();
        self.active_turn_id = None;
    }

    pub fn upsert_entry(&mut self, entry: ChatEntry) {
        if let Some(&idx) = self.entry_index.get(&entry.id) {
            if let Some(existing) = self.entries.get_mut(idx) {
                // Preserve expand state when updating existing interactive cards.
                let prev_expanded = match &existing.kind {
                    ChatEntryKind::Reasoning { expanded, .. }
                    | ChatEntryKind::CommandExecution { expanded, .. }
                    | ChatEntryKind::FileChange { expanded, .. }
                    | ChatEntryKind::McpToolCall { expanded, .. } => Some(*expanded),
                    _ => None,
                };
                *existing = entry;
                if let Some(was_expanded) = prev_expanded {
                    match &mut existing.kind {
                        ChatEntryKind::Reasoning { expanded, .. }
                        | ChatEntryKind::CommandExecution { expanded, .. }
                        | ChatEntryKind::FileChange { expanded, .. }
                        | ChatEntryKind::McpToolCall { expanded, .. } => *expanded = was_expanded,
                        _ => {}
                    }
                }
                return;
            }
        }
        let idx = self.entries.len();
        self.entry_index.insert(entry.id.clone(), idx);
        self.entries.push(entry);
        self.auto_scroll_bottom = true;
    }

    pub fn append_agent_delta(&mut self, item_id: &str, delta: &str) {
        if let Some(&idx) = self.entry_index.get(item_id)
            && let Some(entry) = self.entries.get_mut(idx)
            && let ChatEntryKind::AssistantMessage { text, streaming } = &mut entry.kind
        {
            text.push_str(delta);
            *streaming = true;
            self.auto_scroll_bottom = true;
            return;
        }
        self.upsert_entry(ChatEntry {
            id: item_id.to_string(),
            kind: ChatEntryKind::AssistantMessage {
                text: delta.to_string(),
                streaming: true,
            },
        });
    }

    pub fn append_reasoning_delta(&mut self, item_id: &str, delta: &str, is_summary: bool) {
        if let Some(&idx) = self.entry_index.get(item_id)
            && let Some(entry) = self.entries.get_mut(idx)
            && let ChatEntryKind::Reasoning {
                summary,
                body,
                streaming,
                ..
            } = &mut entry.kind
        {
            if is_summary {
                summary.push_str(delta);
            } else {
                body.push_str(delta);
            }
            *streaming = true;
            self.auto_scroll_bottom = true;
            return;
        }
        self.upsert_entry(ChatEntry {
            id: item_id.to_string(),
            kind: ChatEntryKind::Reasoning {
                summary: if is_summary {
                    delta.to_string()
                } else {
                    String::new()
                },
                body: if is_summary {
                    String::new()
                } else {
                    delta.to_string()
                },
                expanded: false,
                streaming: true,
            },
        });
    }

    pub fn append_command_output(&mut self, item_id: &str, delta: &str) {
        if let Some(&idx) = self.entry_index.get(item_id)
            && let Some(entry) = self.entries.get_mut(idx)
            && let ChatEntryKind::CommandExecution { output, .. } = &mut entry.kind
        {
            output.push_str(delta);
            self.auto_scroll_bottom = true;
        }
    }

    pub fn apply_event(&mut self, event: UiEvent) {
        match event {
            UiEvent::HarnessReady {
                platform_sandbox,
                config_path,
                active_model,
                base_url,
                has_api_key,
            } => {
                self.harness_ready = true;
                self.platform_sandbox = platform_sandbox;
                self.config_path = config_path;
                self.settings.model = active_model.clone();
                self.settings.base_url = base_url.clone();
                self.settings_draft.model = active_model;
                self.settings_draft.base_url = base_url;
                self.has_api_key = has_api_key;
                self.harness_status = "Connected • codex-core in-process".to_string();
            }
            UiEvent::HarnessError(err) => {
                self.harness_status = format!("Error: {err}");
                self.upsert_entry(ChatEntry {
                    id: format!("err-{}", self.entries.len()),
                    kind: ChatEntryKind::Notice {
                        is_error: true,
                        message: err,
                    },
                });
            }
            UiEvent::ModelsLoaded(models) => {
                if !models.is_empty() {
                    self.available_models = models;
                    if !self
                        .available_models
                        .iter()
                        .any(|m| m == &self.settings.model)
                    {
                        self.available_models.insert(0, self.settings.model.clone());
                    }
                }
            }
            UiEvent::ThreadListLoaded(threads) => {
                self.threads = threads;
            }
            UiEvent::ThreadActivated {
                thread_id,
                title,
                cwd,
                model,
                items,
            } => {
                self.active_thread_id = Some(thread_id.clone());
                self.clear_conversation();
                for item in items {
                    self.upsert_entry(item);
                }
                if !self.threads.iter().any(|t| t.id == thread_id) {
                    self.threads.insert(
                        0,
                        ThreadSummary {
                            id: thread_id,
                            title,
                            cwd,
                            model,
                            updated_label: "just now".to_string(),
                            is_running: false,
                        },
                    );
                }
            }
            UiEvent::TurnStarted { thread_id, turn_id } => {
                if self.active_thread_id.as_deref() == Some(thread_id.as_str()) {
                    self.active_turn_id = Some(turn_id);
                }
                if let Some(t) = self.threads.iter_mut().find(|t| t.id == thread_id) {
                    t.is_running = true;
                }
            }
            UiEvent::TurnCompleted {
                thread_id,
                turn_id: _,
                error,
            } => {
                if self.active_thread_id.as_deref() == Some(thread_id.as_str()) {
                    self.active_turn_id = None;
                }
                if let Some(t) = self.threads.iter_mut().find(|t| t.id == thread_id) {
                    t.is_running = false;
                }
                for entry in &mut self.entries {
                    match &mut entry.kind {
                        ChatEntryKind::AssistantMessage { streaming, .. }
                        | ChatEntryKind::Reasoning { streaming, .. } => *streaming = false,
                        _ => {}
                    }
                }
                if let Some(err) = error {
                    self.upsert_entry(ChatEntry {
                        id: format!("turn-err-{}", self.entries.len()),
                        kind: ChatEntryKind::Notice {
                            is_error: true,
                            message: err,
                        },
                    });
                }
            }
            UiEvent::AgentDelta { item_id, delta } => {
                self.append_agent_delta(&item_id, &delta);
            }
            UiEvent::ReasoningDelta {
                item_id,
                delta,
                is_summary,
            } => {
                self.append_reasoning_delta(&item_id, &delta, is_summary);
            }
            UiEvent::CommandOutputDelta { item_id, delta } => {
                self.append_command_output(&item_id, &delta);
            }
            UiEvent::UpsertItem(entry) => {
                self.upsert_entry(entry);
            }
            UiEvent::TurnDiffUpdated(diff) => {
                self.latest_diff = diff;
            }
            UiEvent::TurnPlanUpdated { explanation, steps } => {
                self.plan_explanation = explanation;
                self.plan_steps = steps;
            }
            UiEvent::TokenUsageUpdated(stats) => {
                self.token_stats = stats;
            }
            UiEvent::ApprovalRequested(req) => {
                self.pending_approvals.push(req);
                self.auto_scroll_bottom = true;
            }
            UiEvent::ApprovalResolved(request_id) => {
                self.pending_approvals
                    .retain(|req| req.request_id != request_id);
            }
            UiEvent::Notice { is_error, message } => {
                self.upsert_entry(ChatEntry {
                    id: format!("notice-{}", self.entries.len()),
                    kind: ChatEntryKind::Notice { is_error, message },
                });
            }
        }
    }
}

pub fn detect_platform_sandbox_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS Seatbelt (.sbpl)"
    } else if cfg!(target_os = "linux") {
        "Linux Landlock / Seccomp / bwrap"
    } else if cfg!(target_os = "windows") {
        "Windows Restricted Token"
    } else {
        "Host Process"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_model_provider_info::NINE_ROUTER_DEFAULT_BASE_URL;
    use codex_model_provider_info::NINE_ROUTER_DEFAULT_MODEL;
    use codex_model_provider_info::NINE_ROUTER_PROVIDER_ID;
    use codex_model_provider_info::WireApi;
    use codex_model_provider_info::built_in_model_providers;

    #[test]
    fn nine_router_builtin_provider_defaults() {
        let providers = built_in_model_providers(None);
        let nine = providers
            .get(NINE_ROUTER_PROVIDER_ID)
            .expect("9router should be built in");
        assert_eq!(nine.base_url.as_deref(), Some(NINE_ROUTER_DEFAULT_BASE_URL));
        assert_eq!(nine.wire_api, WireApi::Responses);
        assert!(!nine.requires_openai_auth);
        assert!(!nine.supports_websockets);
    }

    #[test]
    fn streaming_deltas_and_approvals_update_state() {
        let mut app = PlerAppState::new(RouterSettings::default());
        assert_eq!(app.settings.model, NINE_ROUTER_DEFAULT_MODEL);
        assert_eq!(app.settings.base_url, NINE_ROUTER_DEFAULT_BASE_URL);

        app.apply_event(UiEvent::AgentDelta {
            item_id: "msg-1".to_string(),
            delta: "Hello ".to_string(),
        });
        app.apply_event(UiEvent::AgentDelta {
            item_id: "msg-1".to_string(),
            delta: "PLER!".to_string(),
        });
        assert_eq!(app.entries.len(), 1);
        match &app.entries[0].kind {
            ChatEntryKind::AssistantMessage { text, streaming } => {
                assert_eq!(text, "Hello PLER!");
                assert!(*streaming);
            }
            other => panic!("unexpected entry: {other:?}"),
        }

        let req_id = RequestId::Integer(42);
        app.apply_event(UiEvent::ApprovalRequested(PendingApproval {
            request_id: req_id.clone(),
            thread_id: "t-1".to_string(),
            turn_id: "turn-1".to_string(),
            item_id: "item-1".to_string(),
            kind: PendingApprovalKind::Command {
                command: "cargo test".to_string(),
                cwd: "/tmp".to_string(),
                reason: Some("test approval".to_string()),
            },
        }));
        assert_eq!(app.pending_approvals.len(), 1);
        app.apply_event(UiEvent::ApprovalResolved(req_id));
        assert!(app.pending_approvals.is_empty());
    }
}


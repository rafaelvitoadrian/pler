// Release builds exceed rustc's default query depth when laying out the async
// codex_app_server::message_processor::MessageProcessor::handle_initialized_client_request future.
#![recursion_limit = "256"]

//! PLER Desktop — Ultra-lightweight native Rust Desktop GUI embedding the OpenAI Codex
//! agent harness (`codex-core`, `exec-server`, OS Sandbox, `ToolOrchestrator`, MCP, V8 code-mode)
//! with 9Router streaming LLM (`https://router-v2.rafaelvito.online/v1`, default model `Astra`).

mod backend;
mod state;
mod theme;
mod ui;

use std::path::PathBuf;

use clap::Parser;
use codex_arg0::Arg0DispatchPaths;
use tokio::sync::mpsc;

use crate::backend::load_initial_settings;
use crate::backend::spawn_backend_actor;
use crate::state::BackendCommand;
use crate::state::PlerAppState;
use crate::ui::PlerDesktopApp;

#[derive(Debug, Parser)]
#[clap(
    name = "pler-desktop",
    about = "PLER Native Rust Desktop Agent Harness (Codex Core + 9Router)"
)]
struct PlerDesktopCli {
    /// Working directory for the agent workspace.
    #[arg(short = 'C', long = "cwd")]
    cwd: Option<PathBuf>,

    /// Default 9Router model name (defaults to Astra).
    #[arg(short = 'm', long = "model")]
    model: Option<String>,

    /// 9Router base URL (defaults to https://router-v2.rafaelvito.online/v1).
    #[arg(long = "base-url")]
    base_url: Option<String>,

    /// 9Router API key (or set PLER_API_KEY / ~/.pler/config.toml).
    #[arg(long = "api-key", env = "PLER_API_KEY")]
    api_key: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let arg0_guard = codex_arg0::arg0_dispatch();
    let arg0_paths = arg0_guard
        .as_ref()
        .map(|guard| guard.paths().clone())
        .unwrap_or_else(|| Arg0DispatchPaths {
            codex_self_exe: std::env::current_exe().ok(),
            codex_linux_sandbox_exe: None,
            main_execve_wrapper_exe: None,
        });

    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn,pler_desktop=info")),
        )
        .try_init();

    let cli = PlerDesktopCli::parse();
    let initial_settings = load_initial_settings(cli.cwd, cli.model, cli.base_url, cli.api_key);

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
    let (ui_tx, ui_rx) = mpsc::unbounded_channel();

    let bootstrap_settings = initial_settings.clone();
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PLER — Native Rust Agent Harness")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([840.0, 560.0]),
        ..eframe::NativeOptions::default()
    };

    let mut cmd_rx_slot = Some(cmd_rx);
    let mut ui_tx_slot = Some(ui_tx);
    let mut ui_rx_slot = Some(ui_rx);
    let mut init_settings_slot = Some(initial_settings);
    let mut bootstrap_slot = Some(bootstrap_settings);
    let mut arg0_slot = Some(arg0_paths);

    eframe::run_native(
        "PLER",
        native_options,
        Box::new(move |cc| {
            let cmd_rx = cmd_rx_slot
                .take()
                .ok_or_else(|| anyhow::anyhow!("app creator called twice"))?;
            let ui_tx = ui_tx_slot
                .take()
                .ok_or_else(|| anyhow::anyhow!("app creator called twice"))?;
            let ui_rx = ui_rx_slot
                .take()
                .ok_or_else(|| anyhow::anyhow!("app creator called twice"))?;
            let init_settings = init_settings_slot
                .take()
                .ok_or_else(|| anyhow::anyhow!("app creator called twice"))?;
            let bootstrap_settings = bootstrap_slot
                .take()
                .ok_or_else(|| anyhow::anyhow!("app creator called twice"))?;
            let arg0_paths = arg0_slot
                .take()
                .ok_or_else(|| anyhow::anyhow!("app creator called twice"))?;

            spawn_backend_actor(&runtime, arg0_paths, cc.egui_ctx.clone(), cmd_rx, ui_tx);
            let _ = cmd_tx.send(BackendCommand::Bootstrap(bootstrap_settings));

            Ok(Box::new(PlerDesktopApp::new(
                PlerAppState::new(init_settings),
                cmd_tx.clone(),
                ui_rx,
            )))
        }),
    )
    .map_err(|err| anyhow::anyhow!("eframe error: {err}"))?;

    Ok(())
}

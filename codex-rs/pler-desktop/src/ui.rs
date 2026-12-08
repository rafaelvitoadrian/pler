//! Native Rust Desktop UI modeled on DeepSeek Harness (`AppFrame`, `SidebarRoot`, `HeroShell`,
//! `InputBar`, `ReasoningRow`, `ApprovalPanel`, `SidebarRight`) wired to the PLER / Codex harness.

use egui::Align;
use egui::Color32;
use egui::CornerRadius;
use egui::FontId;
use egui::Frame;
use egui::Key;
use egui::Layout;
use egui::Margin;
use egui::RichText;
use egui::ScrollArea;
use egui::Stroke;
use egui::TextEdit;
use egui::Ui;
use egui::Vec2;
use tokio::sync::mpsc;

use crate::state::ApprovalChoice;
use crate::state::ApprovalPreset;
use crate::state::BackendCommand;
use crate::state::ChatEntry;
use crate::state::ChatEntryKind;
use crate::state::ItemStatus;
use crate::state::PendingApproval;
use crate::state::PendingApprovalKind;
use crate::state::PlerAppState;
use crate::state::RightTab;
use crate::state::SandboxPreset;
use crate::state::UiEvent;
use crate::theme::CHAT_MAX_WIDTH;
use crate::theme::COMPOSER_MAX_WIDTH;
use crate::theme::PlerPalette;
use crate::theme::RIGHTBAR_DEFAULT;
use crate::theme::RIGHTBAR_MIN;
use crate::theme::SIDEBAR_COLLAPSED;
use crate::theme::SIDEBAR_DEFAULT;
use crate::theme::SIDEBAR_MAX;
use crate::theme::SIDEBAR_MIN;
use crate::theme::ThemeMode;
use crate::theme::apply_pler_theme;

pub struct PlerDesktopApp {
    state: PlerAppState,
    cmd_tx: mpsc::UnboundedSender<BackendCommand>,
    ui_rx: mpsc::UnboundedReceiver<UiEvent>,
    applied_theme: Option<ThemeMode>,
}

impl PlerDesktopApp {
    pub fn new(
        state: PlerAppState,
        cmd_tx: mpsc::UnboundedSender<BackendCommand>,
        ui_rx: mpsc::UnboundedReceiver<UiEvent>,
    ) -> Self {
        Self {
            state,
            cmd_tx,
            ui_rx,
            applied_theme: None,
        }
    }

    fn send(&self, cmd: BackendCommand) {
        let _ = self.cmd_tx.send(cmd);
    }

    fn drain_events(&mut self) {
        while let Ok(event) = self.ui_rx.try_recv() {
            self.state.apply_event(event);
        }
    }

    fn submit_prompt(&mut self) {
        let prompt = self.state.composer_text.trim().to_string();
        if prompt.is_empty() || !self.state.harness_ready {
            return;
        }
        self.state.composer_text.clear();

        // Show user bubble immediately for crisp desktop responsiveness.
        let local_id = format!("local-user-{}", self.state.entries.len());
        self.state.upsert_entry(ChatEntry {
            id: local_id,
            kind: ChatEntryKind::UserMessage {
                text: prompt.clone(),
            },
        });

        let thread_id = self.state.active_thread_id.clone().unwrap_or_default();
        self.send(BackendCommand::SendPrompt {
            thread_id,
            text: prompt,
            model: self.state.settings.model.clone(),
            cwd: self.state.settings.cwd.clone(),
        });
    }
}

impl eframe::App for PlerDesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events();

        if self.applied_theme != Some(self.state.theme) {
            apply_pler_theme(ctx, self.state.theme);
            self.applied_theme = Some(self.state.theme);
        }

        let palette = PlerPalette::for_mode(self.state.theme);

        // 1. Left Sidebar (DeepSeek Harness SidebarRoot + collapsible icon rail)
        if self.state.sidebar_collapsed {
            egui::SidePanel::left("pler_sidebar_rail")
                .resizable(false)
                .exact_width(SIDEBAR_COLLAPSED)
                .frame(
                    Frame::new()
                        .fill(palette.bg_sidebar)
                        .inner_margin(Margin::symmetric(9, 12))
                        .stroke(Stroke::new(0.5_f32, palette.border_l3)),
                )
                .show(ctx, |ui| {
                    self.render_collapsed_rail(ui, &palette);
                });
        } else {
            egui::SidePanel::left("pler_sidebar")
                .resizable(true)
                .default_width(SIDEBAR_DEFAULT)
                .width_range(SIDEBAR_MIN..=SIDEBAR_MAX)
                .frame(
                    Frame::new()
                        .fill(palette.bg_sidebar)
                        .inner_margin(Margin::symmetric(10, 10))
                        .stroke(Stroke::new(0.5_f32, palette.border_l3)),
                )
                .show(ctx, |ui| {
                    self.render_sidebar(ui, &palette);
                });
        }

        // 2. Right Inspector Panel (DeepSeek Harness SidebarRight: Diffs / Terminal / Harness)
        if self.state.rightbar_open {
            egui::SidePanel::right("pler_rightbar")
                .resizable(true)
                .default_width(RIGHTBAR_DEFAULT)
                .min_width(RIGHTBAR_MIN)
                .frame(
                    Frame::new()
                        .fill(palette.bg_sidebar)
                        .inner_margin(Margin::symmetric(12, 10))
                        .stroke(Stroke::new(0.5_f32, palette.border_l3)),
                )
                .show(ctx, |ui| {
                    self.render_right_sidebar(ui, &palette);
                });
        }

        // 3. Center Column (Header + HeroShell/ChatView + ApprovalPanel + InputBar)
        egui::CentralPanel::default()
            .frame(Frame::new().fill(palette.bg_base).inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                self.render_center_column(ui, &palette);
            });

        // 4. Settings Modal
        if self.state.settings_open {
            self.render_settings_modal(ctx, &palette);
        }
    }
}

impl PlerDesktopApp {
    fn render_collapsed_rail(&mut self, ui: &mut Ui, p: &PlerPalette) {
        ui.vertical_centered(|ui| {
            let expand = ui
                .add_sized(
                    Vec2::splat(34.0),
                    egui::Button::new(RichText::new("»").size(16.0).color(p.text_secondary))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE),
                )
                .on_hover_text("Expand sidebar");
            if expand.clicked() {
                self.state.sidebar_collapsed = false;
            }

            ui.add_space(10.0);
            let new_btn = ui
                .add_sized(
                    Vec2::splat(34.0),
                    egui::Button::new(RichText::new("+").size(18.0).color(p.text_primary))
                        .fill(p.bg_layer_2)
                        .corner_radius(CornerRadius::same(10)),
                )
                .on_hover_text("New Session");
            if new_btn.clicked() {
                self.start_fresh_session();
            }

            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                let settings_btn = ui
                    .add_sized(
                        Vec2::splat(34.0),
                        egui::Button::new(RichText::new("⚙").size(15.0).color(p.text_secondary))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE),
                    )
                    .on_hover_text("9Router & Harness Settings");
                if settings_btn.clicked() {
                    self.state.settings_draft = self.state.settings.clone();
                    self.state.settings_open = true;
                }
            });
        });
    }

    fn render_sidebar(&mut self, ui: &mut Ui, p: &PlerPalette) {
        // Brand row (matches SidebarRoot logoRow)
        ui.horizontal(|ui| {
            Frame::new()
                .fill(p.accent_primary)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("P")
                            .font(FontId::proportional(14.0))
                            .strong()
                            .color(p.text_on_accent),
                    );
                });
            ui.label(
                RichText::new("PLER")
                    .font(FontId::proportional(16.0))
                    .strong()
                    .color(p.text_primary),
            );
            Frame::new()
                .fill(p.accent_soft_bg)
                .corner_radius(CornerRadius::same(99))
                .inner_margin(Margin::symmetric(6, 1))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("RUST")
                            .font(FontId::monospace(10.0))
                            .color(p.accent_text),
                    );
                });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new("«").color(p.text_tertiary))
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE),
                    )
                    .on_hover_text("Collapse sidebar")
                    .clicked()
                {
                    self.state.sidebar_collapsed = true;
                }
            });
        });

        ui.add_space(10.0);

        // New Session button
        let new_session = ui.add_sized(
            Vec2::new(ui.available_width(), 34.0),
            egui::Button::new(
                RichText::new("+  New Session")
                    .size(13.5)
                    .color(p.text_primary),
            )
            .fill(p.bg_layer_2)
            .stroke(Stroke::new(0.5_f32, p.border_l2))
            .corner_radius(CornerRadius::same(10)),
        );
        if new_session.clicked() {
            self.start_fresh_session();
        }

        ui.add_space(12.0);

        // Workspace badge
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("WORKSPACE")
                    .font(FontId::monospace(10.5))
                    .color(p.text_caption),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Refresh").size(11.0).color(p.text_tertiary),
                        )
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE),
                    )
                    .on_hover_text("Refresh saved sessions")
                    .clicked()
                {
                    self.send(BackendCommand::ListThreads);
                }
            });
        });
        Frame::new()
            .fill(p.bg_layer_1)
            .corner_radius(CornerRadius::same(8))
            .stroke(Stroke::new(0.5_f32, p.border_l1))
            .inner_margin(Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let cwd_str = self.state.settings.cwd.display().to_string();
                let short = shorten_path(&cwd_str, 28);
                ui.label(
                    RichText::new(short)
                        .font(FontId::monospace(12.0))
                        .color(p.text_secondary),
                )
                .on_hover_text(cwd_str);
            });

        ui.add_space(12.0);
        ui.label(
            RichText::new("SESSIONS")
                .font(FontId::monospace(10.5))
                .color(p.text_caption),
        );
        ui.add_space(4.0);

        // Session list scroll area
        let footer_reserve = 96.0;
        let list_height = (ui.available_height() - footer_reserve).max(80.0);
        let mut resume_id: Option<String> = None;

        ScrollArea::vertical()
            .id_salt("pler_session_list")
            .max_height(list_height)
            .show(ui, |ui| {
                if self.state.threads.is_empty() {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("No saved sessions yet.")
                            .size(12.5)
                            .color(p.text_caption),
                    );
                }
                for thread in &self.state.threads {
                    let is_active = self.state.active_thread_id.as_deref() == Some(&thread.id);
                    let fill = if is_active {
                        p.bg_sidebar_active
                    } else {
                        Color32::TRANSPARENT
                    };
                    let resp = Frame::new()
                        .fill(fill)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let dot_color = if thread.is_running {
                                    p.accent_primary
                                } else if is_active {
                                    p.success
                                } else {
                                    p.text_caption
                                };
                                ui.label(RichText::new("●").size(8.0).color(dot_color));
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(&thread.title)
                                            .size(13.0)
                                            .color(if is_active {
                                                p.text_primary
                                            } else {
                                                p.text_secondary
                                            }),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "{} • {}",
                                            thread.model, thread.updated_label
                                        ))
                                        .size(11.0)
                                        .color(p.text_caption),
                                    );
                                });
                            });
                        })
                        .response
                        .interact(egui::Sense::click());
                    if resp.clicked() && !is_active {
                        resume_id = Some(thread.id.clone());
                    }
                    ui.add_space(2.0);
                }
            });

        if let Some(thread_id) = resume_id {
            self.send(BackendCommand::ResumeThread { thread_id });
        }

        // Sidebar Footer: Harness Status + Theme + Settings
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            ui.horizontal(|ui| {
                let settings_btn = ui.add_sized(
                    Vec2::new(ui.available_width() - 42.0, 32.0),
                    egui::Button::new(
                        RichText::new("⚙  9Router Settings")
                            .size(12.5)
                            .color(p.text_secondary),
                    )
                    .fill(p.bg_layer_1)
                    .stroke(Stroke::new(0.5_f32, p.border_l2))
                    .corner_radius(CornerRadius::same(8)),
                );
                if settings_btn.clicked() {
                    self.state.settings_draft = self.state.settings.clone();
                    self.state.settings_open = true;
                }

                let theme_icon = match self.state.theme {
                    ThemeMode::Dark => "Lt",
                    ThemeMode::Light => "Dk",
                };
                if ui
                    .add_sized(
                        Vec2::new(34.0, 32.0),
                        egui::Button::new(RichText::new(theme_icon).size(12.0).color(p.text_secondary))
                            .fill(p.bg_layer_1)
                            .stroke(Stroke::new(0.5_f32, p.border_l2))
                            .corner_radius(CornerRadius::same(8)),
                    )
                    .on_hover_text("Toggle Dark / Light theme")
                    .clicked()
                {
                    self.state.theme = match self.state.theme {
                        ThemeMode::Dark => ThemeMode::Light,
                        ThemeMode::Light => ThemeMode::Dark,
                    };
                }
            });

            ui.add_space(6.0);
            Frame::new()
                .fill(p.bg_layer_1)
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(0.5_f32, p.border_l1))
                .inner_margin(Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let dot = if self.state.harness_ready {
                            p.success
                        } else {
                            p.warn
                        };
                        ui.label(RichText::new("•").size(16.0).strong().color(dot));
                        ui.label(
                            RichText::new(if self.state.harness_ready {
                                "Harness Ready"
                            } else {
                                "Booting..."
                            })
                            .size(12.0)
                            .color(p.text_secondary),
                        );
                    });
                    ui.label(
                        RichText::new(format!("9Router • {}", self.state.settings.model))
                            .font(FontId::monospace(11.0))
                            .color(p.text_caption),
                    );
                });
        });
    }

    fn render_center_column(&mut self, ui: &mut Ui, p: &PlerPalette) {
        // Conversation Header Bar
        Frame::new()
            .fill(p.bg_base)
            .inner_margin(Margin::symmetric(16, 10))
            .stroke(Stroke::new(0.5_f32, p.border_l1))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let title = self
                        .state
                        .active_thread_id
                        .as_deref()
                        .and_then(|id| self.state.threads.iter().find(|t| t.id == id))
                        .map(|t| t.title.as_str())
                        .unwrap_or("New Session");
                    ui.label(
                        RichText::new(title)
                            .size(14.5)
                            .strong()
                            .color(p.text_primary),
                    );

                    ui.add_space(8.0);
                    Frame::new()
                        .fill(p.accent_soft_bg)
                        .corner_radius(CornerRadius::same(99))
                        .inner_margin(Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("9Router • {}", self.state.settings.model))
                                    .font(FontId::monospace(11.5))
                                    .color(p.accent_text),
                            );
                        });

                    if !self.state.has_api_key {
                        Frame::new()
                            .fill(p.warn_bg)
                            .corner_radius(CornerRadius::same(99))
                            .inner_margin(Margin::symmetric(8, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("API Key missing")
                                        .size(11.5)
                                        .color(p.warn),
                                );
                            });
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let inspector_label = if self.state.rightbar_open {
                            "Hide Panel"
                        } else {
                            "Inspector"
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(inspector_label)
                                        .size(12.0)
                                        .color(p.text_secondary),
                                )
                                .fill(p.bg_layer_1)
                                .stroke(Stroke::new(0.5_f32, p.border_l2))
                                .corner_radius(CornerRadius::same(8)),
                            )
                            .clicked()
                        {
                            self.state.rightbar_open = !self.state.rightbar_open;
                        }

                        if self.state.token_stats.total_tokens > 0 {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} tok",
                                    format_compact_tokens(self.state.token_stats.total_tokens)
                                ))
                                .font(FontId::monospace(11.5))
                                .color(p.text_tertiary),
                            );
                        }
                    });
                });
            });

        // Empty Hero State vs Active Chat Flow (matches DeepSeek Harness HeroShell)
        if self.state.entries.is_empty() && self.state.pending_approvals.is_empty() {
            self.render_hero_state(ui, p);
        } else {
            self.render_conversation_flow(ui, p);
        }
    }

    fn render_hero_state(&mut self, ui: &mut Ui, p: &PlerPalette) {
        let avail = ui.available_size();
        let top_pad = (avail.y * 0.20).max(24.0);
        let content_w = COMPOSER_MAX_WIDTH.min((avail.x - 48.0).max(320.0));
        let side_pad = ((avail.x - content_w) * 0.5).max(16.0);

        ui.add_space(top_pad);

        Frame::new()
            .inner_margin(Margin {
                left: side_pad as i8,
                right: side_pad as i8,
                top: 0,
                bottom: 0,
            })
            .show(ui, |ui| {
                ui.set_width(content_w);
                ui.vertical_centered(|ui| {
                    // Hero Headline (HeroShell.module.css: 26px + mono previewBadge)
                    ui.horizontal(|ui| {
                        let total_w = 240.0;
                        let pad = ((ui.available_width() - total_w) * 0.5).max(0.0);
                        ui.add_space(pad);
                        Frame::new()
                            .fill(p.accent_primary)
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::symmetric(10, 5))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("P")
                                        .size(20.0)
                                        .strong()
                                        .color(p.text_on_accent),
                                );
                            });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("PLER Agent")
                                .size(26.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        Frame::new()
                            .fill(p.accent_soft_bg)
                            .corner_radius(CornerRadius::same(99))
                            .stroke(Stroke::new(0.5_f32, p.border_l2))
                            .inner_margin(Margin::symmetric(8, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(self.state.settings.model.as_str())
                                        .font(FontId::monospace(12.0))
                                        .color(p.accent_text),
                                );
                            });
                    });

                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!(
                            "Native Rust Desktop • OpenAI Codex Harness • 9Router ({})",
                            self.state.platform_sandbox
                        ))
                        .size(12.5)
                        .color(p.text_tertiary),
                    );
                });

                ui.add_space(18.0);

                // Centered InputBar Card (fits strictly within content_w)
                self.render_input_bar(ui, p);

                ui.add_space(14.0);

                // Quick starter prompt chips
                let starters = [
                    "Inspect this workspace and explain the architecture",
                    "Run git status and summarize pending changes",
                    "Check build & test health in this repo",
                ];
                ui.horizontal_wrapped(|ui| {
                    for prompt in starters {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(prompt).size(12.0).color(p.text_secondary),
                                )
                                .fill(p.bg_card)
                                .stroke(Stroke::new(0.5_f32, p.border_l2))
                                .corner_radius(CornerRadius::same(99)),
                            )
                            .clicked()
                        {
                            self.state.composer_text = prompt.to_string();
                            self.submit_prompt();
                        }
                    }
                });
            });
    }

    fn render_conversation_flow(&mut self, ui: &mut Ui, p: &PlerPalette) {
        let approval_height = if self.state.pending_approvals.is_empty() {
            0.0
        } else {
            175.0
        };
        let composer_reserve = 148.0 + approval_height;
        let scroll_height = (ui.available_height() - composer_reserve).max(120.0);

        ScrollArea::vertical()
            .id_salt("pler_chat_scroll")
            .max_height(scroll_height)
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.set_max_width(CHAT_MAX_WIDTH);
                    ui.add_space(14.0);

                    for idx in 0..self.state.entries.len() {
                        render_chat_entry(ui, &mut self.state.entries[idx], p);
                        ui.add_space(10.0);
                    }

                    if self.state.active_turn_id.is_some() {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(
                                RichText::new(format!(
                                    "Streaming from 9Router ({})...",
                                    self.state.settings.model
                                ))
                                .size(12.5)
                                .color(p.accent_text),
                            );
                        });
                    }

                    if self.state.auto_scroll_bottom {
                        ui.scroll_to_cursor(Some(Align::BOTTOM));
                        self.state.auto_scroll_bottom = false;
                    }
                    ui.add_space(14.0);
                });
            });

        // ApprovalPanel docked above InputBar (matches DeepSeek Harness ApprovalPanel.module.css)
        if let Some(approval) = self.state.pending_approvals.first().cloned() {
            ui.vertical_centered(|ui| {
                ui.set_max_width(COMPOSER_MAX_WIDTH);
                self.render_approval_panel(ui, &approval, p);
            });
            ui.add_space(6.0);
        }

        // Docked Bottom InputBar + Stats strip
        ui.vertical_centered(|ui| {
            ui.set_max_width(COMPOSER_MAX_WIDTH);
            self.render_input_bar(ui, p);
            ui.add_space(4.0);
            self.render_stats_dock(ui, p);
            ui.add_space(6.0);
        });
    }

    fn render_approval_panel(&mut self, ui: &mut Ui, approval: &PendingApproval, p: &PlerPalette) {
        let is_file_change = matches!(approval.kind, PendingApprovalKind::FileChange { .. });
        Frame::new()
            .fill(p.bg_input)
            .corner_radius(CornerRadius::same(14))
            .stroke(Stroke::new(1.0_f32, p.warn_border))
            .inner_margin(Margin::ZERO)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // Amber header strip
                Frame::new()
                    .fill(p.warn_bg)
                    .corner_radius(CornerRadius {
                        nw: 13,
                        ne: 13,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("⚠  Approval Required (Policy / Sandbox Gate)")
                                    .size(13.0)
                                    .strong()
                                    .color(p.warn),
                            );
                        });
                    });

                // Body
                Frame::new()
                    .inner_margin(Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        match &approval.kind {
                            PendingApprovalKind::Command {
                                command,
                                cwd,
                                reason,
                            } => {
                                if let Some(reason) = reason {
                                    ui.label(
                                        RichText::new(reason).size(12.5).color(p.text_secondary),
                                    );
                                    ui.add_space(4.0);
                                }
                                Frame::new()
                                    .fill(p.bg_code_block)
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::symmetric(10, 8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new(format!("$ {command}"))
                                                .font(FontId::monospace(12.5))
                                                .color(p.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!("cwd: {cwd}"))
                                                .font(FontId::monospace(11.0))
                                                .color(p.text_caption),
                                        );
                                    });
                            }
                            PendingApprovalKind::FileChange { reason, grant_root } => {
                                ui.label(
                                    RichText::new(
                                        reason
                                            .as_deref()
                                            .unwrap_or("Approve file edits via apply_patch"),
                                    )
                                    .size(13.0)
                                    .color(p.text_primary),
                                );
                                if let Some(root) = grant_root {
                                    ui.label(
                                        RichText::new(format!("root: {root}"))
                                            .font(FontId::monospace(11.5))
                                            .color(p.text_caption),
                                    );
                                }
                            }
                        }

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let req_id = approval.request_id.clone();
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Approve")
                                            .size(12.5)
                                            .color(p.text_on_accent),
                                    )
                                    .fill(p.accent_primary)
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                self.send(BackendCommand::ResolveApproval {
                                    request_id: req_id.clone(),
                                    is_file_change,
                                    decision: ApprovalChoice::Accept,
                                });
                            }

                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Allow for Session")
                                            .size(12.5)
                                            .color(p.text_primary),
                                    )
                                    .fill(p.bg_layer_2)
                                    .stroke(Stroke::new(0.5_f32, p.border_l2))
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                self.send(BackendCommand::ResolveApproval {
                                    request_id: req_id.clone(),
                                    is_file_change,
                                    decision: ApprovalChoice::AcceptForSession,
                                });
                            }

                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Decline").size(12.5).color(p.error),
                                    )
                                    .fill(p.bg_layer_1)
                                    .stroke(Stroke::new(0.5_f32, p.border_l2))
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                self.send(BackendCommand::ResolveApproval {
                                    request_id: req_id.clone(),
                                    is_file_change,
                                    decision: ApprovalChoice::Decline,
                                });
                            }

                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Cancel Turn")
                                            .size(12.5)
                                            .color(p.text_tertiary),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                                )
                                .clicked()
                            {
                                self.send(BackendCommand::ResolveApproval {
                                    request_id: req_id,
                                    is_file_change,
                                    decision: ApprovalChoice::Cancel,
                                });
                            }
                        });
                    });
            });
    }

    fn render_input_bar(&mut self, ui: &mut Ui, p: &PlerPalette) {
        let mut trigger_submit = false;

        Frame::new()
            .fill(p.bg_input)
            .corner_radius(CornerRadius::same(16))
            .stroke(Stroke::new(1.0_f32, p.border_l2))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                let editor = TextEdit::multiline(&mut self.state.composer_text)
                    .hint_text("Ask PLER to read, edit, run commands, or debug...")
                    .desired_width(f32::INFINITY)
                    .desired_rows(3)
                    .frame(false)
                    .font(FontId::proportional(14.0));
                let resp = ui.add(editor);

                if resp.has_focus()
                    && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift)
                {
                    // Remove the trailing newline inserted by Enter.
                    if self.state.composer_text.ends_with('\n') {
                        self.state.composer_text.pop();
                    }
                    trigger_submit = true;
                }

                ui.add_space(6.0);

                // Bottom toolbar inside InputBar card (model selector + sandbox + approval + send/stop)
                ui.horizontal(|ui| {
                    // Model selector pill
                    let current_model = self.state.settings.model.clone();
                    egui::ComboBox::from_id_salt("pler_model_picker")
                        .selected_text(
                            RichText::new(current_model)
                                .size(12.0)
                                .color(p.text_secondary),
                        )
                        .width(116.0)
                        .show_ui(ui, |ui| {
                            for model in &self.state.available_models {
                                ui.selectable_value(
                                    &mut self.state.settings.model,
                                    model.clone(),
                                    model,
                                );
                            }
                        });

                    // Sandbox pill
                    let prev_sandbox = self.state.settings.sandbox;
                    egui::ComboBox::from_id_salt("pler_sandbox_picker")
                        .selected_text(
                            RichText::new(self.state.settings.sandbox.label())
                                .size(12.0)
                                .color(p.text_secondary),
                        )
                        .width(118.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.state.settings.sandbox,
                                SandboxPreset::ReadOnly,
                                SandboxPreset::ReadOnly.label(),
                            );
                            ui.selectable_value(
                                &mut self.state.settings.sandbox,
                                SandboxPreset::WorkspaceWrite,
                                SandboxPreset::WorkspaceWrite.label(),
                            );
                            ui.selectable_value(
                                &mut self.state.settings.sandbox,
                                SandboxPreset::DangerFullAccess,
                                SandboxPreset::DangerFullAccess.label(),
                            );
                        });
                    if self.state.settings.sandbox != prev_sandbox {
                        self.send(BackendCommand::Bootstrap(self.state.settings.clone()));
                    }

                    // Approval pill
                    let prev_approval = self.state.settings.approval;
                    egui::ComboBox::from_id_salt("pler_approval_picker")
                        .selected_text(
                            RichText::new(self.state.settings.approval.label())
                                .size(12.0)
                                .color(p.text_secondary),
                        )
                        .width(112.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.state.settings.approval,
                                ApprovalPreset::OnRequest,
                                ApprovalPreset::OnRequest.label(),
                            );
                            ui.selectable_value(
                                &mut self.state.settings.approval,
                                ApprovalPreset::UnlessTrusted,
                                ApprovalPreset::UnlessTrusted.label(),
                            );
                            ui.selectable_value(
                                &mut self.state.settings.approval,
                                ApprovalPreset::Never,
                                ApprovalPreset::Never.label(),
                            );
                        });
                    if self.state.settings.approval != prev_approval {
                        self.send(BackendCommand::Bootstrap(self.state.settings.clone()));
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let (Some(thread_id), Some(turn_id)) = (
                            self.state.active_thread_id.clone(),
                            self.state.active_turn_id.clone(),
                        ) {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Stop")
                                            .size(12.5)
                                            .strong()
                                            .color(p.text_on_accent),
                                    )
                                    .fill(p.error)
                                    .corner_radius(CornerRadius::same(99)),
                                )
                                .clicked()
                            {
                                self.send(BackendCommand::InterruptTurn { thread_id, turn_id });
                            }
                        } else {
                            let can_send = self.state.harness_ready
                                && !self.state.composer_text.trim().is_empty();
                            let send_btn = ui.add_enabled(
                                can_send,
                                egui::Button::new(
                                    RichText::new("Send")
                                        .size(12.5)
                                        .strong()
                                        .color(p.text_on_accent),
                                )
                                .fill(if can_send {
                                    p.accent_primary
                                } else {
                                    p.bg_layer_2
                                })
                                .corner_radius(CornerRadius::same(99)),
                            );
                            if send_btn.clicked() {
                                trigger_submit = true;
                            }
                        }
                    });
                });
            });

        if trigger_submit {
            self.submit_prompt();
        }
    }

    fn render_stats_dock(&self, ui: &mut Ui, p: &PlerPalette) {
        ui.horizontal(|ui| {
            let ctx_text = match self.state.token_stats.context_window {
                Some(win) if win > 0 => {
                    let pct = (self.state.token_stats.total_tokens as f64 / win as f64) * 100.0;
                    format!(
                        "Context: {pct:.1}% ({} / {})",
                        format_compact_tokens(self.state.token_stats.total_tokens),
                        format_compact_tokens(win)
                    )
                }
                _ => format!(
                    "Tokens: {}",
                    format_compact_tokens(self.state.token_stats.total_tokens)
                ),
            };
            ui.label(
                RichText::new(format!(
                    "{ctx_text}  •  Enter to send, Shift+Enter for newline"
                ))
                .size(11.0)
                .color(p.text_caption),
            );
        });
    }

    fn render_right_sidebar(&mut self, ui: &mut Ui, p: &PlerPalette) {
        // Tab bar (Diffs / Terminal / Harness)
        ui.horizontal(|ui| {
            for (tab, label) in [
                (RightTab::Diffs, "Diffs"),
                (RightTab::Terminal, "Terminal"),
                (RightTab::Harness, "Harness"),
            ] {
                let active = self.state.right_tab == tab;
                let btn = ui.add(
                    egui::Button::new(RichText::new(label).size(12.5).color(if active {
                        p.text_primary
                    } else {
                        p.text_tertiary
                    }))
                    .fill(if active {
                        p.bg_sidebar_active
                    } else {
                        Color32::TRANSPARENT
                    })
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(8)),
                );
                if btn.clicked() {
                    self.state.right_tab = tab;
                }
            }
        });

        ui.add_space(6.0);
        ui.separator();
        ui.add_space(6.0);

        match self.state.right_tab {
            RightTab::Diffs => {
                ScrollArea::vertical()
                    .id_salt("pler_right_diffs")
                    .show(ui, |ui| {
                        if self.state.latest_diff.trim().is_empty() {
                            ui.label(
                                RichText::new(
                                    "No file edits in this turn yet.\nChanges made via apply_patch will appear here.",
                                )
                                .size(12.5)
                                .color(p.text_caption),
                            );
                        } else {
                            render_diff_lines(ui, &self.state.latest_diff, p);
                        }
                    });
            }
            RightTab::Terminal => {
                ScrollArea::vertical()
                    .id_salt("pler_right_terminal")
                    .show(ui, |ui| {
                        let mut found = false;
                        for entry in &self.state.entries {
                            if let ChatEntryKind::CommandExecution {
                                command,
                                output,
                                exit_code,
                                status,
                                ..
                            } = &entry.kind
                            {
                                found = true;
                                Frame::new()
                                    .fill(p.bg_code_block)
                                    .corner_radius(CornerRadius::same(8))
                                    .stroke(Stroke::new(0.5_f32, p.border_l2))
                                    .inner_margin(Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(status_dot(*status))
                                                    .size(9.0)
                                                    .color(status_color(*status, p)),
                                            );
                                            ui.label(
                                                RichText::new(format!("$ {command}"))
                                                    .font(FontId::monospace(11.5))
                                                    .color(p.text_primary),
                                            );
                                        });
                                        if let Some(code) = exit_code {
                                            ui.label(
                                                RichText::new(format!("exit {code}"))
                                                    .font(FontId::monospace(10.5))
                                                    .color(p.text_caption),
                                            );
                                        }
                                        if !output.is_empty() {
                                            ui.add_space(4.0);
                                            ui.label(
                                                RichText::new(tail_text(output, 1600))
                                                    .font(FontId::monospace(11.0))
                                                    .color(p.text_secondary),
                                            );
                                        }
                                    });
                                ui.add_space(6.0);
                            }
                        }
                        if !found {
                            ui.label(
                                RichText::new("Shell command outputs executed via exec-server + OS Sandbox appear here.")
                                    .size(12.5)
                                    .color(p.text_caption),
                            );
                        }
                    });
            }
            RightTab::Harness => {
                ScrollArea::vertical()
                    .id_salt("pler_right_harness")
                    .show(ui, |ui| {
                        render_info_card(
                            ui,
                            p,
                            "PLER Agent Harness",
                            &[
                                ("Engine", "codex-core (submission_loop + run_turn)"),
                                ("LLM Router", self.state.settings.base_url.as_str()),
                                ("Active Model", self.state.settings.model.as_str()),
                                ("Wire Protocol", "Responses API (SSE Streaming)"),
                                ("OS Sandbox", self.state.platform_sandbox.as_str()),
                                ("Sandbox Policy", self.state.settings.sandbox.label()),
                                ("Approval Gate", self.state.settings.approval.label()),
                                ("Status", self.state.harness_status.as_str()),
                            ],
                        );

                        ui.add_space(10.0);

                        if !self.state.plan_steps.is_empty() {
                            Frame::new()
                                .fill(p.bg_card)
                                .corner_radius(CornerRadius::same(10))
                                .stroke(Stroke::new(0.5_f32, p.border_l2))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new("Active Plan")
                                            .size(13.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    if let Some(expl) = &self.state.plan_explanation {
                                        ui.label(
                                            RichText::new(expl)
                                                .size(12.0)
                                                .color(p.text_secondary),
                                        );
                                    }
                                    ui.add_space(4.0);
                                    for step in &self.state.plan_steps {
                                        ui.label(
                                            RichText::new(format!(
                                                "[{}] {}",
                                                step.status, step.step
                                            ))
                                            .size(12.0)
                                            .color(p.text_secondary),
                                        );
                                    }
                                });
                            ui.add_space(10.0);
                        }

                        render_info_card(
                            ui,
                            p,
                            "Enabled Codex Subsystems",
                            &[
                                ("Shell & PTY", "exec-server + unified_exec"),
                                ("File Edits", "apply_patch (Freeform)"),
                                ("Policy Layer", "execpolicy + Guardian / Human Gate"),
                                ("Tools & Ext", "MCP (rmcp-client), Multi-Agent, Skills"),
                                ("Code Mode", "V8 JS Sandbox Isolate"),
                                ("Network", "Managed Network Proxy"),
                            ],
                        );
                    });
            }
        }
    }

    fn render_settings_modal(&mut self, ctx: &egui::Context, p: &PlerPalette) {
        let mut open = self.state.settings_open;
        let mut save_clicked = false;
        let mut fetch_models_clicked = false;

        egui::Window::new("PLER — 9Router & Harness Settings")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(480.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("9Router Base URL (OpenAI Responses API)")
                        .size(12.5)
                        .color(p.text_secondary),
                );
                ui.add(
                    TextEdit::singleline(&mut self.state.settings_draft.base_url)
                        .desired_width(f32::INFINITY)
                        .font(FontId::monospace(12.5)),
                );

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("9Router API Key (Bearer Token)")
                            .size(12.5)
                            .color(p.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.checkbox(&mut self.state.show_api_key, "Show");
                    });
                });
                ui.add(
                    TextEdit::singleline(&mut self.state.settings_draft.api_key)
                        .password(!self.state.show_api_key)
                        .desired_width(f32::INFINITY)
                        .font(FontId::monospace(12.5)),
                );

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Default Model")
                            .size(12.5)
                            .color(p.text_secondary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Fetch /v1/models").clicked() {
                            fetch_models_clicked = true;
                        }
                    });
                });
                ui.add(
                    TextEdit::singleline(&mut self.state.settings_draft.model)
                        .desired_width(f32::INFINITY)
                        .font(FontId::monospace(12.5)),
                );

                ui.add_space(8.0);
                ui.label(
                    RichText::new("Workspace Directory")
                        .size(12.5)
                        .color(p.text_secondary),
                );
                let mut cwd_str = self.state.settings_draft.cwd.display().to_string();
                if ui
                    .add(
                        TextEdit::singleline(&mut cwd_str)
                            .desired_width(f32::INFINITY)
                            .font(FontId::monospace(12.5)),
                    )
                    .changed()
                {
                    self.state.settings_draft.cwd = std::path::PathBuf::from(cwd_str);
                }

                ui.add_space(6.0);
                if !self.state.config_path.is_empty() {
                    ui.label(
                        RichText::new(format!("Config file: {}", self.state.config_path))
                            .font(FontId::monospace(11.0))
                            .color(p.text_caption),
                    );
                }

                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Save & Reload Harness")
                                    .size(13.0)
                                    .color(p.text_on_accent),
                            )
                            .fill(p.accent_primary)
                            .corner_radius(CornerRadius::same(8)),
                        )
                        .clicked()
                    {
                        save_clicked = true;
                    }
                    if ui.button("Cancel").clicked() {
                        self.state.settings_open = false;
                    }
                });
            });

        self.state.settings_open = open;

        if fetch_models_clicked {
            self.send(BackendCommand::FetchModels {
                base_url: self.state.settings_draft.base_url.clone(),
                api_key: self.state.settings_draft.api_key.clone(),
            });
        }
        if save_clicked {
            self.state.settings = self.state.settings_draft.clone();
            self.state.has_api_key = !self.state.settings.api_key.trim().is_empty();
            self.state.settings_open = false;
            self.send(BackendCommand::SaveAndReload(self.state.settings.clone()));
        }
    }

    fn start_fresh_session(&mut self) {
        self.state.active_thread_id = None;
        self.state.clear_conversation();
        self.send(BackendCommand::NewThread {
            cwd: self.state.settings.cwd.clone(),
            model: self.state.settings.model.clone(),
            sandbox: self.state.settings.sandbox,
            approval: self.state.settings.approval,
        });
    }
}

fn render_chat_entry(ui: &mut Ui, entry: &mut ChatEntry, p: &PlerPalette) {
    match &mut entry.kind {
        ChatEntryKind::UserMessage { text } => {
            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                Frame::new()
                    .fill(p.bg_user_bubble)
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.set_max_width((CHAT_MAX_WIDTH * 0.78).min(ui.available_width()));
                        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                            ui.label(RichText::new(text.as_str()).size(14.0).color(p.text_primary));
                        });
                    });
            });
        }
        ChatEntryKind::AssistantMessage { text, streaming } => {
            ui.vertical(|ui| {
                render_markdown_simple(ui, text, p);
                if *streaming {
                    ui.label(RichText::new("▍").color(p.accent_primary));
                }
            });
        }
        ChatEntryKind::Reasoning {
            summary,
            body,
            expanded,
            streaming,
        } => {
            let preview_src = if !summary.trim().is_empty() {
                summary.as_str()
            } else {
                body.as_str()
            };
            let first_line = preview_src.lines().next().unwrap_or("Thinking...");
            let label = if *streaming {
                format!("◌ Thinking · {}", truncate_str(first_line, 68))
            } else {
                format!("◉ Thought · {}", truncate_str(first_line, 68))
            };
            let header = ui
                .add(
                    egui::Button::new(RichText::new(label).size(12.5).color(p.text_tertiary))
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE),
                );
            if header.clicked() {
                *expanded = !*expanded;
            }
            if *expanded {
                Frame::new()
                    .fill(p.bg_card)
                    .corner_radius(CornerRadius::same(10))
                    .stroke(Stroke::new(0.5_f32, p.border_l1))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if !summary.trim().is_empty() {
                            ui.label(
                                RichText::new(summary.as_str())
                                    .size(12.5)
                                    .color(p.text_secondary),
                            );
                        }
                        if !body.trim().is_empty() {
                            ui.label(
                                RichText::new(body.as_str())
                                    .size(12.0)
                                    .color(p.text_tertiary),
                            );
                        }
                    });
            }
        }
        ChatEntryKind::CommandExecution {
            command,
            cwd,
            output,
            exit_code,
            duration_ms,
            status,
            expanded,
        } => {
            Frame::new()
                .fill(p.bg_code_block)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(0.5_f32, p.border_l2))
                .inner_margin(Margin::ZERO)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    Frame::new()
                        .fill(p.bg_code_banner)
                        .corner_radius(CornerRadius {
                            nw: 9,
                            ne: 9,
                            sw: if *expanded { 0 } else { 9 },
                            se: if *expanded { 0 } else { 9 },
                        })
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(status_dot(*status))
                                        .size(10.0)
                                        .color(status_color(*status, p)),
                                );
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(format!("$ {command}"))
                                                .font(FontId::monospace(12.5))
                                                .color(p.text_primary),
                                        )
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                    )
                                    .clicked()
                                {
                                    *expanded = !*expanded;
                                }

                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if let Some(ms) = duration_ms {
                                        ui.label(
                                            RichText::new(format!("{ms}ms"))
                                                .font(FontId::monospace(11.0))
                                                .color(p.text_caption),
                                        );
                                    }
                                    if let Some(code) = exit_code {
                                        ui.label(
                                            RichText::new(format!("exit {code}"))
                                                .font(FontId::monospace(11.0))
                                                .color(if *code == 0 {
                                                    p.success
                                                } else {
                                                    p.error
                                                }),
                                        );
                                    }
                                });
                            });
                        });

                    if *expanded {
                        Frame::new()
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(format!("cwd: {cwd}"))
                                        .font(FontId::monospace(10.5))
                                        .color(p.text_caption),
                                );
                                if !output.is_empty() {
                                    ui.add_space(4.0);
                                    ScrollArea::vertical()
                                        .id_salt(format!("cmd-out-{}", entry.id))
                                        .max_height(220.0)
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(tail_text(output, 4000))
                                                    .font(FontId::monospace(11.5))
                                                    .color(p.text_secondary),
                                            );
                                        });
                                }
                            });
                    }
                });
        }
        ChatEntryKind::FileChange {
            changes,
            status,
            expanded,
        } => {
            Frame::new()
                .fill(p.bg_card)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(0.5_f32, p.border_l2))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(status_dot(*status))
                                .size(10.0)
                                .color(status_color(*status, p)),
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!(
                                        "File Changes ({} file{})",
                                        changes.len(),
                                        if changes.len() == 1 { "" } else { "s" }
                                    ))
                                    .size(13.0)
                                    .strong()
                                    .color(p.text_primary),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                            )
                            .clicked()
                        {
                            *expanded = !*expanded;
                        }
                    });
                    if *expanded {
                        for change in changes {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!("[{}] {}", change.kind, change.path))
                                    .font(FontId::monospace(12.0))
                                    .color(p.accent_text),
                            );
                            if !change.diff.trim().is_empty() {
                                render_diff_lines(ui, &change.diff, p);
                            }
                        }
                    }
                });
        }
        ChatEntryKind::McpToolCall {
            server,
            tool,
            arguments,
            result_preview,
            status,
            expanded,
        } => {
            Frame::new()
                .fill(p.bg_card)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(0.5_f32, p.border_l2))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(status_dot(*status))
                                .size(10.0)
                                .color(status_color(*status, p)),
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(format!("MCP · {server}/{tool}"))
                                        .font(FontId::monospace(12.5))
                                        .color(p.text_primary),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE),
                            )
                            .clicked()
                        {
                            *expanded = !*expanded;
                        }
                    });
                    if *expanded {
                        if !arguments.is_empty() {
                            ui.label(
                                RichText::new(tail_text(arguments, 800))
                                    .font(FontId::monospace(11.0))
                                    .color(p.text_caption),
                            );
                        }
                        if !result_preview.is_empty() {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(tail_text(result_preview, 1200))
                                    .font(FontId::monospace(11.5))
                                    .color(p.text_secondary),
                            );
                        }
                    }
                });
        }
        ChatEntryKind::SubAgent {
            tool,
            prompt,
            status,
        } => {
            Frame::new()
                .fill(p.bg_card)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(0.5_f32, p.border_l2))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(status_dot(*status))
                                .size(10.0)
                                .color(status_color(*status, p)),
                        );
                        ui.label(
                            RichText::new(format!("Sub-Agent · {tool}"))
                                .size(12.5)
                                .strong()
                                .color(p.done_violet),
                        );
                    });
                    if !prompt.is_empty() {
                        ui.label(
                            RichText::new(truncate_str(prompt, 240))
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                    }
                });
        }
        ChatEntryKind::Plan { text } => {
            Frame::new()
                .fill(p.bg_card)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(0.5_f32, p.accent_primary))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("Proposed Plan")
                            .size(13.0)
                            .strong()
                            .color(p.accent_text),
                    );
                    ui.add_space(4.0);
                    ui.label(RichText::new(text.as_str()).size(13.0).color(p.text_primary));
                });
        }
        ChatEntryKind::Compaction => {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("──────── Context auto-compacted by codex-core ────────")
                        .size(11.5)
                        .color(p.text_caption),
                );
            });
        }
        ChatEntryKind::Notice { is_error, message } => {
            Frame::new()
                .fill(if *is_error { p.error_bg } else { p.bg_card })
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(
                    0.5_f32,
                    if *is_error { p.error } else { p.border_l2 },
                ))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(message.as_str())
                            .size(12.5)
                            .color(if *is_error { p.error } else { p.text_secondary }),
                    );
                });
        }
    }
}

/// Lightweight native markdown renderer supporting fenced code blocks, headings, and lists.
fn render_markdown_simple(ui: &mut Ui, text: &str, p: &PlerPalette) {
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();

    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("```") {
            if in_code {
                render_code_block(ui, &code_lang, &code_buf, p);
                code_lang.clear();
                code_buf.clear();
                in_code = false;
            } else {
                in_code = true;
                code_lang = rest.trim().to_string();
            }
            continue;
        }
        if in_code {
            if !code_buf.is_empty() {
                code_buf.push('\n');
            }
            code_buf.push_str(line);
            continue;
        }

        if let Some(h) = line.strip_prefix("### ") {
            ui.add_space(4.0);
            ui.label(RichText::new(h).size(15.0).strong().color(p.text_primary));
        } else if let Some(h) = line.strip_prefix("## ") {
            ui.add_space(6.0);
            ui.label(RichText::new(h).size(16.5).strong().color(p.text_primary));
        } else if let Some(h) = line.strip_prefix("# ") {
            ui.add_space(8.0);
            ui.label(RichText::new(h).size(18.0).strong().color(p.text_primary));
        } else if line.trim().is_empty() {
            ui.add_space(4.0);
        } else {
            ui.label(RichText::new(line).size(14.0).color(p.text_primary));
        }
    }

    if in_code && !code_buf.is_empty() {
        render_code_block(ui, &code_lang, &code_buf, p);
    }
}

fn render_code_block(ui: &mut Ui, lang: &str, code: &str, p: &PlerPalette) {
    ui.add_space(4.0);
    Frame::new()
        .fill(p.bg_code_block)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(0.5_f32, p.border_l2))
        .inner_margin(Margin::ZERO)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            Frame::new()
                .fill(p.bg_code_banner)
                .corner_radius(CornerRadius {
                    nw: 9,
                    ne: 9,
                    sw: 0,
                    se: 0,
                })
                .inner_margin(Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if lang.is_empty() { "code" } else { lang })
                                .font(FontId::monospace(11.0))
                                .color(p.text_tertiary),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Copy").size(11.0).color(p.text_tertiary),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                                )
                                .clicked()
                            {
                                ui.ctx().copy_text(code.to_string());
                            }
                        });
                    });
                });
            Frame::new()
                .inner_margin(Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(code)
                            .font(FontId::monospace(12.5))
                            .color(p.text_secondary),
                    );
                });
        });
    ui.add_space(4.0);
}

fn render_diff_lines(ui: &mut Ui, diff: &str, p: &PlerPalette) {
    Frame::new()
        .fill(p.bg_code_block)
        .corner_radius(CornerRadius::same(8))
        .stroke(Stroke::new(0.5_f32, p.border_l1))
        .inner_margin(Margin::same(6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            for line in diff.lines().take(200) {
                let (bg, fg) = if line.starts_with('+') && !line.starts_with("+++") {
                    (p.diff_added_bg, p.diff_added_marker)
                } else if line.starts_with('-') && !line.starts_with("---") {
                    (p.diff_deleted_bg, p.diff_deleted_marker)
                } else if line.starts_with("@@") {
                    (Color32::TRANSPARENT, p.accent_text)
                } else {
                    (Color32::TRANSPARENT, p.text_secondary)
                };
                Frame::new()
                    .fill(bg)
                    .inner_margin(Margin::symmetric(4, 1))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(line).font(FontId::monospace(11.5)).color(fg));
                    });
            }
        });
}

fn render_info_card(ui: &mut Ui, p: &PlerPalette, title: &str, rows: &[(&str, &str)]) {
    Frame::new()
        .fill(p.bg_card)
        .corner_radius(CornerRadius::same(10))
        .stroke(Stroke::new(0.5_f32, p.border_l2))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(13.0).strong().color(p.text_primary));
            ui.add_space(6.0);
            for (k, v) in rows {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{k}:")).size(11.5).color(p.text_caption));
                    ui.label(
                        RichText::new(*v)
                            .font(FontId::monospace(11.5))
                            .color(p.text_secondary),
                    );
                });
            }
        });
}

fn status_dot(status: ItemStatus) -> &'static str {
    match status {
        ItemStatus::Running => "◌",
        ItemStatus::Completed => "●",
        ItemStatus::Failed => "✖",
        ItemStatus::Declined => "⊘",
    }
}

fn status_color(status: ItemStatus, p: &PlerPalette) -> Color32 {
    match status {
        ItemStatus::Running => p.accent_primary,
        ItemStatus::Completed => p.success,
        ItemStatus::Failed => p.error,
        ItemStatus::Declined => p.warn,
    }
}

fn shorten_path(path: &str, max_len: usize) -> String {
    if path.chars().count() <= max_len {
        return path.to_string();
    }
    let tail: String = path
        .chars()
        .rev()
        .take(max_len.saturating_sub(1))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("…{tail}")
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let head: String = s.chars().take(max_chars).collect();
        format!("{head}…")
    }
}

fn tail_text(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut idx = s.len() - max_bytes;
    while !s.is_char_boundary(idx) && idx < s.len() {
        idx += 1;
    }
    &s[idx..]
}

fn format_compact_tokens(tokens: i64) -> String {
    if tokens >= 1_000_000 {
        format!("{:.1}M", tokens as f64 / 1_000_000.0)
    } else if tokens >= 1_000 {
        format!("{:.1}k", tokens as f64 / 1_000.0)
    } else {
        tokens.to_string()
    }
}

use crate::art;
use crate::catalog::DESKTOPS;
use crate::model::{
    DesktopCategory, GpuChoice, KernelChoice, OS_NAME, OS_TAGLINE, format_bytes,
};
use crate::state::{App, Modal, Screen, SystemField, TargetOption};
use crate::theme;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, Gauge, List, ListItem, ListState, Paragraph, Wrap,
};

pub fn draw(frame: &mut Frame, app: &App) {
    let root = frame.area();
    frame.render_widget(Block::default().style(theme::base()), root);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(14),
            Constraint::Length(2),
            Constraint::Length(1),
        ])
        .split(root);
    draw_header(frame, chunks[0], app);
    match app.screen {
        Screen::Welcome => draw_welcome(frame, chunks[1], app),
        Screen::Target => draw_target(frame, chunks[1], app),
        Screen::Kernel => draw_kernel(frame, chunks[1], app),
        Screen::Gpu => draw_gpu(frame, chunks[1], app),
        Screen::Desktop => draw_desktop(frame, chunks[1], app),
        Screen::System => draw_system(frame, chunks[1], app),
        Screen::Summary => draw_summary(frame, chunks[1], app),
        Screen::Installing => draw_installing(frame, chunks[1], app),
        Screen::Done => draw_done(frame, chunks[1], app),
    }
    draw_keybar(frame, chunks[2], app);
    art::render_footer_axis(chunks[3], frame.buffer_mut());
    if let Some(modal) = &app.modal {
        draw_modal(frame, root, modal);
    }
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let wire_area = Rect {
        x: area.x,
        y: area.y,
        width: area.width,
        height: 1,
    };
    art::render_horizon_line(wire_area, frame.buffer_mut(), app.tick);
    let step_idx = app.screen.index().min(Screen::FLOW.len().saturating_sub(1));
    let mut step_spans = Vec::new();
    let mode_tag = if app.dry_run { " [DRY-RUN]" } else { "" };
    step_spans.push(Span::styled(
        format!(" {} ", OS_NAME),
        Style::default()
            .fg(theme::TEXT_BRIGHT)
            .bg(theme::BADGE_BG)
            .add_modifier(Modifier::BOLD),
    ));
    step_spans.push(Span::styled(mode_tag, theme::amber()));
    step_spans.push(Span::raw("  "));
    for (i, s) in Screen::FLOW.iter().enumerate() {
        let marker = if i < step_idx {
            "▪"
        } else if i == step_idx {
            "◈"
        } else {
            "·"
        };
        let style = if i == step_idx {
            theme::accent()
        } else if i < step_idx {
            theme::phosphor()
        } else {
            theme::dim()
        };
        step_spans.push(Span::styled(format!("{} {} ", marker, s.title()), style));
    }
    let title_row = Rect {
        x: area.x,
        y: area.y + 1,
        width: area.width,
        height: 1,
    };
    frame.render_widget(Paragraph::new(Line::from(step_spans)), title_row);
}

fn panel_block(title: &str, active: bool) -> Block<'static> {
    Block::default()
        .title(Span::styled(
            format!(" :: {} :: ", title),
            if active {
                theme::bright()
            } else {
                theme::dim()
            },
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(theme::border(active))
        .style(theme::panel())
}

fn draw_welcome(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(56), Constraint::Percentage(44)])
        .split(area);
    let left_block = panel_block("BOUNDARY", false);
    let left_inner = left_block.inner(cols[0]);
    frame.render_widget(left_block, cols[0]);
    let mut art_lines = Vec::new();
    art_lines.push(Line::from(""));
    art_lines.push(Line::from(""));
    art_lines.extend(art::render_emblem_lines(app.tick));
    art_lines.push(Line::from(""));
    art_lines.push(Line::from(Span::styled(art::TITLE_WORDMARK, theme::bright())));
    art_lines.push(Line::from(Span::styled(OS_TAGLINE, theme::dim())));
    frame.render_widget(
        Paragraph::new(art_lines).alignment(Alignment::Center),
        left_inner,
    );
    let right_block = panel_block("NODE STATUS", true);
    let right_inner = right_block.inner(cols[1]);
    frame.render_widget(right_block, cols[1]);
    let mut lines = vec![
        Line::from(vec![
            Span::styled("Identity     :: ", theme::dim()),
            Span::styled(OS_NAME, theme::bright()),
        ]),
        Line::from(vec![
            Span::styled("Bootloader   :: ", theme::dim()),
            Span::styled("Limine (UEFI + BIOS)", theme::phosphor()),
        ]),
        Line::from(vec![
            Span::styled("Filesystem   :: ", theme::dim()),
            Span::styled("Btrfs compress=zstd:3", theme::phosphor()),
        ]),
        Line::from(vec![
            Span::styled("Language     :: ", theme::dim()),
            Span::styled("en_US.UTF-8", Style::default().fg(theme::TEXT)),
        ]),
        Line::from(vec![
            Span::styled("Audio Stack  :: ", theme::dim()),
            Span::styled("PipeWire + WirePlumber", theme::phosphor()),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Firmware     :: ", theme::dim()),
            Span::styled(app.probe.firmware.label(), theme::bright()),
        ]),
        Line::from(vec![
            Span::styled("CPU Vendor   :: ", theme::dim()),
            Span::styled(&app.probe.cpu_vendor, Style::default().fg(theme::TEXT)),
        ]),
        Line::from(vec![
            Span::styled("Memory       :: ", theme::dim()),
            Span::styled(
                format!("{} MiB (zram auto)", app.probe.total_ram_mib),
                Style::default().fg(theme::TEXT),
            ),
        ]),
        Line::from(vec![
            Span::styled("Network      :: ", theme::dim()),
            if app.probe.network_online {
                Span::styled("LINK UP", theme::phosphor())
            } else {
                Span::styled("OFFLINE (connect before real install)", theme::amber())
            },
        ]),
        Line::from(vec![
            Span::styled("Drives Found :: ", theme::dim()),
            Span::styled(
                app.probe.disks.len().to_string(),
                Style::default().fg(theme::TEXT),
            ),
        ]),
    ];
    if !app.probe.windows_hosts.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("Windows      :: ", theme::amber()),
            Span::styled(
                format!(
                    "Detected {} host(s) — dual-boot safe mode ready",
                    app.probe.windows_hosts.len()
                ),
                theme::amber(),
            ),
        ]));
    }
    if let Some(gpu) = app.probe.gpus.first() {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("GPU Probe    :: ", theme::dim()),
            Span::styled(
                format!("{} ({})", gpu.vendor, gpu.slot),
                Style::default().fg(theme::TEXT),
            ),
        ]));
    }
    if let Some(rec) = &app.recovered_notice {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(rec.clone(), theme::accent())));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Every disk change is staged first and backed up before writing.",
        theme::dim(),
    )));
    lines.push(Line::from(Span::styled(
        "Press Enter to begin node configuration.",
        theme::phosphor(),
    )));
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), right_inner);
}

fn draw_target(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .split(area);
    let left_block = panel_block("SELECT STORAGE TARGET", true);
    let left_inner = left_block.inner(cols[0]);
    frame.render_widget(left_block, cols[0]);
    let items: Vec<ListItem> = if app.target_options.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "No usable drives (>= 16 GiB) detected.",
            theme::accent(),
        )))]
    } else {
        app.target_options
            .iter()
            .map(|opt| match opt {
                TargetOption::UseFreeSpace {
                    disk,
                    size_bytes,
                    windows_esp,
                    ..
                } => {
                    let badge = if windows_esp.is_some() {
                        Span::styled(" [DUAL-BOOT SAFE] ", theme::amber())
                    } else {
                        Span::styled(" [RECOMMENDED] ", theme::phosphor())
                    };
                    ListItem::new(Line::from(vec![
                        badge,
                        Span::styled(
                            format!("Free space on {} ({}) ", disk.path, format_bytes(*size_bytes)),
                            Style::default().fg(theme::TEXT_BRIGHT),
                        ),
                        Span::styled(disk.model.clone(), theme::dim()),
                    ]))
                }
                TargetOption::UseCustomPartition {
                    root_partition,
                    efi_partition,
                    ..
                } => ListItem::new(Line::from(vec![
                    Span::styled(" [PARTITION] ", theme::phosphor()),
                    Span::styled(
                        format!(
                            "Root {} (ESP: {})",
                            root_partition,
                            efi_partition.as_deref().unwrap_or("none")
                        ),
                        Style::default().fg(theme::TEXT),
                    ),
                ])),
                TargetOption::LaunchCfdisk { disk } => ListItem::new(Line::from(vec![
                    Span::styled(" [CFDISK] ", Style::default().fg(theme::BORDER_ACTIVE)),
                    Span::styled(
                        format!("Open cfdisk on {} ({})", disk.path, format_bytes(disk.size_bytes)),
                        Style::default().fg(theme::TEXT),
                    ),
                ])),
                TargetOption::WipeEntireDisk { disk } => ListItem::new(Line::from(vec![
                    Span::styled(" [ERASE ALL] ", theme::accent()),
                    Span::styled(
                        format!("Wipe {} ({}) ", disk.path, format_bytes(disk.size_bytes)),
                        Style::default().fg(theme::TEXT),
                    ),
                    Span::styled(disk.model.clone(), theme::dim()),
                ])),
            })
            .collect()
    };
    let mut state = ListState::default();
    if !app.target_options.is_empty() {
        state.select(Some(app.target_cursor));
    }
    let list = List::new(items)
        .highlight_style(theme::selected())
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(list, left_inner, &mut state);
    let right_block = panel_block("DRIVE INSPECTOR", false);
    let right_inner = right_block.inner(cols[1]);
    frame.render_widget(right_block, cols[1]);
    let mut details = Vec::new();
    if let Some(opt) = app.target_options.get(app.target_cursor) {
        let disk = match opt {
            TargetOption::UseFreeSpace { disk, .. } => disk,
            TargetOption::WipeEntireDisk { disk } => disk,
            TargetOption::LaunchCfdisk { disk } => disk,
            TargetOption::UseCustomPartition { disk, .. } => disk,
        };
        details.push(Line::from(vec![
            Span::styled("Device  :: ", theme::dim()),
            Span::styled(&disk.path, theme::bright()),
        ]));
        details.push(Line::from(vec![
            Span::styled("Model   :: ", theme::dim()),
            Span::styled(&disk.model, Style::default().fg(theme::TEXT)),
        ]));
        details.push(Line::from(vec![
            Span::styled("Table   :: ", theme::dim()),
            Span::styled(
                format!("{} / {}", disk.pt_type, format_bytes(disk.size_bytes)),
                Style::default().fg(theme::TEXT),
            ),
        ]));
        if let Some(win) = &disk.windows {
            details.push(Line::from(""));
            details.push(Line::from(Span::styled(
                format!("WINDOWS DETECTED on {}", win.ntfs_partition),
                theme::amber(),
            )));
            details.push(Line::from(Span::styled(
                "Its partition & ESP will never be erased in Free Space mode.",
                theme::dim(),
            )));
        }
        details.push(Line::from(""));
        details.push(Line::from(Span::styled("Partitions:", theme::dim())));
        for p in &disk.partitions {
            let tag = if p.is_windows {
                " [WIN]"
            } else if p.is_esp {
                " [ESP]"
            } else if p.is_windows_recovery {
                " [WIN-REC]"
            } else {
                ""
            };
            details.push(Line::from(Span::styled(
                format!("  {} {} {}{}", p.path, format_bytes(p.size_bytes), p.fstype, tag),
                if p.is_windows {
                    theme::amber()
                } else {
                    Style::default().fg(theme::TEXT)
                },
            )));
        }
        for region in &disk.free_regions {
            details.push(Line::from(Span::styled(
                format!("  UNALLOCATED {}", format_bytes(region.size_bytes)),
                theme::phosphor(),
            )));
        }
        details.push(Line::from(""));
        details.extend(art::render_mini_art(art::NODE_ART, app.tick));
    }
    frame.render_widget(Paragraph::new(details).wrap(Wrap { trim: true }), right_inner);
}

fn draw_kernel(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .split(area);
    let block = panel_block("SELECT KERNEL", true);
    let inner = block.inner(cols[0]);
    frame.render_widget(block, cols[0]);
    let items: Vec<ListItem> = KernelChoice::ALL
        .iter()
        .map(|k| {
            ListItem::new(vec![
                Line::from(Span::styled(k.label(), theme::bright())),
                Line::from(Span::styled(format!("  {}", k.summary()), theme::dim())),
                Line::from(""),
            ])
        })
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.kernel_cursor));
    let list = List::new(items)
        .highlight_style(theme::selected())
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(list, inner, &mut state);
    let right = panel_block("KERNEL NOTES", false);
    let r_inner = right.inner(cols[1]);
    frame.render_widget(right, cols[1]);
    let mut lines = vec![
        Line::from(Span::styled("Bootloader: Limine", theme::phosphor())),
        Line::from(Span::styled("Root FS:    Btrfs compress=zstd:3", theme::phosphor())),
        Line::from(Span::styled("Swap:       zram (zstd, capped 8 GiB)", theme::dim())),
        Line::from(""),
    ];
    lines.extend(art::render_mini_art(art::TOWER_ART, app.tick));
    frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), r_inner);
}

fn draw_gpu(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(64), Constraint::Percentage(36)])
        .split(area);
    let block = panel_block("GRAPHICS & DRIVER STACK", true);
    let inner = block.inner(cols[0]);
    frame.render_widget(block, cols[0]);
    let suggested = crate::probe::suggest_gpu_choice(&app.probe.gpus);
    let items: Vec<ListItem> = GpuChoice::ALL
        .iter()
        .map(|g| {
            let tag = if *g == suggested { " [AUTO]" } else { "" };
            ListItem::new(Line::from(vec![
                Span::styled(g.label(), Style::default().fg(theme::TEXT_BRIGHT)),
                Span::styled(tag, theme::phosphor()),
            ]))
        })
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.gpu_cursor));
    let list = List::new(items)
        .highlight_style(theme::selected())
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(list, inner, &mut state);
    let right = panel_block("DETECTED GPUS", false);
    let r_inner = right.inner(cols[1]);
    frame.render_widget(right, cols[1]);
    let mut lines = Vec::new();
    if app.probe.gpus.is_empty() {
        lines.push(Line::from(Span::styled(
            "No discrete GPU reported by lspci.",
            theme::dim(),
        )));
    } else {
        for g in &app.probe.gpus {
            lines.push(Line::from(Span::styled(
                format!("[{}] {}", g.vendor, g.slot),
                theme::phosphor(),
            )));
            lines.push(Line::from(Span::styled(
                format!("  {}", g.name),
                Style::default().fg(theme::TEXT),
            )));
            lines.push(Line::from(""));
        }
    }
    let selected_gpu = GpuChoice::ALL[app.gpu_cursor];
    lines.push(Line::from(Span::styled("Selected profile:", theme::dim())));
    lines.push(Line::from(Span::styled(
        selected_gpu.summary(),
        Style::default().fg(theme::TEXT),
    )));
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), r_inner);
}

fn draw_desktop(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(10)])
        .split(area);
    let cat_label = match app.desktop_category_filter {
        None => "ALL",
        Some(c) => c.label(),
    };
    let filter_bar = Paragraph::new(Line::from(vec![
        Span::styled(" Filter (/): ", theme::dim()),
        Span::styled(
            if app.desktop_filter.is_empty() && !app.editing_filter {
                "type / to search 34 environments...".to_string()
            } else {
                format!(
                    "{}{}",
                    app.desktop_filter,
                    if app.editing_filter { "_" } else { "" }
                )
            },
            if app.editing_filter {
                theme::bright()
            } else {
                Style::default().fg(theme::TEXT)
            },
        ),
        Span::styled("    Category (Tab): ", theme::dim()),
        Span::styled(format!("[{}]", cat_label), theme::phosphor()),
    ]))
    .block(panel_block("DESKTOP / WINDOW MANAGER CATALOG", app.editing_filter));
    frame.render_widget(filter_bar, rows[0]);
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(rows[1]);
    let list_block = panel_block(
        &format!("ENVIRONMENTS ({})", app.filtered_desktop_indices().len()),
        !app.editing_filter,
    );
    let list_inner = list_block.inner(cols[0]);
    frame.render_widget(list_block, cols[0]);
    let indices = app.filtered_desktop_indices();
    let items: Vec<ListItem> = indices
        .iter()
        .map(|&idx| {
            let d = &DESKTOPS[idx];
            let badge_style = match d.category {
                DesktopCategory::Minimal => theme::phosphor(),
                DesktopCategory::DesktopEnvironment => theme::amber(),
                DesktopCategory::WaylandCompositor => Style::default().fg(theme::BORDER_ACTIVE),
                DesktopCategory::X11WindowManager => theme::dim(),
            };
            ListItem::new(Line::from(vec![
                Span::styled(format!("{:<13}", d.category.label()), badge_style),
                Span::styled(format!("{:<16}", d.name), theme::bright()),
                Span::styled(format!("~{} MiB", d.approx_mb), theme::dim()),
            ]))
        })
        .collect();
    let mut state = ListState::default();
    if !indices.is_empty() {
        state.select(Some(app.desktop_cursor.min(indices.len() - 1)));
    }
    let list = List::new(items)
        .highlight_style(theme::selected())
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(list, list_inner, &mut state);
    let detail_block = panel_block("PACKAGE DETAILS", false);
    let detail_inner = detail_block.inner(cols[1]);
    frame.render_widget(detail_block, cols[1]);
    if let Some(&idx) = indices.get(app.desktop_cursor) {
        let d = &DESKTOPS[idx];
        let lines = vec![
            Line::from(Span::styled(d.name, theme::bright())),
            Line::from(Span::styled(d.category.label(), theme::phosphor())),
            Line::from(""),
            Line::from(Span::styled(d.summary, Style::default().fg(theme::TEXT))),
            Line::from(""),
            Line::from(vec![
                Span::styled("Display Manager :: ", theme::dim()),
                Span::styled(
                    d.display_manager.unwrap_or("none (TTY login)"),
                    Style::default().fg(theme::TEXT),
                ),
            ]),
            Line::from(vec![
                Span::styled("Approx. Size    :: ", theme::dim()),
                Span::styled(format!("~{} MiB", d.approx_mb), Style::default().fg(theme::TEXT)),
            ]),
            Line::from(""),
            Line::from(Span::styled("Packages:", theme::dim())),
            Line::from(Span::styled(
                if d.packages.is_empty() {
                    "(none — pure minimal base)".to_string()
                } else {
                    d.packages.join(", ")
                },
                Style::default().fg(theme::TEXT),
            )),
        ];
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), detail_inner);
    }
}

fn draw_system(frame: &mut Frame, area: Rect, app: &App) {
    let block = panel_block("IDENTITY, TIMEZONE & ANTI-BLOAT", true);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let masked_pw: String = if app.config.password.is_empty() {
        "(required, min 4 chars)".to_string()
    } else {
        "•".repeat(app.config.password.len())
    };
    let rows = [
        (
            SystemField::Hostname,
            "Hostname",
            app.config.hostname.clone(),
            "Machine name on network",
        ),
        (
            SystemField::Username,
            "Username",
            app.config.username.clone(),
            "Primary wheel/sudo user",
        ),
        (
            SystemField::Password,
            "Password",
            masked_pw,
            "Also used for root account",
        ),
        (
            SystemField::Timezone,
            "Timezone",
            app.config.timezone.clone(),
            "Use Left/Right to cycle",
        ),
        (
            SystemField::Snapper,
            "Snapper Snapshots",
            if app.config.enable_snapper {
                "[ON] pre/post pacman snapshots (strict limit 5)".to_string()
            } else {
                "[OFF] leanest disk usage (timers + paccache still ON)".to_string()
            },
            "Toggle with Space or Left/Right",
        ),
        (
            SystemField::LimineTimeout,
            "Limine Timeout",
            format!("{} seconds", app.config.limine_timeout),
            "Use Left/Right to adjust (0-30s)",
        ),
    ];
    let items: Vec<ListItem> = rows
        .iter()
        .enumerate()
        .map(|(i, (_, label, val, hint))| {
            let cursor_edit = if app.editing_text && app.system_cursor == i {
                "_"
            } else {
                ""
            };
            ListItem::new(vec![
                Line::from(vec![
                    Span::styled(format!("{:<20}", label), theme::dim()),
                    Span::styled(format!("{}{}", val, cursor_edit), theme::bright()),
                ]),
                Line::from(Span::styled(format!("                    {}", hint), theme::dim())),
                Line::from(""),
            ])
        })
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.system_cursor));
    let list = List::new(items)
        .highlight_style(theme::selected())
        .highlight_symbol("▸ ");
    frame.render_stateful_widget(list, inner, &mut state);
}

fn draw_summary(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);
    let left = panel_block("CONFIGURATION", false);
    let l_inner = left.inner(cols[0]);
    frame.render_widget(left, cols[0]);
    let target_line = app
        .config
        .target
        .as_ref()
        .map(|t| t.summary_line())
        .unwrap_or_else(|| "none".to_string());
    let summary_lines = vec![
        Line::from(vec![Span::styled("OS       :: ", theme::dim()), Span::styled(OS_NAME, theme::bright())]),
        Line::from(vec![Span::styled("Mode     :: ", theme::dim()), Span::styled(app.config.firmware.label(), theme::phosphor())]),
        Line::from(vec![Span::styled("Kernel   :: ", theme::dim()), Span::styled(app.config.kernel.package(), Style::default().fg(theme::TEXT))]),
        Line::from(vec![Span::styled("GPU      :: ", theme::dim()), Span::styled(app.config.gpu.label(), Style::default().fg(theme::TEXT))]),
        Line::from(vec![Span::styled("Desktop  :: ", theme::dim()), Span::styled(app.current_desktop_name(), Style::default().fg(theme::TEXT))]),
        Line::from(vec![Span::styled("Host     :: ", theme::dim()), Span::styled(&app.config.hostname, Style::default().fg(theme::TEXT))]),
        Line::from(vec![Span::styled("User     :: ", theme::dim()), Span::styled(&app.config.username, Style::default().fg(theme::TEXT))]),
        Line::from(vec![Span::styled("Timezone :: ", theme::dim()), Span::styled(&app.config.timezone, Style::default().fg(theme::TEXT))]),
        Line::from(vec![Span::styled("Snapper  :: ", theme::dim()), Span::styled(if app.config.enable_snapper { "enabled" } else { "disabled" }, theme::phosphor())]),
        Line::from(""),
        Line::from(Span::styled("Target:", theme::dim())),
        Line::from(Span::styled(target_line, theme::amber())),
        Line::from(""),
        Line::from(Span::styled("No bytes have been written yet.", theme::phosphor())),
        Line::from(Span::styled("Press Enter to commit & deploy.", theme::accent())),
    ];
    frame.render_widget(Paragraph::new(summary_lines).wrap(Wrap { trim: true }), l_inner);
    let right = panel_block("STAGED EXECUTION PLAN", true);
    let r_inner = right.inner(cols[1]);
    frame.render_widget(right, cols[1]);
    let mut lines = Vec::new();
    for (i, step) in app.plan_cache.iter().enumerate() {
        let badge = if step.destructive {
            Span::styled(" [DESTRUCTIVE] ", theme::accent())
        } else {
            Span::styled(" [SAFE] ", theme::phosphor())
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{}. {:<14}", i + 1, step.stage), theme::bright()),
            badge,
        ]));
        lines.push(Line::from(Span::styled(
            format!("   {}", step.detail),
            Style::default().fg(theme::TEXT),
        )));
    }
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), r_inner);
}

fn draw_installing(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(10)])
        .split(area);
    let gauge_block = panel_block("DEPLOYMENT PROGRESS", true);
    let g_inner = gauge_block.inner(rows[0]);
    frame.render_widget(gauge_block, rows[0]);
    let ratio = app.install_progress.clamp(0.0, 1.0);
    let label = format!("{:.0}%  //  {}", ratio * 100.0, app.install_stage);
    let gauge = Gauge::default()
        .gauge_style(Style::default().fg(theme::PHOSPHOR).bg(theme::SURFACE))
        .ratio(ratio)
        .label(label);
    frame.render_widget(gauge, g_inner);
    let log_block = panel_block("LIVE LOG (ESC TO CANCEL & ROLLBACK)", false);
    let log_inner = log_block.inner(rows[1]);
    frame.render_widget(log_block, rows[1]);
    let max_lines = log_inner.height as usize;
    let start = app.install_logs.len().saturating_sub(max_lines);
    let log_lines: Vec<Line> = app.install_logs[start..]
        .iter()
        .map(|l| {
            let st = if l.contains("Rollback") || l.contains("error") || l.contains("failed") {
                theme::accent()
            } else if l.starts_with("$") {
                theme::phosphor()
            } else {
                Style::default().fg(theme::TEXT)
            };
            Line::from(Span::styled(l.clone(), st))
        })
        .collect();
    frame.render_widget(Paragraph::new(log_lines), log_inner);
}

fn draw_done(frame: &mut Frame, area: Rect, app: &App) {
    let block = panel_block(
        if app.install_done_ok {
            "NODE DEPLOYED"
        } else {
            "ROLLED BACK"
        },
        true,
    );
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let mut lines = Vec::new();
    lines.extend(art::render_emblem_lines(app.tick));
    lines.push(Line::from(""));
    if app.install_done_ok {
        lines.push(Line::from(Span::styled(
            format!("{} installation complete.", OS_NAME),
            theme::phosphor(),
        )));
        lines.push(Line::from(Span::styled(
            if app.dry_run {
                "Dry-run finished cleanly. Zero disk modifications were performed."
            } else {
                "Remove the installation medium and reboot into Limine."
            },
            Style::default().fg(theme::TEXT),
        )));
    } else if app.install_cancelled {
        lines.push(Line::from(Span::styled(
            "Installation cancelled. All staged disk changes were rolled back.",
            theme::amber(),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            format!(
                "Installation failed and rolled back: {}",
                app.install_error.as_deref().unwrap_or("unknown error")
            ),
            theme::accent(),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Press Enter or q to exit.",
        theme::dim(),
    )));
    frame.render_widget(Paragraph::new(lines).alignment(Alignment::Center), inner);
}

fn draw_keybar(frame: &mut Frame, area: Rect, app: &App) {
    let hint = match app.screen {
        Screen::Welcome => "[Enter] Start   [R] Recover Backup   [q/Esc] Quit",
        Screen::Target => "[↑/↓] Move   [Enter] Select / Run cfdisk   [r] Rescan   [Esc] Back",
        Screen::Kernel => "[↑/↓] Move   [Enter] Next   [Esc] Back",
        Screen::Gpu => "[↑/↓] Move   [Enter] Next   [Esc] Back",
        Screen::Desktop => "[↑/↓] Move   [/] Search   [Tab] Category   [Enter] Next   [Esc] Back",
        Screen::System => "[↑/↓] Field   [Enter] Edit/Next   [Space/←/→] Toggle/Adjust   [Esc] Back",
        Screen::Summary => "[Enter] Commit & Install   [Esc] Back",
        Screen::Installing => "[Esc] Cancel & Rollback All Disk Changes",
        Screen::Done => "[Enter/q] Exit",
    };
    let bar = Paragraph::new(Line::from(vec![
        Span::styled(" ❯ ", theme::accent()),
        Span::styled(hint, theme::dim()),
    ]))
    .block(
        Block::default()
            .borders(Borders::TOP)
            .border_style(theme::border(false))
            .style(theme::surface()),
    );
    frame.render_widget(bar, area);
}

fn centered_rect(percent_x: u16, height: u16, r: Rect) -> Rect {
    let popup_w = r.width * percent_x / 100;
    let x = r.x + (r.width.saturating_sub(popup_w)) / 2;
    let y = r.y + (r.height.saturating_sub(height)) / 2;
    Rect {
        x,
        y,
        width: popup_w.max(36).min(r.width),
        height: height.min(r.height),
    }
}

fn draw_modal(frame: &mut Frame, root: Rect, modal: &Modal) {
    let area = centered_rect(58, 9, root);
    frame.render_widget(Clear, area);
    let (title, body, footer, style) = match modal {
        Modal::ConfirmCancelInstall => (
            "CANCEL & ROLLBACK",
            "Abort installation and restore backed-up partition table?\nAll uncommitted mounts and partitions will be reverted.".to_string(),
            "[y] Cancel & Rollback   [n/Esc] Keep Installing",
            theme::accent(),
        ),
        Modal::ConfirmQuitRollback => (
            "EXIT INSTALLER",
            "Pending rollback backups exist. Restore original partition table before exiting?".to_string(),
            "[y] Restore & Exit   [n] Exit Without Restore   [Esc] Stay",
            theme::amber(),
        ),
        Modal::ConfirmWipe {
            disk_path,
            size_bytes,
        } => (
            "CONFIRM DISK ERASE",
            format!(
                "Erase ALL data on {} ({})?\nA partition table backup is still taken first for cancel rollback.",
                disk_path,
                format_bytes(*size_bytes)
            ),
            "[y] Proceed to Kernel   [n/Esc] Cancel",
            theme::accent(),
        ),
        Modal::ErrorBanner(msg) => (
            "ERROR",
            msg.clone(),
            "[Enter/Esc] Dismiss",
            theme::accent(),
        ),
        Modal::Notice(msg) => (
            "NOTICE",
            msg.clone(),
            "[Enter/Esc] Dismiss",
            theme::phosphor(),
        ),
    };
    let block = Block::default()
        .title(Span::styled(format!(" :: {} :: ", title), style))
        .borders(Borders::ALL)
        .border_style(style)
        .style(theme::surface());
    let text = vec![
        Line::from(""),
        Line::from(Span::styled(body, Style::default().fg(theme::TEXT_BRIGHT))),
        Line::from(""),
        Line::from(Span::styled(footer, theme::dim())),
    ];
    frame.render_widget(
        Paragraph::new(text)
            .block(block)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        area,
    );
}

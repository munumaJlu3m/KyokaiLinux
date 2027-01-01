use crate::catalog::{DESKTOPS, find_desktop, resolve_desktop_plan};
use crate::i18n::{
    UiLang, desktop_cat_label, firmware_label, gpu_hint, gpu_vendor_label, install_phase_label,
    install_step_label, network_stack_label, strings, tz_city_label, tz_region_label,
};
use crate::mirror::{format_latency};
use kyokai_installer::format_speed;
use crate::model::{GpuVendor, InstallTargetMode, KernelChoice, format_bytes};
use crate::state::{App, Modal, Screen, TargetOption};
use crate::theme;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
};

pub fn draw(frame: &mut Frame, app: &App) {
    let root = frame.area();
    frame.render_widget(Block::default().style(theme::base()), root);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(10)])
        .split(root);
    frame.render_widget(Block::default().style(theme::bar()), rows[0]);
    frame.render_widget(
        Paragraph::new("kyokai install")
            .style(theme::bar())
            .alignment(Alignment::Center),
        rows[0],
    );
    let area = rows[1];
    match app.screen {
        Screen::Language => draw_language(frame, area, app),
        Screen::Disk => draw_disk(frame, area, app),
        Screen::Kernel => draw_kernel(frame, area, app),
        Screen::LtsBackup => draw_lts_backup(frame, area, app),
        Screen::GpuVendor => draw_gpu_vendor(frame, area, app),
        Screen::Gpu => draw_gpu(frame, area, app),
        Screen::Environment => draw_env(frame, area, app),
        Screen::Hostname => draw_text_input(
            frame,
            area,
            app.screen.title(app.lang),
            &app.config.hostname,
            false,
        ),
        Screen::Username => draw_text_input(
            frame,
            area,
            app.screen.title(app.lang),
            &app.config.username,
            false,
        ),
        Screen::Password => draw_text_input(
            frame,
            area,
            app.screen.title(app.lang),
            &app.config.password,
            true,
        ),
        Screen::TimezoneRegion => draw_timezone_region(frame, area, app),
        Screen::TimezoneCity => draw_timezone_city(frame, area, app),
        Screen::Snapshots => draw_snapshots(frame, area, app),
        Screen::Network => draw_network(frame, area, app),
        Screen::Gaming => draw_gaming(frame, area, app),
        Screen::Storage => draw_storage(frame, area, app),
        Screen::Mirror => draw_mirror(frame, area, app),
        Screen::Summary => draw_summary(frame, area, app),
        Screen::Installing => draw_installing(frame, area, app),
        Screen::Done => draw_done(frame, area, app),
    }
    if let Some(modal) = &app.modal {
        draw_modal(frame, root, app.lang, modal);
    }
}

fn centered_box(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width.saturating_sub(2)).max(26);
    let h = height.min(area.height.saturating_sub(2)).max(6);
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    Rect {
        x,
        y,
        width: w,
        height: h,
    }
}

fn draw_shell(frame: &mut Frame, rect: Rect, title: &str) -> Rect {
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_style(theme::border())
        .style(theme::base());
    let inner = outer.inner(rect);
    frame.render_widget(outer, rect);
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);
    frame.render_widget(
        Paragraph::new(title)
            .style(theme::title())
            .alignment(Alignment::Center),
        parts[0],
    );
    let sep = "─".repeat(parts[1].width as usize);
    frame.render_widget(Paragraph::new(sep).style(theme::border()), parts[1]);
    Rect {
        x: parts[2].x + 1,
        y: parts[2].y,
        width: parts[2].width.saturating_sub(2),
        height: parts[2].height,
    }
}

fn draw_language(frame: &mut Frame, area: Rect, app: &App) {
    let rect = centered_box(area, 34, 9);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    let items: Vec<ListItem> = UiLang::ALL
        .iter()
        .map(|l| ListItem::new(format!(" {}", l.display_name())))
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.lang_cursor));
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        body,
        &mut state,
    );
}

fn draw_disk(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let rows = app.target_options.len().max(2) as u16;
    let extra = if !app.probe.windows_hosts.is_empty() { 2 } else { 0 };
    let rect = centered_box(area, 72, rows + 6 + extra);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(2), Constraint::Length(extra)])
        .split(body);
    let items: Vec<ListItem> = if app.target_options.is_empty() {
        vec![ListItem::new(format!(" {}", s.no_drives))]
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
                    if windows_esp.is_some() {
                        ListItem::new(format!(
                            " {} — {} ({})",
                            s.disk_alongside_win,
                            disk.path,
                            format_bytes(*size_bytes)
                        ))
                    } else {
                        ListItem::new(format!(
                            " {} — {} ({})",
                            s.disk_free,
                            disk.path,
                            format_bytes(*size_bytes)
                        ))
                    }
                }
                TargetOption::UseCustomPartition {
                    root_partition,
                    part_size_bytes,
                    part_fstype,
                    part_label,
                    format_efi,
                    ..
                } => {
                    let mut meta = vec![format_bytes(*part_size_bytes)];
                    if !part_fstype.is_empty() {
                        meta.push(part_fstype.clone());
                    }
                    if !part_label.is_empty() {
                        meta.push(part_label.clone());
                    }
                    if *format_efi {
                        meta.push("format ESP".to_string());
                    }
                    ListItem::new(format!(
                        " {} — {} ({})",
                        s.disk_partition,
                        root_partition,
                        meta.join(", ")
                    ))
                }
                TargetOption::LaunchCfdisk { disk } => ListItem::new(format!(
                    " {} — {} ({})",
                    s.disk_cfdisk,
                    disk.path,
                    format_bytes(disk.size_bytes)
                )),
                TargetOption::WipeEntireDisk { disk } => ListItem::new(format!(
                    " {} — {} ({})",
                    s.disk_erase,
                    disk.path,
                    format_bytes(disk.size_bytes)
                )),
            })
            .collect()
    };
    let mut state = ListState::default();
    if !app.target_options.is_empty() {
        state.select(Some(app.target_cursor));
    }
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        parts[0],
        &mut state,
    );
    if extra > 0 {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(format!(" {}", s.disk_win_note), theme::muted())),
            ]),
            parts[1],
        );
    }
}

fn draw_kernel(frame: &mut Frame, area: Rect, app: &App) {
    let rect = centered_box(area, 40, 9);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    let items: Vec<ListItem> = KernelChoice::ALL
        .iter()
        .map(|k| ListItem::new(format!(" {}", k.label())))
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.kernel_cursor));
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        body,
        &mut state,
    );
}

fn draw_gpu_vendor(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let suggested_vendor = crate::probe::suggest_gpu_choice(&app.probe.gpus).vendor();
    let extra = if !app.probe.gpus.is_empty() { 2 } else { 0 };
    let rect = centered_box(area, 56, 12 + extra);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(extra)])
        .split(body);
    let items: Vec<ListItem> = GpuVendor::ALL
        .iter()
        .map(|v| {
            let tag = if *v == suggested_vendor { s.auto_tag } else { "" };
            ListItem::new(format!(" {}{}", gpu_vendor_label(app.lang, *v), tag))
        })
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.gpu_vendor_cursor.min(items.len() - 1)));
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        parts[0],
        &mut state,
    );
    if extra > 0 {
        let detected = app
            .probe
            .gpus
            .iter()
            .map(|g| g.vendor.as_str())
            .collect::<Vec<_>>()
            .join(" + ");
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(""),
                Line::from(Span::styled(
                    format!(" {}: {}", s.gpu_detected, detected),
                    theme::muted(),
                )),
            ]),
            parts[1],
        );
    }
}

fn draw_gpu(frame: &mut Frame, area: Rect, app: &App) {
    let suggested = crate::probe::suggest_gpu_choice(&app.probe.gpus);
    let choices = app.selected_gpu_vendor.choices();
    let title = format!(
        "{} — {}",
        app.screen.title(app.lang),
        gpu_vendor_label(app.lang, app.selected_gpu_vendor)
    );
    let list_h = (choices.len() as u16).max(2);
    let rect = centered_box(area, 62, list_h + 8);
    let body = draw_shell(frame, rect, &title);
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(2), Constraint::Length(3)])
        .split(body);
    let s = strings(app.lang);
    let items: Vec<ListItem> = choices
        .iter()
        .map(|g| {
            let tag = if *g == suggested { s.auto_tag } else { "" };
            ListItem::new(format!(" {}{}", g.label(), tag))
        })
        .collect();
    let selected_idx = app.gpu_cursor.min(choices.len() - 1);
    let mut state = ListState::default();
    state.select(Some(selected_idx));
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        parts[0],
        &mut state,
    );
    let hint = gpu_hint(app.lang, choices[selected_idx]);
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(format!(" {}", hint), theme::muted())),
        ])
        .wrap(Wrap { trim: true }),
        parts[1],
    );
}

fn draw_env(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let rect = centered_box(area, 60, 18);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(3)])
        .split(body);
    let head = format!(
        " {}: {}  (+base ~2 GiB)",
        s.env_selected,
        app.selected_envs.len()
    );
    frame.render_widget(Paragraph::new(head).style(theme::muted()), parts[0]);
    let items: Vec<ListItem> = DESKTOPS
        .iter()
        .map(|d| {
            let checked = app.selected_envs.iter().any(|x| x == d.id);
            let mark = if checked { "[x]" } else { "[ ]" };
            ListItem::new(format!(
                " {} {:<16} {:<8} ~{} MiB",
                mark,
                d.name,
                desktop_cat_label(app.lang, d.category),
                d.approx_mb
            ))
        })
        .collect();
    let mut state = ListState::default();
    if !items.is_empty() {
        state.select(Some(app.env_cursor.min(items.len() - 1)));
    }
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        parts[1],
        &mut state,
    );
}

fn draw_text_input(frame: &mut Frame, area: Rect, title: &str, value: &str, masked: bool) {
    let rect = centered_box(area, 44, 7);
    let body = draw_shell(frame, rect, title);
    let shown = if masked {
        format!("{}_", "*".repeat(value.chars().count()))
    } else {
        format!("{}_", value)
    };
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(shown, theme::title())),
    ];
    frame.render_widget(
        Paragraph::new(lines).alignment(Alignment::Center),
        body,
    );
}

fn draw_timezone_region(frame: &mut Frame, area: Rect, app: &App) {
    let regions = app.timezone_regions();
    let rect = centered_box(area, 40, (regions.len() as u16).clamp(7, 15) + 4);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    let items: Vec<ListItem> = regions
        .iter()
        .map(|r| ListItem::new(format!(" {}", tz_region_label(app.lang, r))))
        .collect();
    let mut state = ListState::default();
    if !items.is_empty() {
        state.select(Some(app.tz_region_cursor.min(items.len() - 1)));
    }
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        body,
        &mut state,
    );
}

fn draw_timezone_city(frame: &mut Frame, area: Rect, app: &App) {
    let cities = app.timezone_cities(&app.selected_tz_region);
    let title = format!(
        "{} — {}",
        app.screen.title(app.lang),
        tz_region_label(app.lang, &app.selected_tz_region)
    );
    let rect = centered_box(area, 46, 18);
    let body = draw_shell(frame, rect, &title);
    let items: Vec<ListItem> = cities
        .iter()
        .map(|c| ListItem::new(format!(" {}", tz_city_label(app.lang, c))))
        .collect();
    let mut state = ListState::default();
    if !items.is_empty() {
        state.select(Some(app.tz_city_cursor.min(items.len() - 1)));
    }
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        body,
        &mut state,
    );
}

fn draw_two_choice(frame: &mut Frame, area: Rect, title: &str, a: &str, b: &str, cursor: usize, width: u16) {
    let rect = centered_box(area, width, 7);
    let body = draw_shell(frame, rect, title);
    let items = vec![
        ListItem::new(format!(" {}", a)),
        ListItem::new(format!(" {}", b)),
    ];
    let mut state = ListState::default();
    state.select(Some(cursor.min(1)));
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        body,
        &mut state,
    );
}

fn draw_lts_backup(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    draw_two_choice(
        frame,
        area,
        app.screen.title(app.lang),
        s.lts_on,
        s.lts_off,
        app.lts_backup_cursor,
        48,
    );
}

fn draw_snapshots(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    draw_two_choice(frame, area, app.screen.title(app.lang), s.snap_on, s.snap_off, app.snap_cursor, 46);
}

fn draw_network(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    draw_two_choice(frame, area, app.screen.title(app.lang), s.net_nm, s.net_iwd, app.net_cursor, 48);
}

fn draw_gaming(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    draw_two_choice(frame, area, app.screen.title(app.lang), s.gaming_off, s.gaming_on, app.gaming_cursor, 48);
}

fn draw_storage(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    draw_two_choice(frame, area, app.screen.title(app.lang), s.storage_off, s.storage_on, app.storage_cursor, 58);
}

fn short_mirror_host(url: &str) -> String {
    let no_proto = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    no_proto.split('/').next().unwrap_or(no_proto).to_string()
}

fn draw_mirror(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let mut items = vec![ListItem::new(format!(" {}", s.mirror_auto))];
    if app.mirror_probing {
        items.push(ListItem::new(format!(" {}", s.probing_mirrors)));
    }
    for m in &app.mirror_options {
        items.push(ListItem::new(format!(
            " {} ({})",
            short_mirror_host(&m.url),
            format_latency(m.latency_ms)
        )));
    }
    let rect = centered_box(area, 52, (items.len() as u16) + 5);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    let mut state = ListState::default();
    state.select(Some(app.mirror_cursor.min(items.len() - 1)));
    frame.render_stateful_widget(
        List::new(items)
            .style(theme::base())
            .highlight_style(theme::selected()),
        body,
        &mut state,
    );
}

fn disk_summary_value(lang: UiLang, target: Option<&InstallTargetMode>) -> String {
    let s = strings(lang);
    match target {
        Some(InstallTargetMode::UseFreeSpace {
            disk_path,
            size_bytes,
            windows_esp,
            ..
        }) => {
            if windows_esp.is_some() {
                format!("{} ({}, {})", disk_path, format_bytes(*size_bytes), s.disk_sum_alongside)
            } else {
                format!("{} ({} {})", disk_path, format_bytes(*size_bytes), s.disk_sum_free)
            }
        }
        Some(InstallTargetMode::WipeEntireDisk {
            disk_path,
            size_bytes,
        }) => format!("{} ({} {})", disk_path, s.disk_sum_erase, format_bytes(*size_bytes)),
        Some(InstallTargetMode::CustomPartitioned { root_partition, .. }) => root_partition.clone(),
        None => "-".to_string(),
    }
}

fn draw_summary(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let env_names: Vec<&str> = app
        .config
        .desktop_ids
        .iter()
        .map(|id| find_desktop(id).name)
        .collect();
    let plan = resolve_desktop_plan(&app.config.desktop_ids);
    let shared_summary = if app.config.desktop_ids.iter().any(|id| id != "minimal-tty") {
        let mut items: Vec<String> = Vec::new();
        if plan.wayland_launcher.is_some() {
            items.push(plan.wayland_terminal.to_string());
        } else {
            items.push(plan.terminal.to_string());
        }
        if plan.x11_launcher.is_some() && !items.iter().any(|x| x == plan.x11_terminal) {
            items.push(plan.x11_terminal.to_string());
        }
        if !plan.file_manager.is_empty() && !items.iter().any(|x| x == plan.file_manager) {
            items.push(plan.file_manager.to_string());
        }
        if let Some(wl) = plan.wayland_launcher {
            items.push(wl.to_string());
        }
        if let Some(xl) = plan.x11_launcher {
            items.push(xl.to_string());
        }
        if plan.needs_shared_keyring {
            items.push("gnome-keyring".to_string());
        }
        items.join(", ")
    } else {
        "-".to_string()
    };
    let mirror_txt = match (
        &app.config.selected_mirror_url,
        app.config.selected_mirror_latency_ms,
    ) {
        (Some(url), Some(ms)) => format!("{} ({})", short_mirror_host(url), format_latency(ms)),
        (Some(url), None) => short_mirror_host(url),
        _ => s.mirror_auto.to_string(),
    };
    let rows = vec![
        (s.lbl_disk, disk_summary_value(app.lang, app.config.target.as_ref())),
        (s.lbl_boot, format!("Limine ({})", firmware_label(app.lang, app.config.firmware))),
        (s.lbl_fs, "Btrfs (zstd:3)".to_string()),
        (s.lbl_kernel, app.config.kernel.label().to_string()),
        (
            s.lbl_lts_backup,
            if app.config.install_lts_backup {
                s.on.to_string()
            } else {
                s.off.to_string()
            },
        ),
        (s.lbl_gpu, app.config.gpu.label().to_string()),
        (s.lbl_env, env_names.join(", ")),
        (s.lbl_shared, shared_summary),
        (s.lbl_mirror, mirror_txt),
        (s.lbl_host, app.config.hostname.clone()),
        (s.lbl_user, app.config.username.clone()),
        (s.lbl_pass, "*".repeat(app.config.password.chars().count().min(12))),
        (s.lbl_tz, app.config.timezone.clone()),
        (
            s.lbl_snap,
            if app.config.enable_snapper {
                s.on.to_string()
            } else {
                s.off.to_string()
            },
        ),
        (s.lbl_net, network_stack_label(app.lang, app.config.network_stack).to_string()),
        (
            s.lbl_gaming,
            if app.config.gaming_preset {
                s.on.to_string()
            } else {
                s.off.to_string()
            },
        ),
        (
            s.lbl_storage,
            if app.config.enable_storage {
                s.on.to_string()
            } else {
                s.off.to_string()
            },
        ),
    ];
    let rect = centered_box(area, 68, (rows.len() as u16) + 7);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    let gap = if body.height >= 20 { 1 } else { 0 };
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(4),
            Constraint::Length(gap),
            Constraint::Length(2),
        ])
        .split(body);
    let lines: Vec<Line> = rows
        .into_iter()
        .map(|(k, v)| {
            Line::from(vec![
                Span::styled(format!("{:<18}", k), theme::muted()),
                Span::styled(v, theme::base()),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), parts[0]);
    let btns = vec![
        ListItem::new(format!(" {}", s.btn_install)),
        ListItem::new(format!(" {}", s.btn_back)),
    ];
    let mut state = ListState::default();
    state.select(Some(app.summary_cursor));
    frame.render_stateful_widget(
        List::new(btns)
            .style(theme::base())
            .highlight_style(theme::selected()),
        parts[2],
        &mut state,
    );
}

fn draw_installing(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let rect = centered_box(area, 68, 16);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(5),
            Constraint::Length(1),
            Constraint::Min(3),
        ])
        .split(body);
    let ratio = app.install_progress.clamp(0.0, 1.0);
    let pct_str = format!("{:>3.0}%", ratio * 100.0);
    let bar_w = parts[0].width.saturating_sub(6) as usize;
    let filled = ((ratio * bar_w as f64).round() as usize).min(bar_w);
    let empty = bar_w.saturating_sub(filled);
    let bar_line = Line::from(vec![
        Span::styled(pct_str, theme::title()),
        Span::raw("  "),
        Span::styled(" ".repeat(filled), theme::bar()),
        Span::styled("░".repeat(empty), theme::dim()),
    ]);
    frame.render_widget(Paragraph::new(bar_line), parts[0]);
    let st = &app.install_stats;
    let phase_raw = if st.phase.is_empty() {
        app.install_stage.as_str()
    } else {
        st.phase.as_str()
    };
    let phase_txt = install_phase_label(app.lang, phase_raw);
    let pkg_txt = if st.total_pkgs > 0 {
        let done = if st.installed_pkgs > 0 {
            st.installed_pkgs
        } else {
            st.downloaded_pkgs
        };
        format!(
            "{} / {}  ({} {} / {} {})",
            done, st.total_pkgs, s.inst_dl, st.downloaded_pkgs, s.inst_inst, st.installed_pkgs
        )
    } else if st.installed_pkgs > 0 || st.downloaded_pkgs > 0 {
        format!(
            "{} {} / {} {}",
            s.inst_dl, st.downloaded_pkgs, s.inst_inst, st.installed_pkgs
        )
    } else {
        "-".to_string()
    };
    let speed_txt = if st.speed_bps > 0 {
        format_speed(st.speed_bps)
    } else {
        "-".to_string()
    };
    let dl_txt = if st.downloaded_bytes > 0 {
        format_bytes(st.downloaded_bytes)
    } else {
        "-".to_string()
    };
    let cur_raw = if st.current_item.is_empty() {
        String::new()
    } else {
        install_phase_label(app.lang, &st.current_item)
    };
    let cur_txt = if cur_raw.is_empty() {
        "-".to_string()
    } else {
        let max_len = parts[2].width.saturating_sub(16) as usize;
        if cur_raw.chars().count() > max_len && max_len > 3 {
            let cut: String = cur_raw.chars().take(max_len - 3).collect();
            format!("{}...", cut)
        } else {
            cur_raw
        }
    };
    let metric_lines = vec![
        Line::from(vec![
            Span::styled(format!("{:<14}", s.inst_phase), theme::muted()),
            Span::styled(phase_txt, theme::base()),
        ]),
        Line::from(vec![
            Span::styled(format!("{:<14}", s.inst_packages), theme::muted()),
            Span::styled(pkg_txt, theme::base()),
        ]),
        Line::from(vec![
            Span::styled(format!("{:<14}", s.inst_speed), theme::muted()),
            Span::styled(speed_txt, theme::base()),
        ]),
        Line::from(vec![
            Span::styled(format!("{:<14}", s.inst_downloaded), theme::muted()),
            Span::styled(dl_txt, theme::base()),
        ]),
        Line::from(vec![
            Span::styled(format!("{:<14}", s.inst_current), theme::muted()),
            Span::styled(cur_txt, theme::title()),
        ]),
    ];
    frame.render_widget(Paragraph::new(metric_lines), parts[2]);
    let sep = "─".repeat(parts[3].width as usize);
    frame.render_widget(Paragraph::new(sep).style(theme::border()), parts[3]);
    let max_lines = parts[4].height as usize;
    let start = app.install_steps.len().saturating_sub(max_lines);
    let lines: Vec<Line> = app.install_steps[start..]
        .iter()
        .enumerate()
        .map(|(idx, l)| {
            let is_last = start + idx + 1 == app.install_steps.len() && !app.install_done_ok;
            let prefix = if is_last { " > " } else { " * " };
            let shown = install_step_label(app.lang, l);
            Line::from(vec![
                Span::styled(prefix, if is_last { theme::title() } else { theme::dim() }),
                Span::styled(shown, if is_last { theme::base() } else { theme::muted() }),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), parts[4]);
}

fn draw_done(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let rect = centered_box(area, 52, 10);
    let body = draw_shell(frame, rect, app.screen.title(app.lang));
    if app.install_done_ok {
        let parts = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(3), Constraint::Length(2)])
            .split(body);
        let lines = vec![
            Line::from(""),
            Line::from(Span::styled(s.done_ok, theme::title())),
            Line::from(Span::styled(
                if app.dry_run { s.done_dry } else { s.done_reboot },
                theme::muted(),
            )),
        ];
        frame.render_widget(
            Paragraph::new(lines)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
            parts[0],
        );
        let btns = vec![
            ListItem::new(format!(" {}", if app.dry_run { s.btn_exit } else { s.btn_reboot })),
            ListItem::new(format!(" {}", s.btn_shell)),
        ];
        let mut state = ListState::default();
        state.select(Some(app.done_cursor.min(1)));
        frame.render_stateful_widget(
            List::new(btns)
                .style(theme::base())
                .highlight_style(theme::selected()),
            parts[1],
            &mut state,
        );
    } else {
        let mut lines = vec![Line::from("")];
        if app.install_cancelled {
            lines.push(Line::from(Span::styled(s.done_cancelled, theme::title())));
        } else {
            lines.push(Line::from(Span::styled(
                format!(
                    "{} {}",
                    s.done_failed,
                    app.install_error.as_deref().unwrap_or("unknown")
                ),
                theme::title(),
            )));
        }
        frame.render_widget(
            Paragraph::new(lines)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
            body,
        );
    }
}

fn draw_modal(frame: &mut Frame, root: Rect, lang: UiLang, modal: &Modal) {
    let s = strings(lang);
    let is_fmt = matches!(modal, Modal::ConfirmFormatPartition { .. });
    let rect = centered_box(root, if is_fmt { 60 } else { 50 }, if is_fmt { 10 } else { 8 });
    frame.render_widget(Clear, rect);
    let (title, body, foot) = match modal {
        Modal::ConfirmCancelInstall => (s.modal_cancel_title, s.modal_cancel_body.to_string(), s.yes_no),
        Modal::ConfirmQuitRollback => (s.modal_quit_title, s.modal_quit_body.to_string(), s.yes_no),
        Modal::ConfirmWipe { disk_path, size_bytes } => (
            s.modal_wipe_title,
            format!("{} ({} {})", s.modal_wipe_body, disk_path, format_bytes(*size_bytes)),
            s.yes_no,
        ),
        Modal::ConfirmFormatPartition {
            root_partition,
            size_bytes,
            fstype,
            label,
            efi_to_format,
        } => {
            let mut details = vec![format_bytes(*size_bytes)];
            if !fstype.is_empty() {
                details.push(fstype.clone());
            }
            if !label.is_empty() {
                details.push(label.clone());
            }
            let mut text = format!(
                "{} ({}: {})",
                s.modal_format_body,
                root_partition,
                details.join(", ")
            );
            if let Some(esp) = efi_to_format {
                text.push_str(&format!("\n{} {}", s.modal_format_esp_note, esp));
            }
            (s.modal_format_title, text, s.yes_no)
        }
        Modal::ErrorBanner(msg) => (s.modal_error_title, msg.clone(), "Enter"),
        Modal::Notice(msg) => (s.modal_notice_title, msg.clone(), "Enter"),
    };
    let inner = draw_shell(frame, rect, title);
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(body, theme::base())),
        Line::from(""),
        Line::from(Span::styled(foot, theme::muted())),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        inner,
    );
}

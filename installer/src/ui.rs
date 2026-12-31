use crate::catalog::DESKTOPS;
use crate::i18n::{UiLang, strings};
use crate::model::{GpuChoice, KernelChoice, format_bytes};
use crate::state::{App, Modal, Screen, TargetOption};
use crate::theme;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Clear, Gauge, List, ListItem, ListState, Paragraph, Wrap,
};

pub fn draw(frame: &mut Frame, app: &App) {
    let root = frame.area();
    frame.render_widget(Block::default().style(theme::base()), root);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(10),
            Constraint::Length(1),
        ])
        .split(root);
    draw_topbar(frame, rows[0], app);
    let area = rows[1];
    match app.screen {
        Screen::Language => draw_language(frame, area, app),
        Screen::Disk => draw_disk(frame, area, app),
        Screen::Kernel => draw_kernel(frame, area, app),
        Screen::Gpu => draw_gpu(frame, area, app),
        Screen::Desktop => draw_desktop(frame, area, app),
        Screen::Account => draw_account(frame, area, app),
        Screen::Confirm => draw_confirm(frame, area, app),
        Screen::Installing => draw_installing(frame, area, app),
        Screen::Done => draw_done(frame, area, app),
    }
    draw_bottombar(frame, rows[2], app);
    if let Some(modal) = &app.modal {
        draw_modal(frame, root, app.lang, modal);
    }
}

fn draw_topbar(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let left = if app.dry_run {
        format!(" {} [DRY-RUN]", s.bar_title)
    } else {
        format!(" {}", s.bar_title)
    };
    let right = format!("{} ", app.screen.title(app.lang));
    let bar = Block::default().style(theme::bar());
    frame.render_widget(bar, area);
    frame.render_widget(
        Paragraph::new(left).style(theme::bar()).alignment(Alignment::Left),
        area,
    );
    frame.render_widget(
        Paragraph::new(right).style(theme::bar()).alignment(Alignment::Right),
        area,
    );
}

fn draw_bottombar(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let hint = match app.screen {
        Screen::Language => s.hint_lang,
        Screen::Disk => s.hint_disk,
        Screen::Kernel | Screen::Gpu => s.hint_list,
        Screen::Desktop => s.hint_desktop,
        Screen::Account => s.hint_account,
        Screen::Confirm => s.hint_confirm,
        Screen::Installing => s.hint_install,
        Screen::Done => s.hint_done,
    };
    frame.render_widget(
        Paragraph::new(format!(" {}", hint)).style(theme::muted()),
        area,
    );
}

fn centered_box(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width.saturating_sub(2)).max(24);
    let h = height.min(area.height.saturating_sub(2)).max(7);
    let x = area.x + (area.width.saturating_sub(w)) / 2;
    let y = area.y + (area.height.saturating_sub(h)) / 2;
    Rect {
        x,
        y,
        width: w,
        height: h,
    }
}

fn draw_dialog_shell(frame: &mut Frame, rect: Rect, title: &str) -> Rect {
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
    let rect = centered_box(area, 36, 9);
    let body = draw_dialog_shell(frame, rect, app.screen.title(app.lang));
    let items: Vec<ListItem> = UiLang::ALL
        .iter()
        .map(|l| ListItem::new(format!(" {}", l.display_name())))
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.lang_cursor));
    let list = List::new(items)
        .style(theme::base())
        .highlight_style(theme::selected());
    frame.render_stateful_widget(list, body, &mut state);
}

fn draw_disk(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let row_count = app.target_options.len().max(2) as u16;
    let extra = if !app.probe.windows_hosts.is_empty() { 2 } else { 0 };
    let rect = centered_box(area, 64, row_count + 6 + extra);
    let body = draw_dialog_shell(frame, rect, app.screen.title(app.lang));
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
                    let tag = if windows_esp.is_some() {
                        s.dualboot_tag
                    } else {
                        s.free_space_tag
                    };
                    ListItem::new(format!(" {} {} ({})", tag, disk.path, format_bytes(*size_bytes)))
                }
                TargetOption::UseCustomPartition { root_partition, .. } => {
                    ListItem::new(format!(" {} {}", s.part_tag, root_partition))
                }
                TargetOption::LaunchCfdisk { disk } => {
                    ListItem::new(format!(" {} {} ({})", s.cfdisk_tag, disk.path, format_bytes(disk.size_bytes)))
                }
                TargetOption::WipeEntireDisk { disk } => {
                    ListItem::new(format!(" {} {} ({})", s.erase_tag, disk.path, format_bytes(disk.size_bytes)))
                }
            })
            .collect()
    };
    let mut state = ListState::default();
    if !app.target_options.is_empty() {
        state.select(Some(app.target_cursor));
    }
    let list = List::new(items)
        .style(theme::base())
        .highlight_style(theme::selected());
    frame.render_stateful_widget(list, parts[0], &mut state);
    if extra > 0 {
        let note = Line::from(vec![
            Span::styled(" ", theme::base()),
            Span::styled(s.win_found, theme::muted()),
        ]);
        frame.render_widget(Paragraph::new(vec![Line::from(""), note]), parts[1]);
    }
}

fn draw_kernel(frame: &mut Frame, area: Rect, app: &App) {
    let rect = centered_box(area, 48, 8);
    let body = draw_dialog_shell(frame, rect, app.screen.title(app.lang));
    let items: Vec<ListItem> = KernelChoice::ALL
        .iter()
        .map(|k| ListItem::new(format!(" {}", k.label())))
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.kernel_cursor));
    let list = List::new(items)
        .style(theme::base())
        .highlight_style(theme::selected());
    frame.render_stateful_widget(list, body, &mut state);
}

fn draw_gpu(frame: &mut Frame, area: Rect, app: &App) {
    let suggested = crate::probe::suggest_gpu_choice(&app.probe.gpus);
    let rect = centered_box(area, 56, 16);
    let body = draw_dialog_shell(frame, rect, app.screen.title(app.lang));
    let items: Vec<ListItem> = GpuChoice::ALL
        .iter()
        .map(|g| {
            let tag = if *g == suggested { " [AUTO]" } else { "" };
            ListItem::new(format!(" {}{}", g.label(), tag))
        })
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.gpu_cursor));
    let list = List::new(items)
        .style(theme::base())
        .highlight_style(theme::selected());
    frame.render_stateful_widget(list, body, &mut state);
}

fn draw_desktop(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let rect = centered_box(area, 58, 18);
    let body = draw_dialog_shell(frame, rect, app.screen.title(app.lang));
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(3)])
        .split(body);
    let cat = match app.desktop_category_filter {
        None => s.category_all,
        Some(c) => c.label(),
    };
    let filter_text = if app.desktop_filter.is_empty() && !app.editing_filter {
        format!(" {}: -   [{}]", s.filter_label, cat)
    } else {
        format!(
            " {}: {}{}   [{}]",
            s.filter_label,
            app.desktop_filter,
            if app.editing_filter { "_" } else { "" },
            cat
        )
    };
    frame.render_widget(Paragraph::new(filter_text).style(theme::muted()), parts[0]);
    let indices = app.filtered_desktop_indices();
    let items: Vec<ListItem> = indices
        .iter()
        .map(|&idx| {
            let d = &DESKTOPS[idx];
            ListItem::new(format!(
                " {:<18} {:<11} ~{} MiB",
                d.name,
                d.category.label(),
                d.approx_mb
            ))
        })
        .collect();
    let mut state = ListState::default();
    if !indices.is_empty() {
        state.select(Some(app.desktop_cursor.min(indices.len() - 1)));
    }
    let list = List::new(items)
        .style(theme::base())
        .highlight_style(theme::selected());
    frame.render_stateful_widget(list, parts[1], &mut state);
}

fn draw_account(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let rect = centered_box(area, 62, 12);
    let body = draw_dialog_shell(frame, rect, app.screen.title(app.lang));
    let masked = if app.config.password.is_empty() {
        "(min 4)".to_string()
    } else {
        "*".repeat(app.config.password.len())
    };
    let rows = [
        format!(" {:<32} {}", s.hostname, app.config.hostname),
        format!(" {:<32} {}", s.username, app.config.username),
        format!(" {:<32} {}", s.password, masked),
        format!(" {:<32} {}", s.timezone, app.config.timezone),
        format!(
            " {:<32} {}",
            s.snapper,
            if app.config.enable_snapper { s.on } else { s.off }
        ),
        format!(" {:<32} {}", s.limine_timeout, app.config.limine_timeout),
        format!(" {}", s.continue_row),
    ];
    let items: Vec<ListItem> = rows
        .iter()
        .enumerate()
        .map(|(i, text)| {
            let suffix = if app.editing_text && app.system_cursor == i {
                "_"
            } else {
                ""
            };
            ListItem::new(format!("{}{}", text, suffix))
        })
        .collect();
    let mut state = ListState::default();
    state.select(Some(app.system_cursor));
    let list = List::new(items)
        .style(theme::base())
        .highlight_style(theme::selected());
    frame.render_stateful_widget(list, body, &mut state);
}

fn draw_confirm(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let box_w = 78.min(area.width.saturating_sub(2));
    let inner_w = box_w.saturating_sub(4).max(20) as usize;
    let mut wrapped_rows: u16 = 0;
    for step in &app.plan_cache {
        let tag = if step.destructive {
            s.destructive_tag
        } else {
            s.safe_tag
        };
        let line_len = tag.chars().count() + 1 + step.detail.chars().count();
        wrapped_rows += line_len.div_ceil(inner_w).max(1) as u16;
    }
    let rect = centered_box(area, box_w, wrapped_rows + 8);
    let body = draw_dialog_shell(frame, rect, app.screen.title(app.lang));
    let mut lines = Vec::new();
    for step in &app.plan_cache {
        let tag = if step.destructive {
            s.destructive_tag
        } else {
            s.safe_tag
        };
        lines.push(Line::from(vec![
            Span::styled(format!("{} ", tag), theme::title()),
            Span::styled(step.detail.clone(), theme::base()),
        ]));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(s.mirror_hint, theme::muted())));
    lines.push(Line::from(Span::styled(
        s.press_enter_install,
        theme::title(),
    )));
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), body);
}

fn draw_installing(frame: &mut Frame, area: Rect, app: &App) {
    let rect = centered_box(area, 68, 14);
    let body = draw_dialog_shell(frame, rect, app.screen.title(app.lang));
    let parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(3),
        ])
        .split(body);
    let ratio = app.install_progress.clamp(0.0, 1.0);
    let gauge = Gauge::default()
        .gauge_style(theme::bar())
        .style(theme::dim())
        .ratio(ratio)
        .label(format!("{:.0}% {}", ratio * 100.0, app.install_stage));
    frame.render_widget(gauge, parts[0]);
    let max_lines = parts[2].height as usize;
    let start = app.install_logs.len().saturating_sub(max_lines);
    let lines: Vec<Line> = app.install_logs[start..]
        .iter()
        .map(|l| Line::from(Span::styled(l.clone(), theme::muted())))
        .collect();
    frame.render_widget(Paragraph::new(lines), parts[2]);
}

fn draw_done(frame: &mut Frame, area: Rect, app: &App) {
    let s = strings(app.lang);
    let rect = centered_box(area, 56, 9);
    let body = draw_dialog_shell(frame, rect, app.screen.title(app.lang));
    let mut lines = vec![Line::from("")];
    if app.install_done_ok {
        lines.push(Line::from(Span::styled(s.done_ok, theme::title())));
        lines.push(Line::from(Span::styled(
            if app.dry_run { s.done_dry } else { s.done_reboot },
            theme::muted(),
        )));
    } else if app.install_cancelled {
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

fn draw_modal(frame: &mut Frame, root: Rect, lang: UiLang, modal: &Modal) {
    let s = strings(lang);
    let rect = centered_box(root, 56, 9);
    frame.render_widget(Clear, rect);
    let (title, body, keys) = match modal {
        Modal::ConfirmCancelInstall => (s.modal_cancel_title, s.modal_cancel_body.to_string(), s.modal_cancel_keys),
        Modal::ConfirmQuitRollback => (s.modal_quit_title, s.modal_quit_body.to_string(), s.modal_quit_keys),
        Modal::ConfirmWipe { disk_path, size_bytes } => (
            s.modal_wipe_title,
            format!("{} ({} {})", s.modal_wipe_body, disk_path, format_bytes(*size_bytes)),
            s.modal_wipe_keys,
        ),
        Modal::ErrorBanner(msg) => (s.modal_error_title, msg.clone(), s.modal_dismiss),
        Modal::Notice(msg) => (s.modal_notice_title, msg.clone(), s.modal_dismiss),
    };
    let inner = draw_dialog_shell(frame, rect, title);
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(body, theme::base())),
        Line::from(""),
        Line::from(Span::styled(keys, theme::muted())),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        inner,
    );
}

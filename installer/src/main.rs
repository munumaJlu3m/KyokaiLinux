mod art;
mod catalog;
mod cfdisk;
mod disk;
mod install;
mod model;
mod probe;
mod state;
mod theme;
mod ui;

#[cfg(test)]
mod tests;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use std::env;
use std::io;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use crate::disk::{RollbackStack, backup_partition_table, build_plan};
use crate::install::run_install;
use crate::model::{DesktopCategory, InstallTargetMode, OS_NAME};
use crate::probe::probe_system;
use crate::state::{App, InstallMessage, Modal, Screen, SystemField};

fn apply_linux_vt_palette() {
    if env::var("TERM").as_deref() == Ok("linux") {
        use std::io::Write;
        let seq = concat!(
            "\x1b]P00a0b10",
            "\x1b]P1a83b4a",
            "\x1b]P26fa388",
            "\x1b]P3c29b59",
            "\x1b]P42e3444",
            "\x1b]P58c7a9b",
            "\x1b]P67e8ca8",
            "\x1b]P7cfd6e6",
            "\x1b]P8687086",
            "\x1b]P9d25262",
            "\x1b]PA85bfa1",
            "\x1b]PBd9b372",
            "\x1b]PC4a526a",
            "\x1b]PDa594b5",
            "\x1b]PE9aa9c4",
            "\x1b]PFe8ecf5"
        );
        let mut out = io::stdout();
        let _ = out.write_all(seq.as_bytes());
        let _ = out.flush();
    }
}

fn restore_terminal() {
    if env::var("TERM").as_deref() == Ok("linux") {
        use std::io::Write;
        let mut out = io::stdout();
        let _ = out.write_all(b"\x1b]R");
        let _ = out.flush();
    }
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen);
}

fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        if let Some(mut stack) = RollbackStack::load_from_disk() {
            let mut sink = |msg: String| {
                eprintln!("{}", msg);
            };
            let _ = stack.rollback_all(false, &mut sink);
        }
        default_hook(info);
    }));
}

fn cycle_category(current: Option<DesktopCategory>) -> Option<DesktopCategory> {
    match current {
        None => Some(DesktopCategory::Minimal),
        Some(DesktopCategory::Minimal) => Some(DesktopCategory::DesktopEnvironment),
        Some(DesktopCategory::DesktopEnvironment) => Some(DesktopCategory::WaylandCompositor),
        Some(DesktopCategory::WaylandCompositor) => Some(DesktopCategory::X11WindowManager),
        Some(DesktopCategory::X11WindowManager) => None,
    }
}

fn adjust_timezone(app: &mut App, forward: bool) {
    if app.probe.timezones.is_empty() {
        return;
    }
    let len = app.probe.timezones.len();
    if forward {
        app.tz_cursor = (app.tz_cursor + 1) % len;
    } else {
        app.tz_cursor = if app.tz_cursor == 0 {
            len - 1
        } else {
            app.tz_cursor - 1
        };
    }
    app.config.timezone = app.probe.timezones[app.tz_cursor].clone();
}

fn handle_modal_key(app: &mut App, code: KeyCode) {
    let Some(modal) = app.modal.clone() else {
        return;
    };
    match modal {
        Modal::ConfirmCancelInstall => match code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                app.modal = None;
                app.request_cancel_install();
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                app.modal = None;
            }
            _ => {}
        },
        Modal::ConfirmQuitRollback => match code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                let mut logs = Vec::new();
                let mut sink = |msg: String| logs.push(msg);
                app.rollback.rollback_all(app.dry_run, &mut sink);
                app.modal = None;
                app.should_quit = true;
            }
            KeyCode::Char('n') | KeyCode::Char('N') => {
                app.modal = None;
                app.should_quit = true;
            }
            KeyCode::Esc => {
                app.modal = None;
            }
            _ => {}
        },
        Modal::ConfirmWipe { .. } => match code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                app.modal = None;
                app.refresh_plan();
                app.screen = Screen::Kernel;
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                app.modal = None;
            }
            _ => {}
        },
        Modal::ErrorBanner(_) | Modal::Notice(_) => match code {
            KeyCode::Enter | KeyCode::Esc => {
                app.modal = None;
            }
            _ => {}
        },
    }
}

fn handle_key(app: &mut App, code: KeyCode, mods: KeyModifiers) {
    if code == KeyCode::Char('c') && mods.contains(KeyModifiers::CONTROL) {
        if app.screen == Screen::Installing {
            app.modal = Some(Modal::ConfirmCancelInstall);
        } else if !app.rollback.is_empty() {
            app.modal = Some(Modal::ConfirmQuitRollback);
        } else {
            app.should_quit = true;
        }
        return;
    }
    if app.modal.is_some() {
        handle_modal_key(app, code);
        return;
    }
    if app.screen == Screen::Desktop && app.editing_filter {
        match code {
            KeyCode::Esc | KeyCode::Enter => {
                app.editing_filter = false;
            }
            KeyCode::Backspace => {
                app.desktop_filter.pop();
                app.desktop_cursor = 0;
            }
            KeyCode::Char(c) => {
                app.desktop_filter.push(c);
                app.desktop_cursor = 0;
            }
            _ => {}
        }
        return;
    }
    if app.screen == Screen::System && app.editing_text {
        let field = SystemField::ALL[app.system_cursor];
        let target = match field {
            SystemField::Hostname => &mut app.config.hostname,
            SystemField::Username => &mut app.config.username,
            SystemField::Password => &mut app.config.password,
            _ => {
                app.editing_text = false;
                return;
            }
        };
        match code {
            KeyCode::Esc | KeyCode::Enter => {
                app.editing_text = false;
            }
            KeyCode::Backspace => {
                target.pop();
            }
            KeyCode::Char(c) => {
                if target.len() < 48 {
                    target.push(c);
                }
            }
            _ => {}
        }
        return;
    }
    match code {
        KeyCode::Up | KeyCode::Char('k') => app.move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.move_down(),
        KeyCode::Esc => app.go_back(),
        KeyCode::Char('q') if app.screen == Screen::Welcome || app.screen == Screen::Done => {
            app.go_back();
        }
        KeyCode::Char('r') if app.screen == Screen::Target => {
            app.refresh_probe(probe_system());
        }
        KeyCode::Char('R') if app.screen == Screen::Welcome => {
            if let Some(mut stack) = RollbackStack::load_from_disk() {
                let mut sink = |_msg: String| {};
                let errs = stack.rollback_all(app.dry_run, &mut sink);
                app.recovered_notice = None;
                app.modal = Some(Modal::Notice(if errs.is_empty() {
                    "Recovered previous backup and rolled back cleanly.".to_string()
                } else {
                    format!("Recovery finished with warnings: {}", errs.join("; "))
                }));
            } else {
                app.modal = Some(Modal::Notice("No pending rollback journal found.".to_string()));
            }
        }
        KeyCode::Char('/') if app.screen == Screen::Desktop => {
            app.editing_filter = true;
        }
        KeyCode::Tab if app.screen == Screen::Desktop => {
            app.desktop_category_filter = cycle_category(app.desktop_category_filter);
            app.desktop_cursor = 0;
        }
        KeyCode::Left if app.screen == Screen::System => {
            match SystemField::ALL[app.system_cursor] {
                SystemField::Timezone => adjust_timezone(app, false),
                SystemField::Snapper => app.config.enable_snapper = !app.config.enable_snapper,
                SystemField::LimineTimeout => {
                    app.config.limine_timeout = app.config.limine_timeout.saturating_sub(1);
                }
                _ => {}
            }
        }
        KeyCode::Right if app.screen == Screen::System => {
            match SystemField::ALL[app.system_cursor] {
                SystemField::Timezone => adjust_timezone(app, true),
                SystemField::Snapper => app.config.enable_snapper = !app.config.enable_snapper,
                SystemField::LimineTimeout => {
                    app.config.limine_timeout = (app.config.limine_timeout + 1).min(30);
                }
                _ => {}
            }
        }
        KeyCode::Char(' ') if app.screen == Screen::System => {
            if SystemField::ALL[app.system_cursor] == SystemField::Snapper {
                app.config.enable_snapper = !app.config.enable_snapper;
            }
        }
        KeyCode::Enter => {
            if app.screen == Screen::System {
                match SystemField::ALL[app.system_cursor] {
                    SystemField::Hostname | SystemField::Username | SystemField::Password => {
                        app.editing_text = true;
                    }
                    SystemField::Snapper => {
                        app.config.enable_snapper = !app.config.enable_snapper;
                    }
                    SystemField::Timezone | SystemField::LimineTimeout => app.advance(),
                }
            } else {
                app.advance();
            }
        }
        _ => {}
    }
}

fn spawn_installer(app: &mut App) -> Receiver<InstallMessage> {
    let (tx, rx) = mpsc::channel();
    let cfg = app.config.clone();
    let probe = app.probe.clone();
    let dry_run = app.dry_run;
    let cancel = app.cancel_flag.clone();
    thread::spawn(move || {
        let mut rollback = RollbackStack::new();
        let tx_prog = tx.clone();
        let tx_log = tx.clone();
        let mut on_progress = |p: f64, stage: String| {
            let _ = tx_prog.send(InstallMessage::Progress(p, stage));
        };
        let mut on_log = |line: String| {
            let _ = tx_log.send(InstallMessage::Log(line));
        };
        let result = run_install(
            &cfg,
            &probe,
            dry_run,
            cancel,
            &mut rollback,
            &mut on_progress,
            &mut on_log,
        );
        if result.is_err() && !rollback.is_empty() {
            let _ = tx.send(InstallMessage::Log(
                "Rolling back all uncommitted disk changes...".to_string(),
            ));
            let tx_rb = tx.clone();
            let mut rb_log = |line: String| {
                let _ = tx_rb.send(InstallMessage::Log(line));
            };
            let errs = rollback.rollback_all(dry_run, &mut rb_log);
            if !errs.is_empty() {
                let _ = tx.send(InstallMessage::Log(format!(
                    "Rollback completed with {} warning(s)",
                    errs.len()
                )));
            } else {
                let _ = tx.send(InstallMessage::Log(
                    "Rollback completed cleanly.".to_string(),
                ));
            }
        }
        let _ = tx.send(InstallMessage::Finished(result));
    });
    rx
}

fn print_plan_cli(dry_run: bool) {
    let probe = probe_system();
    let mut cfg = crate::model::InstallConfig::default();
    cfg.firmware = probe.firmware;
    cfg.gpu = probe::suggest_gpu_choice(&probe.gpus);
    if let Some(d) = probe.disks.first() {
        cfg.target = Some(InstallTargetMode::WipeEntireDisk {
            disk_path: d.path.clone(),
            size_bytes: d.size_bytes,
        });
    }
    println!("{} — dry-run plan ({})", OS_NAME, if dry_run { "preview" } else { "probe" });
    println!("Firmware : {}", probe.firmware.label());
    println!("CPU      : {}", probe.cpu_vendor);
    println!("RAM      : {} MiB", probe.total_ram_mib);
    println!("Disks    : {}", probe.disks.len());
    println!("GPUs     : {}", probe.gpus.len());
    println!("Windows  : {}", probe.windows_hosts.len());
    for (i, step) in build_plan(&cfg).iter().enumerate() {
        println!(
            "{}. [{}] {} — {}",
            i + 1,
            if step.destructive { "DESTRUCTIVE" } else { "SAFE" },
            step.stage,
            step.detail
        );
    }
}

fn run_recover_cli() -> io::Result<()> {
    match RollbackStack::load_from_disk() {
        Some(mut stack) => {
            println!("Found {} pending rollback action(s).", stack.len());
            let mut log = |m: String| println!("{}", m);
            let errs = stack.rollback_all(false, &mut log);
            if errs.is_empty() {
                println!("Recovery complete.");
            } else {
                eprintln!("Recovery warnings: {}", errs.join("; "));
            }
        }
        None => println!("No pending rollback journal found."),
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{} installer 0.1.0", OS_NAME);
        return Ok(());
    }
    if args.iter().any(|a| a == "--plan") {
        print_plan_cli(true);
        return Ok(());
    }
    if args.iter().any(|a| a == "--recover") {
        return run_recover_cli();
    }
    let dry_run = args.iter().any(|a| a == "--dry-run");
    install_panic_hook();
    let probe = probe_system();
    let mut app = App::new(probe, dry_run);
    enable_raw_mode()?;
    apply_linux_vt_palette();
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut install_rx: Option<Receiver<InstallMessage>> = None;
    let res = (|| -> io::Result<()> {
        loop {
            app.tick = app.tick.wrapping_add(1);
            if app.start_install_requested {
                app.start_install_requested = false;
                install_rx = Some(spawn_installer(&mut app));
            }
            if let Some(rx) = &install_rx {
                while let Ok(msg) = rx.try_recv() {
                    match msg {
                        InstallMessage::Progress(p, stage) => {
                            app.install_progress = p;
                            app.install_stage = stage;
                        }
                        InstallMessage::Log(line) => {
                            app.install_logs.push(line);
                        }
                        InstallMessage::Finished(result) => {
                            match result {
                                Ok(()) => {
                                    app.install_done_ok = true;
                                    app.install_progress = 1.0;
                                }
                                Err(e) => {
                                    if !app.install_cancelled {
                                        app.install_error = Some(e);
                                    }
                                }
                            }
                            app.screen = Screen::Done;
                            install_rx = None;
                            break;
                        }
                    }
                }
            }
            if let Some(disk_path) = app.launch_cfdisk_disk.take() {
                let pt_type = app
                    .probe
                    .disks
                    .iter()
                    .find(|d| d.path == disk_path)
                    .map(|d| d.pt_type.clone())
                    .unwrap_or_else(|| "gpt".to_string());
                let mut sink = |_m: String| {};
                let _ = backup_partition_table(
                    &disk_path,
                    &pt_type,
                    &mut app.rollback,
                    app.dry_run,
                    &mut sink,
                );
                if app.dry_run {
                    app.modal = Some(Modal::Notice(format!(
                        "Dry-run: cfdisk on {} skipped (partition table backup simulated).",
                        disk_path
                    )));
                } else {
                    if let Err(e) = cfdisk::launch_cfdisk(&disk_path) {
                        app.modal = Some(Modal::ErrorBanner(e));
                    }
                    app.refresh_probe(probe_system());
                }
            }
            terminal.draw(|f| ui::draw(f, &app))?;
            if event::poll(Duration::from_millis(90))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        handle_key(&mut app, key.code, key.modifiers);
                    }
                }
            }
            if app.should_quit {
                break;
            }
        }
        Ok(())
    })();
    restore_terminal();
    res
}

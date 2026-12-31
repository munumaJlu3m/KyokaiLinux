mod catalog;
mod cfdisk;
mod disk;
mod i18n;
mod install;
mod mirror;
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
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use crate::disk::{RollbackStack, backup_partition_table, build_plan};
use crate::install::run_install;
use crate::model::{DesktopCategory, InstallTargetMode, OS_NAME};
use crate::probe::probe_system;
use crate::state::{App, InstallMessage, Modal, Screen, SystemField};

fn apply_linux_vt_monochrome() {
    if env::var("TERM").as_deref() == Ok("linux") {
        let _ = Command::new("setfont").arg("latarcyrheb-sun16").status();
        use std::io::Write;
        let seq = concat!(
            "\x1b]P0000000",
            "\x1b]P1cccccc",
            "\x1b]P2cccccc",
            "\x1b]P3cccccc",
            "\x1b]P4666666",
            "\x1b]P5aaaaaa",
            "\x1b]P6bbbbbb",
            "\x1b]P7e5e5e5",
            "\x1b]P8888888",
            "\x1b]P9ffffff",
            "\x1b]PAe5e5e5",
            "\x1b]PBe5e5e5",
            "\x1b]PC999999",
            "\x1b]PDcccccc",
            "\x1b]PEdddddd",
            "\x1b]PFffffff"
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
                let mut sink = |_msg: String| {};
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
    if app.screen == Screen::Account && app.editing_text {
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
        KeyCode::Char('q') if app.screen == Screen::Language || app.screen == Screen::Done => {
            app.go_back();
        }
        KeyCode::Char('r') if app.screen == Screen::Disk => {
            app.refresh_probe(probe_system());
        }
        KeyCode::Char('/') if app.screen == Screen::Desktop => {
            app.editing_filter = true;
        }
        KeyCode::Tab if app.screen == Screen::Desktop => {
            app.desktop_category_filter = cycle_category(app.desktop_category_filter);
            app.desktop_cursor = 0;
        }
        KeyCode::Left if app.screen == Screen::Account => {
            match SystemField::ALL[app.system_cursor] {
                SystemField::Timezone => adjust_timezone(app, false),
                SystemField::Snapper => app.config.enable_snapper = !app.config.enable_snapper,
                SystemField::LimineTimeout => {
                    app.config.limine_timeout = app.config.limine_timeout.saturating_sub(1);
                }
                _ => {}
            }
        }
        KeyCode::Right if app.screen == Screen::Account => {
            match SystemField::ALL[app.system_cursor] {
                SystemField::Timezone => adjust_timezone(app, true),
                SystemField::Snapper => app.config.enable_snapper = !app.config.enable_snapper,
                SystemField::LimineTimeout => {
                    app.config.limine_timeout = (app.config.limine_timeout + 1).min(30);
                }
                _ => {}
            }
        }
        KeyCode::Char(' ') if app.screen == Screen::Account => {
            if SystemField::ALL[app.system_cursor] == SystemField::Snapper {
                app.config.enable_snapper = !app.config.enable_snapper;
            }
        }
        KeyCode::Enter => {
            if app.screen == Screen::Account {
                match SystemField::ALL[app.system_cursor] {
                    SystemField::Hostname | SystemField::Username | SystemField::Password => {
                        app.editing_text = true;
                    }
                    SystemField::Snapper => {
                        app.config.enable_snapper = !app.config.enable_snapper;
                    }
                    SystemField::Timezone | SystemField::LimineTimeout => {
                        app.move_down();
                    }
                    SystemField::Continue => app.advance(),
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
            let _ = tx.send(InstallMessage::Log("Rolling back disk changes...".to_string()));
            let tx_rb = tx.clone();
            let mut rb_log = |line: String| {
                let _ = tx_rb.send(InstallMessage::Log(line));
            };
            let _ = rollback.rollback_all(dry_run, &mut rb_log);
        }
        let _ = tx.send(InstallMessage::Finished(result));
    });
    rx
}

fn print_plan_cli() {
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
    println!("{} — plan preview", OS_NAME);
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
            if step.destructive { "ERASE" } else { "SAFE" },
            step.stage,
            step.detail
        );
    }
}

fn run_recover_cli() -> io::Result<()> {
    match RollbackStack::load_from_disk() {
        Some(mut stack) => {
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
        println!("{} installer 0.2.0", OS_NAME);
        return Ok(());
    }
    if args.iter().any(|a| a == "--plan") {
        print_plan_cli();
        return Ok(());
    }
    if args.iter().any(|a| a == "--recover") {
        return run_recover_cli();
    }
    let dry_run = args.iter().any(|a| a == "--dry-run");
    install_panic_hook();
    let probe = probe_system();
    let mut app = App::new(probe, dry_run);
    apply_linux_vt_monochrome();
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut install_rx: Option<Receiver<InstallMessage>> = None;
    let res = (|| -> io::Result<()> {
        loop {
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
                        "Dry-run: cfdisk on {} skipped.",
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
            if event::poll(Duration::from_millis(80))? {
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

use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use std::io;
use std::process::Command;

pub fn launch_cfdisk(disk_path: &str) -> Result<(), String> {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen);
    let status = Command::new("cfdisk").arg(disk_path).status();
    let _ = enable_raw_mode();
    let _ = execute!(io::stdout(), EnterAlternateScreen);
    match status {
        Ok(s) if s.success() => {
            let _ = Command::new("partprobe").arg(disk_path).output();
            let _ = Command::new("udevadm").arg("settle").output();
            Ok(())
        }
        Ok(s) => Err(format!("cfdisk exited with status {}", s)),
        Err(e) => Err(format!("Failed to launch cfdisk: {}", e)),
    }
}

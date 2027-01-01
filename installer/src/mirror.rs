pub use kyokai_installer::{
    DEFAULT_MIRRORS, RankedMirror, extract_mirrors_from_mirrorlist, format_latency,
    parse_curl_ping_ms,
};
use std::fs;
use std::process::Command;
use std::thread;

pub fn probe_mirror_ping(server_template: &str) -> Option<RankedMirror> {
    let probe_url = server_template
        .replace("$repo", "core")
        .replace("$arch", "x86_64")
        + "/core.db";
    let out = Command::new("curl")
        .args([
            "-sL",
            "-I",
            "--max-time",
            "3",
            "--connect-timeout",
            "2",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code} %{time_starttransfer}",
            &probe_url,
        ])
        .output()
        .ok()?;
    if out.status.success()
        && let Some(latency_ms) = parse_curl_ping_ms(&String::from_utf8_lossy(&out.stdout))
    {
        return Some(RankedMirror {
            url: server_template.to_string(),
            speed_bps: 0,
            latency_ms,
        });
    }
    let extra_url = server_template
        .replace("$repo", "extra")
        .replace("$arch", "x86_64")
        + "/extra.db";
    let fallback = Command::new("curl")
        .args([
            "-sL",
            "-r",
            "0-1023",
            "--max-time",
            "3",
            "--connect-timeout",
            "2",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code} %{time_starttransfer}",
            &extra_url,
        ])
        .output()
        .ok()?;
    if !fallback.status.success() {
        return None;
    }
    let latency_ms = parse_curl_ping_ms(&String::from_utf8_lossy(&fallback.stdout))?;
    Some(RankedMirror {
        url: server_template.to_string(),
        speed_bps: 0,
        latency_ms,
    })
}

pub fn rank_mirrors(candidates: &[String], top_n: usize) -> Vec<RankedMirror> {
    let capped: Vec<String> = candidates.iter().take(24).cloned().collect();
    let handles: Vec<_> = capped
        .into_iter()
        .map(|m| thread::spawn(move || probe_mirror_ping(&m)))
        .collect();
    let mut ranked = Vec::new();
    for h in handles {
        if let Ok(Some(res)) = h.join() {
            ranked.push(res);
        }
    }
    ranked.sort_by_key(|a| a.latency_ms);
    ranked.truncate(top_n.max(1));
    ranked
}

pub fn collect_candidates() -> Vec<String> {
    let mut list = Vec::new();
    if let Ok(raw) = fs::read_to_string("/etc/pacman.d/mirrorlist") {
        for m in extract_mirrors_from_mirrorlist(&raw) {
            if !list.contains(&m) {
                list.push(m);
            }
        }
    }
    for m in DEFAULT_MIRRORS {
        let s = (*m).to_string();
        if !list.contains(&s) {
            list.push(s);
        }
    }
    list
}

pub fn render_mirrorlist(ranked: &[RankedMirror]) -> String {
    let mut out = String::new();
    for r in ranked {
        out.push_str(&format!("Server = {}\n", r.url));
    }
    out
}

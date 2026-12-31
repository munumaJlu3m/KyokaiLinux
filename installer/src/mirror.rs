use std::fs;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

pub const DEFAULT_MIRRORS: &[&str] = &[
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
    "https://fastly.mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://mirrors.kernel.org/archlinux/$repo/os/$arch",
    "https://mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirror.leaseweb.net/archlinux/$repo/os/$arch",
    "https://mirrors.edge.kernel.org/archlinux/$repo/os/$arch",
    "https://europe.mirror.pkgbuild.com/$repo/os/$arch",
    "https://america.mirror.pkgbuild.com/$repo/os/$arch",
    "https://asia.mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirror.yandex.ru/archlinux/$repo/os/$arch",
    "https://mirror.f4st.host/archlinux/$repo/os/$arch",
    "https://mirrors.ustc.edu.cn/archlinux/$repo/os/$arch",
    "https://mirror.aria-on-the-planet.es/archlinux/$repo/os/$arch",
    "https://mirror.cyberbits.eu/archlinux/$repo/os/$arch",
];

#[derive(Debug, Clone)]
pub struct RankedMirror {
    pub url: String,
    pub latency_ms: u128,
}

pub fn extract_mirrors_from_mirrorlist(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Server") {
            if let Some((_, url)) = rest.split_once('=') {
                let u = url.trim().to_string();
                if u.starts_with("https://") && !out.contains(&u) {
                    out.push(u);
                }
            }
        }
    }
    out
}

pub fn probe_mirror_latency(server_template: &str) -> Option<RankedMirror> {
    let test_url = server_template
        .replace("$repo", "core")
        .replace("$arch", "x86_64")
        + "/core.db";
    let start = Instant::now();
    let out = Command::new("curl")
        .args([
            "-sIL",
            "--max-time",
            "3",
            "--connect-timeout",
            "2",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code}",
            &test_url,
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let code = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if code != "200" && code != "302" && code != "301" {
        return None;
    }
    let latency_ms = start.elapsed().as_millis();
    Some(RankedMirror {
        url: server_template.to_string(),
        latency_ms,
    })
}

pub fn rank_mirrors(candidates: &[String], top_n: usize) -> Vec<RankedMirror> {
    let capped: Vec<String> = candidates.iter().take(24).cloned().collect();
    let handles: Vec<_> = capped
        .into_iter()
        .map(|m| thread::spawn(move || probe_mirror_latency(&m)))
        .collect();
    let mut ranked = Vec::new();
    for h in handles {
        if let Ok(Some(res)) = h.join() {
            ranked.push(res);
        }
    }
    ranked.sort_by_key(|r| r.latency_ms);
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
    let _ = Duration::from_secs(0);
    list
}

pub fn render_mirrorlist(ranked: &[RankedMirror]) -> String {
    let mut out = String::new();
    for r in ranked {
        out.push_str(&format!("Server = {}\n", r.url));
    }
    out
}

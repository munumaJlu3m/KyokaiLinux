use std::fs;
use std::process::Command;
use std::thread;

pub const DEFAULT_MIRRORS: &[&str] = &[
    "https://mirror.yandex.ru/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
    "https://fastly.mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirrors.edge.kernel.org/archlinux/$repo/os/$arch",
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirror.leaseweb.net/archlinux/$repo/os/$arch",
    "https://mirror.nl.leaseweb.net/archlinux/$repo/os/$arch",
    "https://mirror.de.leaseweb.net/archlinux/$repo/os/$arch",
    "https://europe.mirror.pkgbuild.com/$repo/os/$arch",
    "https://america.mirror.pkgbuild.com/$repo/os/$arch",
    "https://asia.mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirror.f4st.host/archlinux/$repo/os/$arch",
    "https://mirror.cyberbits.eu/archlinux/$repo/os/$arch",
    "https://mirror.aria-on-the-planet.es/archlinux/$repo/os/$arch",
    "https://mirrors.ustc.edu.cn/archlinux/$repo/os/$arch",
    "https://mirrors.tuna.tsinghua.edu.cn/archlinux/$repo/os/$arch",
    "https://mirror.truenetwork.ru/archlinux/$repo/os/$arch",
];

#[derive(Debug, Clone)]
pub struct RankedMirror {
    pub url: String,
    pub speed_bps: u64,
}

pub fn format_speed(bps: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const KIB: f64 = 1024.0;
    let b = bps as f64;
    if b >= MIB {
        format!("{:.1} MB/s", b / MIB)
    } else if b >= KIB {
        format!("{:.0} KB/s", b / KIB)
    } else {
        format!("{} B/s", bps)
    }
}

pub fn parse_curl_speed(output: &str) -> Option<u64> {
    let mut parts = output.split_whitespace();
    let code = parts.next()?;
    let speed_str = parts.next()?;
    if code != "200" && code != "206" {
        return None;
    }
    let speed = speed_str.parse::<f64>().ok()?;
    if speed <= 0.0 {
        return None;
    }
    Some(speed as u64)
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

pub fn probe_mirror_speed(server_template: &str) -> Option<RankedMirror> {
    let extra_url = server_template
        .replace("$repo", "extra")
        .replace("$arch", "x86_64")
        + "/extra.db";
    let out = Command::new("curl")
        .args([
            "-sL",
            "-r",
            "0-2097151",
            "--max-time",
            "4",
            "--connect-timeout",
            "2",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code} %{speed_download}",
            &extra_url,
        ])
        .output()
        .ok()?;
    if let Some(speed_bps) = parse_curl_speed(&String::from_utf8_lossy(&out.stdout)) {
        return Some(RankedMirror {
            url: server_template.to_string(),
            speed_bps,
        });
    }
    let core_url = server_template
        .replace("$repo", "core")
        .replace("$arch", "x86_64")
        + "/core.db";
    let fallback = Command::new("curl")
        .args([
            "-sL",
            "--max-time",
            "3",
            "--connect-timeout",
            "2",
            "-o",
            "/dev/null",
            "-w",
            "%{http_code} %{speed_download}",
            &core_url,
        ])
        .output()
        .ok()?;
    let speed_bps = parse_curl_speed(&String::from_utf8_lossy(&fallback.stdout))?;
    Some(RankedMirror {
        url: server_template.to_string(),
        speed_bps,
    })
}

pub fn rank_mirrors(candidates: &[String], top_n: usize) -> Vec<RankedMirror> {
    let capped: Vec<String> = candidates.iter().take(20).cloned().collect();
    let handles: Vec<_> = capped
        .into_iter()
        .map(|m| thread::spawn(move || probe_mirror_speed(&m)))
        .collect();
    let mut ranked = Vec::new();
    for h in handles {
        if let Ok(Some(res)) = h.join() {
            ranked.push(res);
        }
    }
    ranked.sort_by(|a, b| b.speed_bps.cmp(&a.speed_bps));
    ranked.truncate(top_n.max(1));
    ranked
}

pub fn collect_candidates() -> Vec<String> {
    let mut list = Vec::new();
    for m in DEFAULT_MIRRORS {
        let s = (*m).to_string();
        if !list.contains(&s) {
            list.push(s);
        }
    }
    if let Ok(raw) = fs::read_to_string("/etc/pacman.d/mirrorlist") {
        for m in extract_mirrors_from_mirrorlist(&raw) {
            if !list.contains(&m) {
                list.push(m);
            }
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

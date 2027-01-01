use serde::Serialize;
use std::collections::BTreeMap;
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

pub const DEFAULT_STORAGE_DIR: &str = "/srv/kyokai-storage";
pub const DEFAULT_STORAGE_PORT: u16 = 8090;
pub const STORAGE_SERVICE: &str = "kyokai-storage.service";
pub const NFT_STORAGE_RULE: &str =
    "ip saddr { 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16 } tcp dport 8090 accept";
const MAX_TEXT_READ_BYTES: u64 = 2 * 1024 * 1024;
const MAX_TEXT_WRITE_BYTES: u64 = 4 * 1024 * 1024;
const DEFAULT_FOLDERS: [&str; 4] = ["Photos", "Videos", "Notes", "Docs"];

#[derive(Serialize)]
struct StorageEntry {
    name: String,
    rel_path: String,
    is_dir: bool,
    category: &'static str,
    size: u64,
    mtime: u64,
    editable: bool,
    item_count: usize,
}

#[derive(Serialize)]
struct DiskInfo {
    total: u64,
    used: u64,
    free: u64,
}

#[derive(Serialize)]
struct ListResponse {
    dir: String,
    entries: Vec<StorageEntry>,
    counts: BTreeMap<&'static str, usize>,
    folders: Vec<String>,
    disk: Option<DiskInfo>,
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
                && let Ok(b) = u8::from_str_radix(hex, 16)
            {
                out.push(b);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn sanitize_rel_path(raw: &str) -> Option<PathBuf> {
    let decoded = percent_decode(raw);
    if decoded.contains('\0') || decoded.contains('\\') {
        return None;
    }
    let trimmed = decoded.trim_start_matches('/');
    let mut clean = PathBuf::new();
    for comp in Path::new(trimmed).components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(clean)
}

pub fn validate_archive_entries(listing: &str) -> Result<(), String> {
    for raw in listing.lines() {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        if entry.starts_with('/') || entry.contains('\\') || entry.contains('\0') {
            return Err(format!("Unsafe archive entry rejected: {}", entry));
        }
        for comp in Path::new(entry).components() {
            match comp {
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(format!("Unsafe archive path rejected: {}", entry));
                }
                Component::Normal(_) | Component::CurDir => {}
            }
        }
    }
    Ok(())
}

fn safe_join(root: &Path, rel: &Path) -> Option<PathBuf> {
    let candidate = root.join(rel);
    if candidate.exists() {
        let canon = candidate.canonicalize().ok()?;
        if !canon.starts_with(root) {
            return None;
        }
        return Some(canon);
    }
    let mut existing = candidate.as_path();
    let mut missing = Vec::new();
    while !existing.exists() {
        let name = existing.file_name()?;
        missing.push(name);
        existing = existing.parent()?;
    }
    let mut canon = existing.canonicalize().ok()?;
    if !canon.starts_with(root) {
        return None;
    }
    for part in missing.into_iter().rev() {
        canon.push(part);
    }
    if !canon.starts_with(root) {
        return None;
    }
    Some(canon)
}

fn ext_lower(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn mime_type(path: &Path) -> &'static str {
    match ext_lower(path).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "mp3" => "audio/mpeg",
        "ogg" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        "pdf" => "application/pdf",
        "txt" | "md" | "log" | "csv" | "json" | "toml" | "yaml" | "yml" | "ini" | "conf"
        | "sh" | "py" | "rs" | "js" | "css" | "xml" | "html" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub fn file_category(path: &Path, is_dir: bool) -> &'static str {
    if is_dir {
        return "folders";
    }
    match ext_lower(path).as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "avif" | "svg" => "photos",
        "mp4" | "m4v" | "webm" | "mov" | "mkv" | "avi" => "videos",
        "mp3" | "ogg" | "opus" | "flac" | "wav" | "m4a" => "audio",
        "txt" | "md" | "log" | "csv" | "json" | "toml" | "yaml" | "yml" | "ini" | "conf"
        | "sh" | "py" | "rs" | "js" | "css" | "html" | "xml" => "text",
        "pdf" | "doc" | "docx" | "odt" | "xls" | "xlsx" | "ppt" | "pptx" | "epub" | "zip"
        | "tar" | "gz" | "xz" | "zst" | "7z" | "rar" => "docs",
        _ => "other",
    }
}

fn is_editable_text(path: &Path) -> bool {
    file_category(path, false) == "text"
}

fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if b >= GIB {
        format!("{:.2} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.0} KiB", b / KIB)
    } else {
        format!("{} B", bytes)
    }
}

fn unique_path(dir: &Path, filename: &str) -> PathBuf {
    let base = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let ext = Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let mut candidate = dir.join(filename);
    let mut n = 1usize;
    while candidate.exists() && n < 10000 {
        let name = if ext.is_empty() {
            format!("{}-{}", base, n)
        } else {
            format!("{}-{}.{}", base, n, ext)
        };
        candidate = dir.join(name);
        n += 1;
    }
    candidate
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k == key
        {
            return Some(percent_decode(v));
        }
    }
    None
}

fn sanitize_header_filename(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '"' | '\\' | '\r' | '\n' | '\0'))
        .collect()
}

fn send_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn send_json<T: Serialize>(stream: &mut TcpStream, status: &str, payload: &T) {
    let body = serde_json::to_vec(payload).unwrap_or_else(|_| b"{}".to_vec());
    send_response(stream, status, "application/json; charset=utf-8", &body);
}

fn parse_range_header(val: &str, total: u64) -> Option<(u64, u64)> {
    let rest = val.trim().strip_prefix("bytes=")?;
    let (start_s, end_s) = rest.split_once('-')?;
    if total == 0 {
        return None;
    }
    let start = if start_s.is_empty() {
        let suffix = end_s.parse::<u64>().ok()?;
        return Some((total.saturating_sub(suffix), total - 1));
    } else {
        start_s.parse::<u64>().ok()?
    };
    let end = if end_s.is_empty() {
        total - 1
    } else {
        end_s.parse::<u64>().ok()?.min(total - 1)
    };
    if start > end || start >= total {
        return None;
    }
    Some((start, end))
}

fn serve_file(stream: &mut TcpStream, path: &Path, range_hdr: Option<&str>, download: bool) {
    let Ok(mut file) = File::open(path) else {
        send_response(stream, "404 Not Found", "text/plain", b"not found");
        return;
    };
    let Ok(meta) = file.metadata() else {
        send_response(stream, "500 Internal Server Error", "text/plain", b"stat failed");
        return;
    };
    let total = meta.len();
    let mime = mime_type(path);
    let disp = if download {
        let fname = path
            .file_name()
            .and_then(|s| s.to_str())
            .map(sanitize_header_filename)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "file".to_string());
        format!("Content-Disposition: attachment; filename=\"{}\"\r\n", fname)
    } else {
        String::new()
    };
    let (start, end, partial) = match range_hdr.and_then(|h| parse_range_header(h, total)) {
        Some((s, e)) => (s, e, true),
        None => (0, total.saturating_sub(1), false),
    };
    let len = if total == 0 { 0 } else { end - start + 1 };
    let header = if partial {
        format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Type: {}\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nAccept-Ranges: bytes\r\n{}X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
            mime, len, start, end, total, disp
        )
    } else {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\n{}X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
            mime, len, disp
        )
    };
    if stream.write_all(header.as_bytes()).is_err() {
        return;
    }
    if len == 0 {
        return;
    }
    if file.seek(SeekFrom::Start(start)).is_err() {
        return;
    }
    let mut left = len;
    let mut buf = [0u8; 65536];
    while left > 0 {
        let to_read = (left as usize).min(buf.len());
        let Ok(n) = file.read(&mut buf[..to_read]) else {
            break;
        };
        if n == 0 || stream.write_all(&buf[..n]).is_err() {
            break;
        }
        left -= n as u64;
    }
}

fn collect_all_folders(root: &Path, cur: &Path, out: &mut Vec<String>) {
    if out.len() >= 256 {
        return;
    }
    let Ok(rd) = fs::read_dir(cur) else {
        return;
    };
    let mut subdirs = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if let Ok(meta) = e.metadata()
            && meta.is_dir()
        {
            subdirs.push(e.path());
        }
    }
    subdirs.sort();
    for sub in subdirs {
        if let Ok(rel) = sub.strip_prefix(root) {
            let rel_s = rel.to_string_lossy().replace('\\', "/");
            out.push(rel_s);
            collect_all_folders(root, &sub, out);
        }
    }
}

fn count_visible_children(dir: &Path) -> usize {
    let Ok(rd) = fs::read_dir(dir) else {
        return 0;
    };
    rd.flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .count()
}

fn disk_info_for(root: &Path) -> Option<DiskInfo> {
    let out = Command::new("df")
        .args(["-B1", "--output=size,used,avail"])
        .arg(root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&out.stdout)
        .lines()
        .nth(1)?
        .trim()
        .to_string();
    let mut cols = line.split_whitespace();
    let total = cols.next()?.parse::<u64>().ok()?;
    let used = cols.next()?.parse::<u64>().ok()?;
    let free = cols.next()?.parse::<u64>().ok()?;
    Some(DiskInfo { total, used, free })
}

fn build_list_response(root: &Path, rel: &Path) -> ListResponse {
    let dir_str = rel.to_string_lossy().replace('\\', "/");
    let full = root.join(rel);
    let mut entries = Vec::new();
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for k in ["all", "folders", "photos", "videos", "text", "audio", "docs", "other"] {
        counts.insert(k, 0);
    }
    if let Ok(rd) = fs::read_dir(&full) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let Ok(meta) = e.metadata() else {
                continue;
            };
            let is_dir = meta.is_dir();
            let path = e.path();
            let cat = file_category(&path, is_dir);
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let rel_path = if dir_str.is_empty() {
                name.clone()
            } else {
                format!("{}/{}", dir_str, name)
            };
            let item_count = if is_dir { count_visible_children(&path) } else { 0 };
            if !is_dir {
                *counts.entry("all").or_insert(0) += 1;
            }
            *counts.entry(cat).or_insert(0) += 1;
            entries.push(StorageEntry {
                name,
                rel_path,
                is_dir,
                category: cat,
                size: if is_dir { 0 } else { meta.len() },
                mtime,
                editable: !is_dir && is_editable_text(&path),
                item_count,
            });
        }
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let mut folders = vec![String::new()];
    collect_all_folders(root, root, &mut folders);
    ListResponse {
        dir: dir_str,
        entries,
        counts,
        folders,
        disk: disk_info_for(root),
    }
}

fn read_body_limited(reader: &mut BufReader<TcpStream>, len: u64, max: u64) -> Option<Vec<u8>> {
    if len > max {
        return None;
    }
    let mut buf = vec![0u8; len as usize];
    reader.read_exact(&mut buf).ok()?;
    Some(buf)
}

const INDEX_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>Storage</title>
<style>
:root{
  --bg:#0b0b0b;--surface:#151515;--surface2:#1e1e1e;--hover:#242424;
  --line:#242424;--fg:#ededed;--muted:#8a8a8a;--hi:#ffffff;--danger:#f2f2f2;
  --font:Inter,"Segoe UI",system-ui,-apple-system,BlinkMacSystemFont,"DejaVu Sans","Liberation Sans",Roboto,sans-serif;
  --mono:"JetBrains Mono","DejaVu Sans Mono",ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;
}
*{box-sizing:border-box}
html,body{margin:0;padding:0;background:var(--bg);color:var(--fg);font:14px/1.5 var(--font);-webkit-font-smoothing:antialiased;-webkit-tap-highlight-color:transparent}
button,input,select,textarea{font:inherit;color:var(--fg);background:var(--surface);border:none;border-radius:10px;padding:9px 14px;outline:none}
button{cursor:pointer;min-height:38px;display:inline-flex;align-items:center;justify-content:center;gap:6px;transition:background .15s,color .15s,opacity .15s;font-weight:500}
button:hover{background:var(--hover);color:var(--hi)}
button.primary{background:var(--hi);color:#0b0b0b;font-weight:600}
button.primary:hover{background:#dfdfdf}
button.quiet{background:transparent;color:var(--muted)}
button.quiet:hover{background:var(--surface);color:var(--hi)}
button:disabled{opacity:.38;cursor:not-allowed}
a{color:inherit;text-decoration:none}

.app{max-width:1360px;margin:0 auto;padding:18px 22px 96px}
.top{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:14px;padding-bottom:16px}
.brand{display:flex;align-items:baseline;gap:12px}
.brand h1{margin:0;font-size:20px;font-weight:650;letter-spacing:-0.02em;color:var(--hi)}
.disk{font-size:12px;color:var(--muted);font-variant-numeric:tabular-nums}
.actions{display:flex;flex-wrap:wrap;gap:8px;align-items:center}

.nav-row{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px;padding:6px 0 18px}
.crumbs{display:flex;flex-wrap:wrap;align-items:center;gap:4px;font-size:15px}
.crumbs button{min-height:32px;padding:4px 8px;background:transparent;color:var(--muted);border-radius:8px}
.crumbs button:hover{background:var(--surface);color:var(--hi)}
.crumbs button.cur{color:var(--hi);font-weight:600}
.crumbs span{color:#4a4a4a;padding:0 2px;font-size:13px}
.controls{display:flex;flex-wrap:wrap;gap:8px;align-items:center}
.controls input[type=search]{min-width:190px;min-height:36px;padding:7px 12px;background:var(--surface)}
.controls input[type=search]:focus{background:var(--surface2)}
.controls select{min-height:36px;padding:7px 12px;background:var(--surface);cursor:pointer}

.tabs{display:flex;gap:18px;overflow-x:auto;border-bottom:1px solid var(--line);margin-bottom:20px;scrollbar-width:none}
.tabs::-webkit-scrollbar{display:none}
.tab{white-space:nowrap;min-height:36px;padding:6px 2px 10px;background:transparent;color:var(--muted);border-radius:0;border-bottom:2px solid transparent;font-size:14px;font-weight:500}
.tab:hover{background:transparent;color:var(--fg)}
.tab.active{color:var(--hi);border-bottom-color:var(--hi)}
.tab em{font-style:normal;color:#666;margin-left:5px;font-size:12px;font-variant-numeric:tabular-nums}
.tab.active em{color:#9a9a9a}

.dropzone{border:1px dashed #4a4a4a;border-radius:14px;padding:18px;margin-bottom:18px;text-align:center;color:var(--hi);display:none;background:#121212}
.dropzone.show{display:block}
.upload-box{background:var(--surface);border-radius:12px;padding:12px 16px;margin-bottom:18px;display:none}
.upload-box.show{display:block}
.u-row{display:flex;justify-content:space-between;font-size:13px;margin-bottom:8px;gap:10px}
.u-bar{height:4px;background:#262626;border-radius:99px;overflow:hidden}
.u-bar>i{display:block;height:100%;background:var(--hi);width:0%}

.sec-label{font-size:12px;font-weight:600;text-transform:uppercase;letter-spacing:.06em;color:var(--muted);margin:8px 0 12px}

.folders-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(190px,1fr));gap:12px;margin-bottom:26px}
.folder-tile{background:var(--surface);border-radius:14px;padding:16px 16px 14px;display:flex;flex-direction:column;gap:10px;cursor:pointer;position:relative;transition:background .15s,transform .15s}
.folder-tile:hover{background:var(--surface2)}
.folder-tile.sel{outline:2px solid var(--hi);outline-offset:-2px}
.folder-top{display:flex;align-items:center;justify-content:space-between;gap:8px}
.folder-ico{width:28px;height:28px;color:#d6d6d6;flex-shrink:0}
.folder-name{font-size:15px;font-weight:600;color:var(--hi);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.folder-meta{font-size:12px;color:var(--muted);font-variant-numeric:tabular-nums}
.folder-more{display:flex;gap:4px;opacity:0;transition:opacity .15s}
.folder-tile:hover .folder-more{opacity:1}
.folder-more button{min-height:26px;padding:2px 8px;font-size:11px;background:#262626;border-radius:7px;color:#ddd}

.masonry{column-count:4;column-gap:12px;margin-bottom:26px}
@media(min-width:1220px){.masonry{column-count:5}}
@media(max-width:960px){.masonry{column-count:3}}
@media(max-width:640px){.masonry{column-count:2;column-gap:8px}}
.pin{break-inside:avoid;margin-bottom:12px;position:relative;border-radius:10px;overflow:hidden;cursor:pointer;background:#121212}
@media(max-width:640px){.pin{margin-bottom:8px}}
.pin img,.pin video{width:100%;height:auto;display:block}
.pin.sel{outline:2px solid var(--hi);outline-offset:-2px}
.pin .pin-chk{position:absolute;top:8px;left:8px;z-index:3;opacity:0;transition:opacity .15s}
.pin:hover .pin-chk,.pin.sel .pin-chk{opacity:1}
.pin .play-pill{position:absolute;top:8px;right:8px;background:rgba(0,0,0,.68);color:#fff;font-size:11px;font-weight:600;padding:3px 8px;border-radius:99px;pointer-events:none;letter-spacing:.03em}
.pin-fallback{aspect-ratio:4/3;display:flex;align-items:center;justify-content:center;color:var(--muted);font-size:12px;font-weight:600;letter-spacing:.06em;background:#161616}

.chk,.lchk{appearance:none;-webkit-appearance:none;width:20px;height:20px;min-height:20px;padding:0;margin:0;border-radius:6px;border:1.5px solid rgba(255,255,255,.55);background:rgba(0,0,0,.55);cursor:pointer;display:grid;place-items:center;flex-shrink:0}
.chk:hover,.lchk:hover{border-color:#fff}
.chk:checked,.lchk:checked{background:#fff;border-color:#fff}
.chk:checked::after,.lchk:checked::after{content:"";width:5px;height:9px;border:solid #0b0b0b;border-width:0 2px 2px 0;transform:rotate(45deg);margin-top:-2px}

.file-list{display:flex;flex-direction:column}
.frow{display:grid;grid-template-columns:26px 46px minmax(0,1fr) auto auto;gap:12px;align-items:center;padding:10px 8px;border-bottom:1px solid #1a1a1a;border-radius:8px;transition:background .12s}
.frow:hover{background:#121212}
.frow.sel{background:#1a1a1a}
.ftag{font-size:11px;font-weight:600;color:var(--muted);letter-spacing:.04em;text-align:center;background:var(--surface);padding:4px 0;border-radius:6px}
.fname{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;cursor:pointer;font-weight:500;color:var(--fg)}
.fname:hover{color:var(--hi)}
.finfo{font-size:12px;color:var(--muted);white-space:nowrap;font-variant-numeric:tabular-nums}
.facts{display:flex;gap:4px}
.facts button,.facts a{min-height:30px;padding:4px 10px;font-size:12px;background:transparent;color:var(--muted);border-radius:7px;display:inline-flex;align-items:center}
.facts button:hover,.facts a:hover{background:var(--surface2);color:var(--hi)}

.empty{padding:52px 20px;text-align:center;color:var(--muted);font-size:14px}
.hint-foot{margin-top:34px;text-align:center;font-size:12px;color:#5c5c5c}

.bulk{position:fixed;left:50%;bottom:18px;transform:translateX(-50%);background:#191919;border-radius:14px;padding:8px 12px;display:none;align-items:center;gap:8px;z-index:40;box-shadow:0 12px 32px rgba(0,0,0,.6);max-width:calc(100vw - 24px);flex-wrap:wrap;justify-content:center}
.bulk.show{display:flex}
.bulk span{font-size:13px;font-weight:600;padding:0 6px}

.modal-bg{position:fixed;inset:0;background:rgba(8,8,8,.97);display:none;align-items:center;justify-content:center;padding:18px;z-index:60}
.modal-bg.show{display:flex}
.modal{background:#121212;border-radius:16px;width:min(880px,100%);max-height:92vh;display:flex;flex-direction:column;overflow:hidden}
.modal.small{width:min(440px,100%)}
.modal.lightbox{background:transparent;width:min(1160px,100%);max-height:96vh;border-radius:0}
.m-head{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:14px 18px;border-bottom:1px solid var(--line)}
.lightbox .m-head{border-bottom:none;padding:8px 4px 12px}
.m-head h2{margin:0;font-size:15px;font-weight:600;word-break:break-all;color:var(--hi)}
.m-sub{font-size:12.5px;color:var(--muted);margin-top:2px;font-variant-numeric:tabular-nums}
.m-body{padding:16px 18px;overflow:auto;flex:1;display:flex;flex-direction:column;gap:12px}
.lightbox .m-body{padding:4px 0;align-items:center;justify-content:center}
.m-foot{display:flex;flex-wrap:wrap;gap:8px;justify-content:flex-end;align-items:center;padding:12px 18px;border-top:1px solid var(--line)}
.lightbox .m-foot{border-top:none;padding:14px 4px 6px;justify-content:center}
.lightbox .m-foot button,.lightbox .m-foot a{background:#1b1b1b;color:#f0f0f0;border-radius:10px;min-height:38px;padding:6px 14px;display:inline-flex;align-items:center;font-size:13px;font-weight:500}
.lightbox .m-foot button:hover,.lightbox .m-foot a:hover{background:#2b2b2b}
.editor{width:100%;min-height:52vh;background:#0b0b0b;border-radius:10px;padding:14px;color:#f0f0f0;font:13.5px/1.6 var(--mono);resize:vertical}
.viewer-img{max-width:100%;max-height:76vh;display:block;object-fit:contain;border-radius:8px}
.viewer-vid{max-width:100%;max-height:76vh;background:#000;border-radius:8px}
.viewer-aud{width:min(520px,100%);margin:28px 0}

.toast{position:fixed;bottom:22px;left:50%;transform:translateX(-50%);background:#fff;color:#0b0b0b;padding:10px 18px;border-radius:99px;font-size:13px;font-weight:600;z-index:90;display:none;pointer-events:none;white-space:nowrap;box-shadow:0 8px 24px rgba(0,0,0,.45)}
.toast.show{display:block}

@media(max-width:640px){
  .app{padding:12px 12px 92px}
  .actions{width:100%}
  .actions button{flex:1;min-width:86px;padding:9px 8px;font-size:13px}
  .folders-grid{grid-template-columns:repeat(2,minmax(0,1fr));gap:10px}
  .folder-more{opacity:1}
  .controls{width:100%}
  .controls input[type=search]{flex:1;min-width:0}
  .frow{grid-template-columns:22px 42px minmax(0,1fr) auto;gap:8px;padding:10px 4px}
  .facts{display:none}
  .pin .pin-chk{opacity:0}
  .pin.sel .pin-chk{opacity:1}
}
</style>
</head>
<body>
<div class="app">
  <header class="top">
    <div class="brand">
      <h1>Storage</h1>
      <span class="disk" id="diskInfo">LAN</span>
    </div>
    <div class="actions">
      <input id="filePick" type="file" multiple hidden>
      <button type="button" class="primary" id="btnUpload">Upload</button>
      <button type="button" id="btnNewNote">New note</button>
      <button type="button" id="btnNewFolder">New folder</button>
      <button type="button" class="quiet" id="btnView" style="display:none">List</button>
    </div>
  </header>

  <div class="nav-row">
    <div class="crumbs" id="crumbs"></div>
    <div class="controls">
      <input id="search" type="search" placeholder="Search">
      <select id="sort">
        <option value="name">Name</option>
        <option value="mtime">Newest</option>
        <option value="size">Size</option>
      </select>
    </div>
  </div>

  <nav class="tabs" id="tabs" style="display:none"></nav>

  <div class="dropzone" id="dropzone">Drop files here to upload</div>

  <div class="upload-box" id="uploadBox">
    <div class="u-row">
      <span id="uploadLabel">Uploading</span>
      <span id="uploadStat">0%</span>
    </div>
    <div class="u-bar"><i id="uploadBar"></i></div>
  </div>

  <main id="content"></main>

  <div class="hint-foot">Drop files or press Ctrl+V to paste images, files, or text</div>
</div>

<div class="bulk" id="bulkBar">
  <span id="bulkCount">0 selected</span>
  <button type="button" id="bulkMove">Move</button>
  <button type="button" id="bulkDel">Delete</button>
  <button type="button" class="quiet" id="bulkClear">Clear</button>
</div>

<div class="modal-bg" id="editorModal">
  <div class="modal">
    <div class="m-head">
      <h2 id="edTitle">New note</h2>
      <button type="button" class="quiet" data-close="editorModal">Close</button>
    </div>
    <div class="m-body">
      <input id="edName" type="text" placeholder="note.txt">
      <textarea id="edText" class="editor" placeholder="Write text here..."></textarea>
    </div>
    <div class="m-foot">
      <span style="margin-right:auto;color:#777;font-size:12px">Ctrl+S to save</span>
      <button type="button" class="quiet" data-close="editorModal">Cancel</button>
      <button type="button" class="primary" id="edSave">Save</button>
    </div>
  </div>
</div>

<div class="modal-bg" id="mediaModal">
  <div class="modal lightbox">
    <div class="m-head">
      <div>
        <h2 id="mdTitle">Preview</h2>
        <div class="m-sub" id="mdMeta"></div>
      </div>
      <button type="button" class="quiet" data-close="mediaModal">Close</button>
    </div>
    <div class="m-body" id="mdBody"></div>
    <div class="m-foot">
      <button type="button" id="mdPrev">Prev</button>
      <button type="button" id="mdNext">Next</button>
      <a id="mdDl" href="#" download>Download</a>
      <button type="button" id="mdRen">Rename</button>
      <button type="button" id="mdMov">Move</button>
      <button type="button" id="mdDel">Delete</button>
    </div>
  </div>
</div>

<div class="modal-bg" id="moveModal">
  <div class="modal small">
    <div class="m-head">
      <h2 id="mvTitle">Move to folder</h2>
      <button type="button" class="quiet" data-close="moveModal">Close</button>
    </div>
    <div class="m-body">
      <select id="mvTarget"></select>
    </div>
    <div class="m-foot">
      <button type="button" class="quiet" data-close="moveModal">Cancel</button>
      <button type="button" class="primary" id="mvConfirm">Move</button>
    </div>
  </div>
</div>

<div class="toast" id="toast"></div>

<script>
const CATS = [
  ['all', 'All'],
  ['photos', 'Photos'],
  ['videos', 'Videos'],
  ['text', 'Text'],
  ['audio', 'Audio'],
  ['docs', 'Docs'],
  ['other', 'Other']
];

const FOLDER_SVG = '<svg class="folder-ico" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M3 6.5A2.5 2.5 0 0 1 5.5 4h4.17a2.5 2.5 0 0 1 1.77.73l1.06 1.06c.28.28.66.44 1.06.44H18.5A2.5 2.5 0 0 1 21 8.73v8.77A2.5 2.5 0 0 1 18.5 20h-13A2.5 2.5 0 0 1 3 17.5v-11Z"/></svg>';

const state = {
  dir: '',
  cat: 'all',
  q: '',
  sort: 'name',
  view: localStorage.getItem('ks_view') || 'masonry',
  entries: [],
  counts: {},
  folders: [''],
  selected: new Set(),
  mediaList: [],
  mediaIdx: 0,
  editorOriginal: null,
  movePaths: []
};

const $ = (id) => document.getElementById(id);

function fmtBytes(b) {
  if (b >= 1073741824) return (b / 1073741824).toFixed(2) + ' GiB';
  if (b >= 1048576) return (b / 1048576).toFixed(1) + ' MiB';
  if (b >= 1024) return Math.round(b / 1024) + ' KiB';
  return b + ' B';
}

function fmtDate(ts) {
  if (!ts) return '';
  const d = new Date(ts * 1000);
  return d.toLocaleString(undefined, { year: 'numeric', month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });
}

function stampNow() {
  const d = new Date();
  const p = (n) => String(n).padStart(2, '0');
  return d.getFullYear() + p(d.getMonth() + 1) + p(d.getDate()) + '-' + p(d.getHours()) + p(d.getMinutes()) + p(d.getSeconds());
}

function encPath(p) {
  return p.split('/').map(encodeURIComponent).join('/');
}

function fileUrl(p, dl) {
  return '/file/' + encPath(p) + (dl ? '?dl=1' : '');
}

function toast(msg) {
  const el = $('toast');
  el.textContent = msg;
  el.classList.add('show');
  clearTimeout(toast._t);
  toast._t = setTimeout(() => el.classList.remove('show'), 2200);
}

function showModal(id) { $(id).classList.add('show'); }
function hideModal(id) {
  $(id).classList.remove('show');
  if (id === 'mediaModal') $('mdBody').innerHTML = '';
}

document.querySelectorAll('[data-close]').forEach((b) => {
  b.onclick = () => hideModal(b.dataset.close);
});
document.querySelectorAll('.modal-bg').forEach((bg) => {
  bg.addEventListener('click', (e) => {
    if (e.target === bg) hideModal(bg.id);
  });
});

async function loadList() {
  const r = await fetch('/api/list?dir=' + encodeURIComponent(state.dir));
  if (!r.ok) {
    toast('Failed to load folder');
    return;
  }
  const data = await r.json();
  state.dir = data.dir || '';
  state.entries = data.entries || [];
  state.counts = data.counts || {};
  state.folders = data.folders || [''];
  state.selected.clear();
  if (data.disk && data.disk.total > 0) {
    $('diskInfo').textContent = fmtBytes(data.disk.free) + ' free of ' + fmtBytes(data.disk.total);
  }
  renderCrumbs();
  renderTabs();
  renderEntries();
  renderBulk();
}

function renderCrumbs() {
  const wrap = $('crumbs');
  wrap.innerHTML = '';
  const rootBtn = document.createElement('button');
  rootBtn.type = 'button';
  rootBtn.textContent = 'Home';
  if (!state.dir) rootBtn.className = 'cur';
  rootBtn.onclick = () => { state.dir = ''; state.cat = 'all'; loadList(); };
  wrap.appendChild(rootBtn);
  if (!state.dir) return;
  const parts = state.dir.split('/').filter(Boolean);
  let acc = '';
  parts.forEach((p, idx) => {
    const sep = document.createElement('span');
    sep.textContent = '/';
    wrap.appendChild(sep);
    acc = acc ? acc + '/' + p : p;
    const target = acc;
    const b = document.createElement('button');
    b.type = 'button';
    b.textContent = p;
    if (idx === parts.length - 1) b.className = 'cur';
    b.onclick = () => { state.dir = target; state.cat = 'all'; loadList(); };
    wrap.appendChild(b);
  });
}

function renderTabs() {
  const wrap = $('tabs');
  wrap.innerHTML = '';
  const fileCount = state.counts.all || 0;
  const showTabs = Boolean(state.dir) || fileCount > 0;
  wrap.style.display = showTabs ? 'flex' : 'none';
  $('btnView').style.display = fileCount > 0 ? 'inline-flex' : 'none';
  if (!showTabs) return;
  for (const [id, label] of CATS) {
    const count = state.counts[id] || 0;
    if (id !== 'all' && count === 0 && state.cat !== id) continue;
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'tab' + (state.cat === id ? ' active' : '');
    b.textContent = label;
    const em = document.createElement('em');
    em.textContent = String(count);
    b.appendChild(em);
    b.onclick = () => { state.cat = id; renderTabs(); renderEntries(); };
    wrap.appendChild(b);
  }
}

function sortItems(items) {
  return items.slice().sort((a, b) => {
    if (state.sort === 'size') return b.size - a.size;
    if (state.sort === 'mtime') return b.mtime - a.mtime;
    return a.name.toLowerCase().localeCompare(b.name.toLowerCase());
  });
}

function renderBulk() {
  const n = state.selected.size;
  $('bulkBar').classList.toggle('show', n > 0);
  $('bulkCount').textContent = n + ' selected';
}

function tagFor(e) {
  const map = { photos: 'IMG', videos: 'VID', text: 'TXT', audio: 'AUD', docs: 'DOC', other: 'FILE' };
  return map[e.category] || 'FILE';
}

function openEntry(e, mediaPool) {
  if (e.is_dir) {
    state.dir = e.rel_path;
    state.cat = 'all';
    loadList();
    return;
  }
  if (e.editable) {
    openEditor(e);
    return;
  }
  if (e.category === 'photos' || e.category === 'videos' || e.category === 'audio') {
    const pool = mediaPool && mediaPool.length ? mediaPool : state.entries.filter((x) => !x.is_dir && (x.category === 'photos' || x.category === 'videos' || x.category === 'audio'));
    state.mediaList = pool;
    state.mediaIdx = Math.max(0, pool.findIndex((x) => x.rel_path === e.rel_path));
    renderMedia();
    showModal('mediaModal');
    return;
  }
  window.open(fileUrl(e.rel_path, false), '_blank');
}

function makeChk(e, host, cls) {
  const c = document.createElement('input');
  c.type = 'checkbox';
  c.className = cls;
  c.checked = state.selected.has(e.rel_path);
  c.onclick = (ev) => {
    ev.stopPropagation();
    if (c.checked) state.selected.add(e.rel_path);
    else state.selected.delete(e.rel_path);
    host.classList.toggle('sel', c.checked);
    renderBulk();
  };
  return c;
}

function makeFolderTile(e) {
  const tile = document.createElement('div');
  tile.className = 'folder-tile' + (state.selected.has(e.rel_path) ? ' sel' : '');
  tile.onclick = () => openEntry(e);

  const top = document.createElement('div');
  top.className = 'folder-top';
  top.innerHTML = FOLDER_SVG;
  const more = document.createElement('div');
  more.className = 'folder-more';
  const ren = document.createElement('button');
  ren.type = 'button';
  ren.textContent = 'Ren';
  ren.onclick = (ev) => { ev.stopPropagation(); promptRename(e); };
  const del = document.createElement('button');
  del.type = 'button';
  del.textContent = 'Del';
  del.onclick = (ev) => { ev.stopPropagation(); deletePaths([e.rel_path]); };
  more.appendChild(ren);
  more.appendChild(del);
  top.appendChild(more);
  tile.appendChild(top);

  const name = document.createElement('div');
  name.className = 'folder-name';
  name.textContent = e.name;
  tile.appendChild(name);

  const meta = document.createElement('div');
  meta.className = 'folder-meta';
  const n = e.item_count || 0;
  meta.textContent = n === 1 ? '1 item' : n + ' items';
  tile.appendChild(meta);
  return tile;
}

function makePin(e, pool) {
  const pin = document.createElement('div');
  pin.className = 'pin' + (state.selected.has(e.rel_path) ? ' sel' : '');
  pin.onclick = () => openEntry(e, pool);
  pin.appendChild(makeChk(e, pin, 'chk pin-chk'));
  if (e.category === 'photos') {
    const img = document.createElement('img');
    img.src = fileUrl(e.rel_path, false);
    img.loading = 'lazy';
    img.alt = e.name;
    pin.appendChild(img);
  } else {
    const pill = document.createElement('span');
    pill.className = 'play-pill';
    pill.textContent = 'VIDEO';
    const vid = document.createElement('video');
    vid.src = fileUrl(e.rel_path, false);
    vid.preload = 'metadata';
    vid.muted = true;
    vid.playsInline = true;
    vid.onloadeddata = () => { pill.textContent = 'PLAY'; };
    vid.onerror = () => {
      vid.remove();
      const fb = document.createElement('div');
      fb.className = 'pin-fallback';
      fb.textContent = 'VIDEO';
      pin.appendChild(fb);
    };
    pin.appendChild(vid);
    pin.appendChild(pill);
  }
  return pin;
}

function makeFileRow(e, mediaPool) {
  const row = document.createElement('div');
  row.className = 'frow' + (state.selected.has(e.rel_path) ? ' sel' : '');
  row.appendChild(makeChk(e, row, 'lchk'));
  const tag = document.createElement('span');
  tag.className = 'ftag';
  tag.textContent = tagFor(e);
  row.appendChild(tag);

  const name = document.createElement('div');
  name.className = 'fname';
  name.textContent = e.name;
  name.onclick = () => openEntry(e, mediaPool);
  row.appendChild(name);

  const info = document.createElement('div');
  info.className = 'finfo';
  info.textContent = fmtBytes(e.size);
  row.appendChild(info);

  const acts = document.createElement('div');
  acts.className = 'facts';
  const dl = document.createElement('a');
  dl.href = fileUrl(e.rel_path, true);
  dl.download = e.name;
  dl.textContent = 'Download';
  acts.appendChild(dl);
  const ren = document.createElement('button');
  ren.type = 'button';
  ren.textContent = 'Rename';
  ren.onclick = () => promptRename(e);
  acts.appendChild(ren);
  const mv = document.createElement('button');
  mv.type = 'button';
  mv.textContent = 'Move';
  mv.onclick = () => openMove([e.rel_path]);
  acts.appendChild(mv);
  const del = document.createElement('button');
  del.type = 'button';
  del.textContent = 'Delete';
  del.onclick = () => deletePaths([e.rel_path]);
  acts.appendChild(del);
  row.appendChild(acts);
  return row;
}

function renderEntries() {
  const wrap = $('content');
  wrap.innerHTML = '';
  $('btnView').textContent = state.view === 'masonry' ? 'List' : 'Gallery';
  const q = state.q.trim().toLowerCase();
  const dirs = sortItems(state.entries.filter((e) => e.is_dir && state.cat === 'all' && (!q || e.name.toLowerCase().includes(q))));
  const files = sortItems(state.entries.filter((e) => !e.is_dir && (state.cat === 'all' || e.category === state.cat) && (!q || e.name.toLowerCase().includes(q))));

  if (!dirs.length && !files.length) {
    const empty = document.createElement('div');
    empty.className = 'empty';
    empty.textContent = q ? 'No matches.' : 'Empty folder. Upload files, create a note, or paste with Ctrl+V.';
    wrap.appendChild(empty);
    return;
  }

  if (dirs.length) {
    if (files.length || !state.dir) {
      const h = document.createElement('div');
      h.className = 'sec-label';
      h.textContent = 'Folders';
      wrap.appendChild(h);
    }
    const grid = document.createElement('div');
    grid.className = 'folders-grid';
    for (const d of dirs) grid.appendChild(makeFolderTile(d));
    wrap.appendChild(grid);
  }

  if (files.length) {
    const media = files.filter((e) => e.category === 'photos' || e.category === 'videos');
    const other = files.filter((e) => e.category !== 'photos' && e.category !== 'videos');
    const audioPool = files.filter((e) => e.category === 'photos' || e.category === 'videos' || e.category === 'audio');

    if (state.view === 'masonry') {
      if (media.length) {
        if (dirs.length) {
          const h = document.createElement('div');
          h.className = 'sec-label';
          h.textContent = 'Media';
          wrap.appendChild(h);
        }
        const m = document.createElement('div');
        m.className = 'masonry';
        for (const e of media) m.appendChild(makePin(e, media));
        wrap.appendChild(m);
      }
      if (other.length) {
        if (dirs.length || media.length) {
          const h = document.createElement('div');
          h.className = 'sec-label';
          h.textContent = 'Files';
          wrap.appendChild(h);
        }
        const box = document.createElement('div');
        box.className = 'file-list';
        for (const e of other) box.appendChild(makeFileRow(e, audioPool));
        wrap.appendChild(box);
      }
    } else {
      if (dirs.length) {
        const h = document.createElement('div');
        h.className = 'sec-label';
        h.textContent = 'Files';
        wrap.appendChild(h);
      }
      const box = document.createElement('div');
      box.className = 'file-list';
      for (const e of files) box.appendChild(makeFileRow(e, audioPool));
      wrap.appendChild(box);
    }
  }
}

async function openEditor(entry) {
  if (entry) {
    const r = await fetch('/api/read?path=' + encodeURIComponent(entry.rel_path));
    if (!r.ok) {
      toast('Cannot read file (max 2 MiB)');
      return;
    }
    const text = await r.text();
    state.editorOriginal = entry.rel_path;
    $('edTitle').textContent = entry.name;
    $('edName').value = entry.name;
    $('edName').disabled = true;
    $('edText').value = text;
  } else {
    state.editorOriginal = null;
    $('edTitle').textContent = 'New note';
    $('edName').value = 'note-' + stampNow() + '.txt';
    $('edName').disabled = false;
    $('edText').value = '';
  }
  showModal('editorModal');
  setTimeout(() => $('edText').focus(), 40);
}

async function saveEditor() {
  let targetDir = state.dir;
  let name = $('edName').value.trim();
  if (state.editorOriginal) {
    const idx = state.editorOriginal.lastIndexOf('/');
    targetDir = idx >= 0 ? state.editorOriginal.slice(0, idx) : '';
    name = idx >= 0 ? state.editorOriginal.slice(idx + 1) : state.editorOriginal;
  } else {
    if (!name) {
      toast('Enter a file name');
      return;
    }
    if (!name.includes('.')) name += '.txt';
  }
  const r = await fetch('/api/write?dir=' + encodeURIComponent(targetDir) + '&name=' + encodeURIComponent(name), {
    method: 'POST',
    body: $('edText').value
  });
  if (!r.ok) {
    toast('Save failed');
    return;
  }
  hideModal('editorModal');
  toast('Saved ' + name);
  loadList();
}

$('edSave').onclick = saveEditor;
document.addEventListener('keydown', (ev) => {
  if ($('editorModal').classList.contains('show') && (ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 's') {
    ev.preventDefault();
    saveEditor();
  }
  if ($('mediaModal').classList.contains('show')) {
    if (ev.key === 'ArrowLeft') stepMedia(-1);
    if (ev.key === 'ArrowRight') stepMedia(1);
    if (ev.key === 'Escape') hideModal('mediaModal');
  }
  if (ev.key === 'Escape') {
    hideModal('editorModal');
    hideModal('moveModal');
  }
});

function renderMedia() {
  const e = state.mediaList[state.mediaIdx];
  if (!e) return;
  $('mdTitle').textContent = e.name;
  $('mdMeta').textContent = fmtBytes(e.size) + '  ·  ' + fmtDate(e.mtime) + '  ·  ' + (state.mediaIdx + 1) + ' of ' + state.mediaList.length;
  $('mdDl').href = fileUrl(e.rel_path, true);
  $('mdDl').download = e.name;
  $('mdPrev').disabled = state.mediaList.length < 2;
  $('mdNext').disabled = state.mediaList.length < 2;
  const body = $('mdBody');
  body.innerHTML = '';
  if (e.category === 'photos') {
    const img = document.createElement('img');
    img.className = 'viewer-img';
    img.src = fileUrl(e.rel_path, false);
    body.appendChild(img);
  } else if (e.category === 'videos') {
    const v = document.createElement('video');
    v.className = 'viewer-vid';
    v.src = fileUrl(e.rel_path, false);
    v.controls = true;
    v.autoplay = true;
    body.appendChild(v);
  } else if (e.category === 'audio') {
    const a = document.createElement('audio');
    a.className = 'viewer-aud';
    a.src = fileUrl(e.rel_path, false);
    a.controls = true;
    a.autoplay = true;
    body.appendChild(a);
  }
  $('mdRen').onclick = () => { hideModal('mediaModal'); promptRename(e); };
  $('mdMov').onclick = () => { hideModal('mediaModal'); openMove([e.rel_path]); };
  $('mdDel').onclick = async () => {
    const ok = await deletePaths([e.rel_path]);
    if (ok) hideModal('mediaModal');
  };
}

function stepMedia(delta) {
  if (state.mediaList.length < 2) return;
  state.mediaIdx = (state.mediaIdx + delta + state.mediaList.length) % state.mediaList.length;
  renderMedia();
}
$('mdPrev').onclick = () => stepMedia(-1);
$('mdNext').onclick = () => stepMedia(1);

async function promptRename(e) {
  const next = prompt('Rename "' + e.name + '" to:', e.name);
  if (!next || next.trim() === '' || next.trim() === e.name) return;
  const r = await fetch('/api/rename?path=' + encodeURIComponent(e.rel_path) + '&name=' + encodeURIComponent(next.trim()), {
    method: 'POST'
  });
  if (!r.ok) {
    toast('Rename failed');
    return;
  }
  toast('Renamed');
  loadList();
}

function openMove(paths) {
  state.movePaths = paths;
  const sel = $('mvTarget');
  sel.innerHTML = '';
  for (const f of state.folders) {
    const opt = document.createElement('option');
    opt.value = f;
    opt.textContent = f ? '/' + f : 'Home (/)';
    if (f === state.dir) opt.selected = true;
    sel.appendChild(opt);
  }
  $('mvTitle').textContent = 'Move ' + paths.length + ' item(s)';
  showModal('moveModal');
}

$('mvConfirm').onclick = async () => {
  const dest = $('mvTarget').value;
  let moved = 0;
  for (const p of state.movePaths) {
    const r = await fetch('/api/move?path=' + encodeURIComponent(p) + '&dest=' + encodeURIComponent(dest), { method: 'POST' });
    if (r.ok) moved++;
  }
  hideModal('moveModal');
  toast('Moved ' + moved + ' item(s)');
  loadList();
};

async function deletePaths(paths) {
  if (!paths.length) return false;
  const msg = paths.length === 1 ? 'Delete ' + paths[0] + '?' : 'Delete ' + paths.length + ' selected items?';
  if (!confirm(msg)) return false;
  let okCount = 0;
  for (const p of paths) {
    const r = await fetch('/delete?path=' + encodeURIComponent(p), { method: 'POST' });
    if (r.ok) okCount++;
  }
  toast('Deleted ' + okCount + ' item(s)');
  await loadList();
  return okCount > 0;
}

function uploadFiles(files, customMsg) {
  if (!files || !files.length) return;
  const box = $('uploadBox');
  const label = $('uploadLabel');
  const stat = $('uploadStat');
  const bar = $('uploadBar');
  box.classList.add('show');
  let idx = 0;
  function next() {
    if (idx >= files.length) {
      box.classList.remove('show');
      bar.style.width = '0%';
      toast(customMsg || ('Uploaded ' + files.length + ' file(s)'));
      loadList();
      return;
    }
    const f = files[idx++];
    const start = Date.now();
    label.textContent = 'Uploading (' + idx + '/' + files.length + ') ' + f.name;
    const xhr = new XMLHttpRequest();
    xhr.open('POST', '/upload?dir=' + encodeURIComponent(state.dir) + '&name=' + encodeURIComponent(f.name));
    xhr.upload.onprogress = (ev) => {
      if (ev.lengthComputable) {
        const pct = Math.round((ev.loaded / ev.total) * 100);
        const secs = Math.max(0.1, (Date.now() - start) / 1000);
        stat.textContent = pct + '% · ' + fmtBytes(Math.round(ev.loaded / secs)) + '/s';
        bar.style.width = pct + '%';
      }
    };
    xhr.onload = () => {
      if (xhr.status >= 200 && xhr.status < 300) next();
      else {
        box.classList.remove('show');
        toast('Upload failed: ' + f.name);
        loadList();
      }
    };
    xhr.onerror = () => {
      box.classList.remove('show');
      toast('Upload error: ' + f.name);
    };
    xhr.send(f);
  }
  next();
}

window.addEventListener('paste', async (e) => {
  const tag = document.activeElement ? document.activeElement.tagName.toLowerCase() : '';
  if (tag === 'input' || tag === 'textarea' || (document.activeElement && document.activeElement.isContentEditable)) {
    return;
  }
  const cd = e.clipboardData;
  if (!cd) return;
  const collected = [];
  if (cd.items && cd.items.length) {
    for (const item of cd.items) {
      if (item.kind === 'file') {
        const f = item.getAsFile();
        if (f) {
          let name = f.name;
          if (!name || name === 'image.png' || name === 'blob') {
            const sub = (f.type.split('/')[1] || 'bin').replace(/[^a-z0-9]/gi, '').toLowerCase();
            name = 'paste-' + stampNow() + '-' + (collected.length + 1) + '.' + (sub === 'jpeg' ? 'jpg' : sub);
          }
          collected.push(new File([f], name, { type: f.type }));
        }
      }
    }
  } else if (cd.files && cd.files.length) {
    for (const f of cd.files) collected.push(f);
  }
  if (collected.length) {
    e.preventDefault();
    uploadFiles(collected, 'Pasted ' + collected.length + ' file(s)');
    return;
  }
  const txt = cd.getData('text/plain');
  if (txt && txt.trim()) {
    e.preventDefault();
    const fname = 'paste-' + stampNow() + '.txt';
    const r = await fetch('/api/write?dir=' + encodeURIComponent(state.dir) + '&name=' + encodeURIComponent(fname), {
      method: 'POST',
      body: txt
    });
    if (r.ok) {
      toast('Pasted text saved as ' + fname);
      loadList();
    } else {
      toast('Paste save failed');
    }
  }
});

$('btnUpload').onclick = () => $('filePick').click();
$('filePick').onchange = (e) => {
  uploadFiles(Array.from(e.target.files || []));
  e.target.value = '';
};
$('btnNewNote').onclick = () => openEditor(null);
$('btnNewFolder').onclick = async () => {
  const n = prompt('New folder name:');
  if (!n || !n.trim()) return;
  const r = await fetch('/mkdir?dir=' + encodeURIComponent(state.dir) + '&name=' + encodeURIComponent(n.trim()), { method: 'POST' });
  if (r.ok) { toast('Folder created'); loadList(); }
  else toast('Failed to create folder');
};
$('btnView').onclick = () => {
  state.view = state.view === 'masonry' ? 'list' : 'masonry';
  localStorage.setItem('ks_view', state.view);
  renderEntries();
};
$('search').oninput = (e) => { state.q = e.target.value; renderEntries(); };
$('sort').onchange = (e) => { state.sort = e.target.value; renderEntries(); };
$('bulkMove').onclick = () => openMove(Array.from(state.selected));
$('bulkDel').onclick = () => deletePaths(Array.from(state.selected));
$('bulkClear').onclick = () => { state.selected.clear(); renderEntries(); renderBulk(); };

let dragDepth = 0;
window.addEventListener('dragenter', (e) => {
  e.preventDefault();
  dragDepth++;
  $('dropzone').classList.add('show');
});
window.addEventListener('dragover', (e) => e.preventDefault());
window.addEventListener('dragleave', (e) => {
  e.preventDefault();
  dragDepth = Math.max(0, dragDepth - 1);
  if (dragDepth === 0) $('dropzone').classList.remove('show');
});
window.addEventListener('drop', (e) => {
  e.preventDefault();
  dragDepth = 0;
  $('dropzone').classList.remove('show');
  if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length) {
    uploadFiles(Array.from(e.dataTransfer.files));
  }
});

loadList();
</script>
</body>
</html>
"##;

fn handle_client(stream: TcpStream, root: &Path) {
    let mut reader = match stream.try_clone() {
        Ok(s) => BufReader::new(s),
        Err(_) => return,
    };
    let mut stream = stream;
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let (path_part, query) = target.split_once('?').unwrap_or((target, ""));
    let mut content_length = 0u64;
    let mut range_hdr: Option<String> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            if kl == "content-length" {
                content_length = v.trim().parse::<u64>().unwrap_or(0);
            } else if kl == "range" {
                range_hdr = Some(v.trim().to_string());
            }
        }
    }
    match (method, path_part) {
        ("GET", "/health") => send_response(&mut stream, "200 OK", "text/plain", b"ok"),
        ("GET", "/") => {
            send_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                INDEX_HTML.as_bytes(),
            );
        }
        ("GET", "/api/list") => {
            let rel_raw = query_param(query, "dir").unwrap_or_default();
            let Some(rel) = sanitize_rel_path(&rel_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad path");
                return;
            };
            let Some(full) = safe_join(root, &rel) else {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not found");
                return;
            };
            if !full.is_dir() {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not a dir");
                return;
            }
            let payload = build_list_response(root, &rel);
            send_json(&mut stream, "200 OK", &payload);
        }
        ("GET", "/api/read") => {
            let rel_raw = query_param(query, "path").unwrap_or_default();
            let Some(rel) = sanitize_rel_path(&rel_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad path");
                return;
            };
            let Some(full) = safe_join(root, &rel) else {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not found");
                return;
            };
            if !full.is_file() {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not a file");
                return;
            }
            let Ok(meta) = fs::metadata(&full) else {
                send_response(&mut stream, "500 Internal Server Error", "text/plain", b"stat failed");
                return;
            };
            if meta.len() > MAX_TEXT_READ_BYTES {
                send_response(&mut stream, "413 Payload Too Large", "text/plain", b"too large");
                return;
            }
            let Ok(bytes) = fs::read(&full) else {
                send_response(&mut stream, "500 Internal Server Error", "text/plain", b"read failed");
                return;
            };
            send_response(&mut stream, "200 OK", "text/plain; charset=utf-8", &bytes);
        }
        ("POST", "/api/write") => {
            let dir_raw = query_param(query, "dir").unwrap_or_default();
            let name_raw = query_param(query, "name").unwrap_or_default();
            let Some(dir_rel) = sanitize_rel_path(&dir_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad dir");
                return;
            };
            let Some(name_rel) = sanitize_rel_path(&name_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad name");
                return;
            };
            let Some(file_name) = name_rel.file_name().and_then(|s| s.to_str()) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"missing name");
                return;
            };
            let target_rel = if dir_rel.as_os_str().is_empty() {
                PathBuf::from(file_name)
            } else {
                dir_rel.join(file_name)
            };
            let Some(target) = safe_join(root, &target_rel) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad target");
                return;
            };
            let Some(body) = read_body_limited(&mut reader, content_length, MAX_TEXT_WRITE_BYTES)
            else {
                send_response(&mut stream, "413 Payload Too Large", "text/plain", b"too large");
                return;
            };
            if let Some(parent) = target.parent()
                && !parent.exists()
            {
                send_response(&mut stream, "404 Not Found", "text/plain", b"dir missing");
                return;
            }
            if fs::write(&target, body).is_ok() {
                send_response(&mut stream, "200 OK", "text/plain", b"ok");
            } else {
                send_response(&mut stream, "500 Internal Server Error", "text/plain", b"write failed");
            }
        }
        ("POST", "/api/rename") => {
            let path_raw = query_param(query, "path").unwrap_or_default();
            let name_raw = query_param(query, "name").unwrap_or_default();
            let Some(rel) = sanitize_rel_path(&path_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad path");
                return;
            };
            let Some(name_rel) = sanitize_rel_path(&name_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad name");
                return;
            };
            if rel.as_os_str().is_empty() {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"refusing root");
                return;
            }
            let Some(new_name) = name_rel.file_name().and_then(|s| s.to_str()) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"missing name");
                return;
            };
            let Some(src) = safe_join(root, &rel) else {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not found");
                return;
            };
            let Some(parent) = src.parent() else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad parent");
                return;
            };
            let dst = parent.join(new_name);
            if !dst.starts_with(root) || dst.exists() {
                send_response(&mut stream, "409 Conflict", "text/plain", b"target exists");
                return;
            }
            if fs::rename(&src, &dst).is_ok() {
                send_response(&mut stream, "200 OK", "text/plain", b"ok");
            } else {
                send_response(&mut stream, "500 Internal Server Error", "text/plain", b"rename failed");
            }
        }
        ("POST", "/api/move") => {
            let path_raw = query_param(query, "path").unwrap_or_default();
            let dest_raw = query_param(query, "dest").unwrap_or_default();
            let Some(rel) = sanitize_rel_path(&path_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad path");
                return;
            };
            let Some(dest_rel) = sanitize_rel_path(&dest_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad dest");
                return;
            };
            if rel.as_os_str().is_empty() {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"refusing root");
                return;
            }
            let Some(src) = safe_join(root, &rel) else {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not found");
                return;
            };
            let Some(dest_dir) = safe_join(root, &dest_rel) else {
                send_response(&mut stream, "404 Not Found", "text/plain", b"dest missing");
                return;
            };
            if !dest_dir.is_dir() || dest_dir.starts_with(&src) {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"invalid dest");
                return;
            }
            let Some(file_name) = src.file_name().and_then(|s| s.to_str()) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad name");
                return;
            };
            let dst = unique_path(&dest_dir, file_name);
            if !dst.starts_with(root) {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad target");
                return;
            }
            if fs::rename(&src, &dst).is_ok() {
                send_response(&mut stream, "200 OK", "text/plain", b"ok");
            } else {
                send_response(&mut stream, "500 Internal Server Error", "text/plain", b"move failed");
            }
        }
        ("GET", p) if p.starts_with("/file/") => {
            let Some(rel) = sanitize_rel_path(&p[6..]) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad path");
                return;
            };
            let Some(full) = safe_join(root, &rel) else {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not found");
                return;
            };
            if !full.is_file() {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not a file");
                return;
            }
            let dl = query_param(query, "dl").as_deref() == Some("1");
            serve_file(&mut stream, &full, range_hdr.as_deref(), dl);
        }
        ("POST", "/upload") => {
            let dir_raw = query_param(query, "dir").unwrap_or_default();
            let name_raw = query_param(query, "name").unwrap_or_default();
            let Some(dir_rel) = sanitize_rel_path(&dir_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad dir");
                return;
            };
            let Some(name_rel) = sanitize_rel_path(&name_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad name");
                return;
            };
            let Some(file_name) = name_rel.file_name().and_then(|s| s.to_str()) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"missing name");
                return;
            };
            let Some(dir_full) = safe_join(root, &dir_rel) else {
                send_response(&mut stream, "404 Not Found", "text/plain", b"dir missing");
                return;
            };
            if !dir_full.is_dir() {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not a dir");
                return;
            }
            let dst = unique_path(&dir_full, file_name);
            let Ok(mut out) = File::create(&dst) else {
                send_response(&mut stream, "500 Internal Server Error", "text/plain", b"create failed");
                return;
            };
            let mut left = content_length;
            let mut buf = [0u8; 65536];
            while left > 0 {
                let to_read = (left as usize).min(buf.len());
                let Ok(n) = reader.read(&mut buf[..to_read]) else {
                    let _ = fs::remove_file(&dst);
                    send_response(&mut stream, "500 Internal Server Error", "text/plain", b"read failed");
                    return;
                };
                if n == 0 {
                    let _ = fs::remove_file(&dst);
                    send_response(&mut stream, "400 Bad Request", "text/plain", b"incomplete upload");
                    return;
                }
                if out.write_all(&buf[..n]).is_err() {
                    let _ = fs::remove_file(&dst);
                    send_response(&mut stream, "500 Internal Server Error", "text/plain", b"write failed");
                    return;
                }
                left -= n as u64;
            }
            send_response(&mut stream, "200 OK", "text/plain", b"ok");
        }
        ("POST", "/mkdir") => {
            let dir_raw = query_param(query, "dir").unwrap_or_default();
            let name_raw = query_param(query, "name").unwrap_or_default();
            let Some(dir_rel) = sanitize_rel_path(&dir_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad dir");
                return;
            };
            let Some(name_rel) = sanitize_rel_path(&name_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad name");
                return;
            };
            if name_rel.as_os_str().is_empty() {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"empty name");
                return;
            }
            let target_rel = if dir_rel.as_os_str().is_empty() {
                name_rel
            } else {
                dir_rel.join(name_rel)
            };
            let Some(target) = safe_join(root, &target_rel) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad target");
                return;
            };
            if fs::create_dir_all(&target).is_ok() {
                send_response(&mut stream, "200 OK", "text/plain", b"ok");
            } else {
                send_response(&mut stream, "500 Internal Server Error", "text/plain", b"mkdir failed");
            }
        }
        ("POST", "/delete") => {
            let path_raw = query_param(query, "path").unwrap_or_default();
            let Some(rel) = sanitize_rel_path(&path_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad path");
                return;
            };
            if rel.as_os_str().is_empty() {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"refusing root");
                return;
            }
            let Some(full) = safe_join(root, &rel) else {
                send_response(&mut stream, "404 Not Found", "text/plain", b"not found");
                return;
            };
            let ok = if full.is_dir() {
                fs::remove_dir_all(&full).is_ok()
            } else {
                fs::remove_file(&full).is_ok()
            };
            if ok {
                send_response(&mut stream, "200 OK", "text/plain", b"ok");
            } else {
                send_response(&mut stream, "500 Internal Server Error", "text/plain", b"delete failed");
            }
        }
        _ => send_response(&mut stream, "404 Not Found", "text/plain", b"not found"),
    }
}

fn ensure_default_folders(dir: &Path) {
    let is_empty = fs::read_dir(dir)
        .map(|mut rd| rd.next().is_none())
        .unwrap_or(false);
    if is_empty {
        for name in DEFAULT_FOLDERS {
            let _ = fs::create_dir_all(dir.join(name));
        }
    }
}

pub fn serve(dir: &Path, port: u16) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("Failed to create {}: {}", dir.display(), e))?;
    ensure_default_folders(dir);
    let canon_root = Arc::new(
        dir.canonicalize()
            .map_err(|e| format!("Failed to canonicalize {}: {}", dir.display(), e))?,
    );
    let addr = format!("0.0.0.0:{}", port);
    let listener =
        TcpListener::bind(&addr).map_err(|e| format!("Failed to bind {}: {}", addr, e))?;
    println!(
        "kyokai-storage serving {} on http://{}",
        canon_root.display(),
        addr
    );
    for incoming in listener.incoming().flatten() {
        let root = canon_root.clone();
        thread::spawn(move || handle_client(incoming, &root));
    }
    Ok(())
}

fn default_archive_name() -> String {
    let date_tag = Command::new("date")
        .args(["-u", "+%Y%m%d"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs().to_string())
                .unwrap_or_else(|_| "backup".to_string())
        });
    format!("kyokai-storage-{}.tar.zst", date_tag)
}

fn resolve_abs(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        env::current_dir()
            .map(|cwd| cwd.join(path))
            .map_err(|e| format!("Failed to read cwd: {}", e))
    }
}

pub fn pack_storage(dir: &Path, out_arg: Option<&Path>) -> Result<String, String> {
    if !dir.is_dir() {
        return Err(format!("Storage directory not found: {}", dir.display()));
    }
    let out_rel = out_arg
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(default_archive_name()));
    let out_abs = resolve_abs(&out_rel)?;
    let status = Command::new("tar")
        .args(["--zstd", "-cf"])
        .arg(&out_abs)
        .arg("-C")
        .arg(dir)
        .arg(".")
        .status()
        .map_err(|e| format!("Failed to run tar: {}", e))?;
    if !status.success() {
        return Err("tar pack failed (ensure tar and zstd are installed)".to_string());
    }
    let (files, raw_bytes) = dir_stats(dir);
    let arc_bytes = fs::metadata(&out_abs).map(|m| m.len()).unwrap_or(0);
    let display_name = out_rel.display();
    Ok(format!(
        "Packed {} file(s) ({} -> {}) to {}\nRestore on another PC:\n  sudo kyokai-storage unpack {}\n",
        files,
        format_bytes(raw_bytes),
        format_bytes(arc_bytes),
        out_abs.display(),
        display_name
    ))
}

pub fn unpack_storage(archive: &Path, dir: &Path) -> Result<String, String> {
    if !archive.is_file() {
        return Err(format!("Archive not found: {}", archive.display()));
    }
    let arc_abs = resolve_abs(archive)?;
    let list_out = Command::new("tar")
        .args(["--zstd", "-tf"])
        .arg(&arc_abs)
        .output()
        .map_err(|e| format!("Failed to inspect archive: {}", e))?;
    if !list_out.status.success() {
        return Err("Archive check failed (invalid tar.zst archive?)".to_string());
    }
    validate_archive_entries(&String::from_utf8_lossy(&list_out.stdout))?;
    fs::create_dir_all(dir).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            format!("Permission denied creating {} (run with sudo)", dir.display())
        } else {
            format!("Failed to create {}: {}", dir.display(), e)
        }
    })?;
    let status = Command::new("tar")
        .args(["--zstd", "--no-same-owner", "-xf"])
        .arg(&arc_abs)
        .arg("-C")
        .arg(dir)
        .status()
        .map_err(|e| format!("Failed to extract archive: {}", e))?;
    if !status.success() {
        return Err(format!(
            "Failed to unpack into {} (check permissions or run with sudo)",
            dir.display()
        ));
    }
    let (files, bytes) = dir_stats(dir);
    Ok(format!(
        "Unpacked into {} ({} file(s), {})\n",
        dir.display(),
        files,
        format_bytes(bytes)
    ))
}

fn dir_stats(dir: &Path) -> (usize, u64) {
    let mut files = 0usize;
    let mut bytes = 0u64;
    let Ok(rd) = fs::read_dir(dir) else {
        return (0, 0);
    };
    for e in rd.flatten() {
        let Ok(meta) = e.metadata() else {
            continue;
        };
        if meta.is_dir() {
            let (f, b) = dir_stats(&e.path());
            files += f;
            bytes += b;
        } else if meta.is_file() {
            files += 1;
            bytes += meta.len();
        }
    }
    (files, bytes)
}

fn lan_ipv4_addrs() -> Vec<String> {
    let Ok(out) = Command::new("ip")
        .args(["-4", "-o", "addr", "show", "scope", "global"])
        .output()
    else {
        return Vec::new();
    };
    let mut ips = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if let Some(pos) = tokens.iter().position(|t| *t == "inet")
            && let Some(cidr) = tokens.get(pos + 1)
            && let Some(ip) = cidr.split('/').next()
        {
            ips.push(ip.to_string());
        }
    }
    ips
}

pub fn status_text(dir: &Path, port: u16) -> String {
    let svc = Command::new("systemctl")
        .args(["is-active", STORAGE_SERVICE])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let enabled = Command::new("systemctl")
        .args(["is-enabled", STORAGE_SERVICE])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "disabled".to_string());
    let (files, bytes) = dir_stats(dir);
    let mut out = String::new();
    out.push_str("kyokai-storage\n");
    out.push_str(&format!("  service : {} ({})\n", svc, enabled));
    out.push_str(&format!("  folder  : {} (~/Storage)\n", dir.display()));
    out.push_str(&format!("  files   : {} ({})\n", files, format_bytes(bytes)));
    let ips = lan_ipv4_addrs();
    if ips.is_empty() {
        out.push_str(&format!("  url     : http://127.0.0.1:{}\n", port));
    } else {
        for ip in ips {
            out.push_str(&format!("  url     : http://{}:{}\n", ip, port));
        }
    }
    out
}

pub fn update_nftables_rule(enable: bool) {
    let conf_path = Path::new("/etc/nftables.conf");
    let Ok(raw) = fs::read_to_string(conf_path) else {
        return;
    };
    let has_rule = raw.contains("tcp dport 8090 accept");
    if enable && !has_rule {
        let mut lines = Vec::new();
        let mut inserted = false;
        for line in raw.lines() {
            lines.push(line.to_string());
            if !inserted && line.contains("udp dport 546 accept") {
                lines.push(format!("        {}", NFT_STORAGE_RULE));
                inserted = true;
            }
        }
        if inserted {
            let _ = fs::write(conf_path, lines.join("\n") + "\n");
            let _ = Command::new("nft")
                .args(["-f", "/etc/nftables.conf"])
                .output();
        }
    } else if !enable && has_rule {
        let filtered: Vec<&str> = raw
            .lines()
            .filter(|l| !l.contains("tcp dport 8090 accept"))
            .collect();
        let _ = fs::write(conf_path, filtered.join("\n") + "\n");
        let _ = Command::new("nft")
            .args(["-f", "/etc/nftables.conf"])
            .output();
    }
}

use serde::Serialize;
use std::collections::BTreeMap;
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use kyokai_installer::patch_nftables_storage_rule;
pub const DEFAULT_STORAGE_DIR: &str = "/srv/kyokai-storage";
pub const DEFAULT_STORAGE_PORT: u16 = 8090;
pub const STORAGE_SERVICE: &str = "kyokai-storage.service";
pub const TOKEN_ETC_PATH: &str = "/etc/kyokai/storage.token";
const MAX_TEXT_READ_BYTES: u64 = 2 * 1024 * 1024;
const MAX_TEXT_WRITE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_UPLOAD_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MAX_HEADER_LINE_BYTES: usize = 8 * 1024;
const MAX_HEADERS: usize = 64;
const MAX_CONCURRENT_CONNS: usize = 64;
const DEFAULT_FOLDERS: [&str; 4] = ["Photos", "Videos", "Notes", "Docs"];
const INDEX_HTML: &str = include_str!("storage_ui.html");
const LOGIN_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Storage Login</title>
<style>
*{box-sizing:border-box}
body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0b0b0b;color:#ededed;font:14px/1.5 system-ui,-apple-system,"Segoe UI",sans-serif;padding:20px}
form{width:min(340px,100%);background:#141416;border-radius:16px;padding:24px;display:flex;flex-direction:column;gap:12px}
h1{margin:0;font-size:19px;font-weight:650;color:#fff}
p{margin:0;font-size:13px;color:#8a8a8a}
input{font:14px ui-monospace,SFMono-Regular,monospace;color:#fff;background:#0b0b0b;border:none;border-radius:10px;padding:11px 12px;outline:none}
button{font:inherit;font-weight:600;background:#fff;color:#0b0b0b;border:none;border-radius:10px;padding:11px 14px;cursor:pointer}
.err{color:#f2a2a2;font-size:12.5px;min-height:16px}
</style>
</head>
<body>
<form id="f">
  <h1>Storage</h1>
  <p>Enter the access token from kyokai-storage token</p>
  <input id="t" type="password" placeholder="Access token" autocomplete="current-password" required>
  <div class="err" id="e"></div>
  <button type="submit">Unlock</button>
</form>
<script>
document.getElementById('f').addEventListener('submit', async (ev) => {
  ev.preventDefault();
  const tok = document.getElementById('t').value.trim();
  const r = await fetch('/api/login', { method: 'POST', body: tok });
  if (r.ok) { location.replace('/'); }
  else { document.getElementById('e').textContent = 'Invalid token'; }
});
</script>
</body>
</html>
"##;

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

fn percent_decode_inner(s: &str, plus_as_space: bool) -> String {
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
        } else if plus_as_space && bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn percent_decode_path(s: &str) -> String {
    percent_decode_inner(s, false)
}

pub fn percent_decode_query(s: &str) -> String {
    percent_decode_inner(s, true)
}

fn sanitize_rel_decoded(decoded: &str) -> Option<PathBuf> {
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

pub fn sanitize_rel_path(raw: &str) -> Option<PathBuf> {
    sanitize_rel_decoded(&percent_decode_path(raw))
}

pub fn sanitize_query_path(raw: &str) -> Option<PathBuf> {
    sanitize_rel_decoded(&percent_decode_query(raw))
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

pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn check_origin_matches_host(origin: Option<&str>, host: Option<&str>, sec_fetch_site: Option<&str>) -> bool {
    if let Some(sfs) = sec_fetch_site
        && sfs.trim().eq_ignore_ascii_case("cross-site")
    {
        return false;
    }
    let Some(orig) = origin.map(str::trim).filter(|s| !s.is_empty()) else {
        return true;
    };
    let Some(h) = host.map(str::trim).filter(|s| !s.is_empty()) else {
        return false;
    };
    let stripped = orig
        .strip_prefix("http://")
        .or_else(|| orig.strip_prefix("https://"))
        .unwrap_or(orig);
    let orig_host = stripped.split('/').next().unwrap_or("");
    orig_host.eq_ignore_ascii_case(h)
}

fn token_file_for(dir: &Path) -> PathBuf {
    let etc_tok = Path::new(TOKEN_ETC_PATH);
    if etc_tok.exists() && fs::read_to_string(etc_tok).is_ok() {
        return etc_tok.to_path_buf();
    }
    dir.join(".kyokai-token")
}

fn generate_random_token() -> Result<String, String> {
    let mut buf = [0u8; 16];
    let mut f = File::open("/dev/urandom")
        .map_err(|e| format!("Failed to open /dev/urandom: {}", e))?;
    f.read_exact(&mut buf)
        .map_err(|e| format!("Failed to read random token: {}", e))?;
    let mut out = String::with_capacity(32);
    for b in buf {
        out.push_str(&format!("{:02x}", b));
    }
    Ok(out)
}

pub fn load_or_create_token(dir: &Path) -> Result<String, String> {
    if let Ok(env_tok) = env::var("KYOKAI_STORAGE_TOKEN")
        && !env_tok.trim().is_empty()
    {
        return Ok(env_tok.trim().to_string());
    }
    let path = token_file_for(dir);
    if let Ok(existing) = fs::read_to_string(&path)
        && !existing.trim().is_empty()
    {
        return Ok(existing.trim().to_string());
    }
    let tok = generate_random_token()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create {}: {}", parent.display(), e))?;
    }
    fs::write(&path, format!("{}\n", tok))
        .map_err(|e| format!("Failed to write {}: {}", path.display(), e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = fs::metadata(&path) {
            let mut perms = meta.permissions();
            perms.set_mode(0o600);
            let _ = fs::set_permissions(&path, perms);
        }
        if path.parent() == Some(dir) && dir.exists() {
            let _ = Command::new("chown")
                .arg(format!("--reference={}", dir.display()))
                .arg(&path)
                .output();
        }
    }
    Ok(tok)
}

pub fn read_existing_token(dir: &Path) -> Option<String> {
    if let Ok(env_tok) = env::var("KYOKAI_STORAGE_TOKEN")
        && !env_tok.trim().is_empty()
    {
        return Some(env_tok.trim().to_string());
    }
    for candidate in [token_file_for(dir), dir.join(".kyokai-token"), PathBuf::from(TOKEN_ETC_PATH)] {
        if let Ok(s) = fs::read_to_string(candidate)
            && !s.trim().is_empty()
        {
            return Some(s.trim().to_string());
        }
    }
    None
}

fn cookie_value(cookie_hdr: &str, name: &str) -> Option<String> {
    for part in cookie_hdr.split(';') {
        if let Some((k, v)) = part.trim().split_once('=')
            && k.trim() == name
        {
            return Some(v.trim().to_string());
        }
    }
    None
}

fn is_authorized(
    expected_token: &str,
    cookie_hdr: Option<&str>,
    header_tok: Option<&str>,
    query_tok: Option<&str>,
) -> bool {
    if let Some(t) = header_tok
        && constant_time_eq(t.trim(), expected_token)
    {
        return true;
    }
    if let Some(t) = query_tok
        && constant_time_eq(t.trim(), expected_token)
    {
        return true;
    }
    if let Some(ch) = cookie_hdr
        && let Some(t) = cookie_value(ch, "ks_auth")
        && constant_time_eq(&t, expected_token)
    {
        return true;
    }
    false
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

pub fn mime_type_for(path: &Path) -> &'static str {
    match ext_lower(path).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "avif" => "image/avif",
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
        | "sh" | "py" | "rs" | "js" | "css" | "xml" | "html" | "htm" | "svg" | "svgz" => {
            "text/plain; charset=utf-8"
        }
        _ => "application/octet-stream",
    }
}

pub fn file_category(path: &Path, is_dir: bool) -> &'static str {
    if is_dir {
        return "folders";
    }
    match ext_lower(path).as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "avif" => "photos",
        "mp4" | "m4v" | "webm" | "mov" | "mkv" | "avi" => "videos",
        "mp3" | "ogg" | "opus" | "flac" | "wav" | "m4a" => "audio",
        "txt" | "md" | "log" | "csv" | "json" | "toml" | "yaml" | "yml" | "ini" | "conf"
        | "sh" | "py" | "rs" | "js" | "css" | "html" | "htm" | "xml" | "svg" | "svgz" => "text",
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
            return Some(percent_decode_query(v));
        }
    }
    None
}

fn sanitize_header_filename(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '"' | '\\' | '\r' | '\n' | '\0'))
        .collect()
}

fn send_response_extra(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    extra_headers: &str,
    body: &[u8],
) {
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nX-Content-Type-Options: nosniff\r\n{}Connection: close\r\nCache-Control: no-store\r\n\r\n",
        status,
        content_type,
        body.len(),
        extra_headers
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn send_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    send_response_extra(stream, status, content_type, "", body);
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
    let ext = ext_lower(path);
    let force_attach = download || matches!(ext.as_str(), "svg" | "svgz" | "html" | "htm");
    let mime = if force_attach && matches!(ext.as_str(), "svg" | "svgz" | "html" | "htm") {
        "application/octet-stream"
    } else {
        mime_type_for(path)
    };
    let disp = if force_attach {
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
    let csp = "Content-Security-Policy: default-src 'none'; sandbox\r\n";
    let header = if partial {
        format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Type: {}\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nAccept-Ranges: bytes\r\n{}{}{}X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
            mime, len, start, end, total, disp, csp, ""
        )
    } else {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\n{}{}X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
            mime, len, disp, csp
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

fn read_line_limited(reader: &mut BufReader<TcpStream>, max: usize) -> Option<String> {
    let mut buf = Vec::new();
    let n = reader.by_ref().take(max as u64).read_until(b'\n', &mut buf).ok()?;
    if n == 0 || (buf.len() >= max && !buf.ends_with(b"\n")) {
        return None;
    }
    Some(String::from_utf8_lossy(&buf).to_string())
}

fn read_body_limited(reader: &mut BufReader<TcpStream>, len: u64, max: u64) -> Option<Vec<u8>> {
    if len > max {
        return None;
    }
    let mut buf = vec![0u8; len as usize];
    reader.read_exact(&mut buf).ok()?;
    Some(buf)
}

fn handle_client(stream: TcpStream, root: &Path, expected_token: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let mut reader = match stream.try_clone() {
        Ok(s) => BufReader::new(s),
        Err(_) => return,
    };
    let mut stream = stream;
    let Some(request_line) = read_line_limited(&mut reader, MAX_HEADER_LINE_BYTES) else {
        return;
    };
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let (path_part, query) = target.split_once('?').unwrap_or((target, ""));
    let mut content_length = 0u64;
    let mut range_hdr: Option<String> = None;
    let mut host_hdr: Option<String> = None;
    let mut origin_hdr: Option<String> = None;
    let mut sfs_hdr: Option<String> = None;
    let mut cookie_hdr: Option<String> = None;
    let mut token_hdr: Option<String> = None;
    let mut is_chunked = false;
    let mut header_count = 0usize;
    loop {
        if header_count >= MAX_HEADERS {
            send_response(&mut stream, "431 Request Header Fields Too Large", "text/plain", b"too many headers");
            return;
        }
        let Some(line) = read_line_limited(&mut reader, MAX_HEADER_LINE_BYTES) else {
            return;
        };
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        header_count += 1;
        if let Some((k, v)) = trimmed.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match kl.as_str() {
                "content-length" => match val.parse::<u64>() {
                    Ok(n) => content_length = n,
                    Err(_) => {
                        send_response(&mut stream, "400 Bad Request", "text/plain", b"invalid content-length");
                        return;
                    }
                },
                "range" => range_hdr = Some(val.to_string()),
                "host" => host_hdr = Some(val.to_string()),
                "origin" => origin_hdr = Some(val.to_string()),
                "sec-fetch-site" => sfs_hdr = Some(val.to_string()),
                "cookie" => cookie_hdr = Some(val.to_string()),
                "x-kyokai-token" => token_hdr = Some(val.to_string()),
                "transfer-encoding" if val.to_ascii_lowercase().contains("chunked") => {
                    is_chunked = true;
                }
                _ => {}
            }
        }
    }
    if is_chunked {
        send_response(&mut stream, "501 Not Implemented", "text/plain", b"chunked transfer unsupported");
        return;
    }
    if method == "POST"
        && !check_origin_matches_host(origin_hdr.as_deref(), host_hdr.as_deref(), sfs_hdr.as_deref())
    {
        send_response(&mut stream, "403 Forbidden", "text/plain", b"csrf blocked");
        return;
    }
    let query_tok = query_param(query, "token");
    if method == "GET" && path_part == "/health" {
        send_response(&mut stream, "200 OK", "text/plain", b"ok");
        return;
    }
    if method == "POST" && path_part == "/api/login" {
        let Some(body) = read_body_limited(&mut reader, content_length, 512) else {
            send_response(&mut stream, "400 Bad Request", "text/plain", b"bad body");
            return;
        };
        let submitted = String::from_utf8_lossy(&body).trim().to_string();
        if constant_time_eq(&submitted, expected_token) {
            let ck = format!(
                "Set-Cookie: ks_auth={}; HttpOnly; SameSite=Strict; Path=/\r\n",
                expected_token
            );
            send_response_extra(&mut stream, "200 OK", "text/plain", &ck, b"ok");
        } else {
            send_response(&mut stream, "401 Unauthorized", "text/plain", b"invalid token");
        }
        return;
    }
    if method == "GET" && path_part == "/" {
        if let Some(ref qt) = query_tok
            && constant_time_eq(qt.trim(), expected_token)
        {
            let hdr = format!(
                "Set-Cookie: ks_auth={}; HttpOnly; SameSite=Strict; Path=/\r\nLocation: /\r\n",
                expected_token
            );
            send_response_extra(&mut stream, "302 Found", "text/plain", &hdr, b"redirect");
            return;
        }
        if is_authorized(expected_token, cookie_hdr.as_deref(), token_hdr.as_deref(), None) {
            send_response(&mut stream, "200 OK", "text/html; charset=utf-8", INDEX_HTML.as_bytes());
        } else {
            send_response(&mut stream, "200 OK", "text/html; charset=utf-8", LOGIN_HTML.as_bytes());
        }
        return;
    }
    if !is_authorized(
        expected_token,
        cookie_hdr.as_deref(),
        token_hdr.as_deref(),
        query_tok.as_deref(),
    ) {
        send_response(&mut stream, "401 Unauthorized", "text/plain", b"auth required");
        return;
    }

    match (method, path_part) {
        ("GET", "/api/list") => {
            let rel_raw = query_param(query, "dir").unwrap_or_default();
            let Some(rel) = sanitize_query_path(&rel_raw) else {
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
            let Some(rel) = sanitize_query_path(&rel_raw) else {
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
            let Some(dir_rel) = sanitize_query_path(&dir_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad dir");
                return;
            };
            let Some(name_rel) = sanitize_query_path(&name_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad name");
                return;
            };
            let Some(file_name) = name_rel.file_name().and_then(|s| s.to_str()) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"missing name");
                return;
            };
            if file_name.starts_with('.') {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"hidden file blocked");
                return;
            }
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
            let Some(rel) = sanitize_query_path(&path_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad path");
                return;
            };
            let Some(name_rel) = sanitize_query_path(&name_raw) else {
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
            if new_name.starts_with('.') {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"hidden file blocked");
                return;
            }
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
            let Some(rel) = sanitize_query_path(&path_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad path");
                return;
            };
            let Some(dest_rel) = sanitize_query_path(&dest_raw) else {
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
            if rel.file_name().and_then(|s| s.to_str()).is_some_and(|n| n.starts_with('.')) {
                send_response(&mut stream, "403 Forbidden", "text/plain", b"forbidden");
                return;
            }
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
            if content_length > MAX_UPLOAD_BYTES {
                send_response(&mut stream, "413 Payload Too Large", "text/plain", b"upload limit exceeded (2 GiB)");
                return;
            }
            let dir_raw = query_param(query, "dir").unwrap_or_default();
            let name_raw = query_param(query, "name").unwrap_or_default();
            let Some(dir_rel) = sanitize_query_path(&dir_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad dir");
                return;
            };
            let Some(name_rel) = sanitize_query_path(&name_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad name");
                return;
            };
            let Some(file_name) = name_rel.file_name().and_then(|s| s.to_str()) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"missing name");
                return;
            };
            if file_name.starts_with('.') {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"hidden file blocked");
                return;
            }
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
            let Some(dir_rel) = sanitize_query_path(&dir_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad dir");
                return;
            };
            let Some(name_rel) = sanitize_query_path(&name_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad name");
                return;
            };
            if name_rel.as_os_str().is_empty()
                || name_rel.file_name().and_then(|s| s.to_str()).is_some_and(|n| n.starts_with('.'))
            {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"invalid name");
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
            let Some(rel) = sanitize_query_path(&path_raw) else {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"bad path");
                return;
            };
            if rel.as_os_str().is_empty() {
                send_response(&mut stream, "400 Bad Request", "text/plain", b"refusing root");
                return;
            }
            if rel.file_name().and_then(|s| s.to_str()).is_some_and(|n| n.starts_with('.')) {
                send_response(&mut stream, "403 Forbidden", "text/plain", b"forbidden");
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
        .map(|rd| {
            !rd.flatten()
                .any(|e| !e.file_name().to_string_lossy().starts_with('.'))
        })
        .unwrap_or(false);
    if is_empty {
        for name in DEFAULT_FOLDERS {
            let _ = fs::create_dir_all(dir.join(name));
        }
    }
}

pub fn serve(dir: &Path, port: u16) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("Failed to create {}: {}", dir.display(), e))?;
    let token = Arc::new(load_or_create_token(dir)?);
    ensure_default_folders(dir);
    let canon_root = Arc::new(
        dir.canonicalize()
            .map_err(|e| format!("Failed to canonicalize {}: {}", dir.display(), e))?,
    );
    let addr = format!("0.0.0.0:{}", port);
    let listener =
        TcpListener::bind(&addr).map_err(|e| format!("Failed to bind {}: {}", addr, e))?;
    let active = Arc::new(AtomicUsize::new(0));
    println!(
        "kyokai-storage serving {} on http://{} (token required; see kyokai-storage token)",
        canon_root.display(),
        addr
    );
    for incoming in listener.incoming().flatten() {
        let cur = active.fetch_add(1, Ordering::SeqCst);
        if cur >= MAX_CONCURRENT_CONNS {
            active.fetch_sub(1, Ordering::SeqCst);
            let mut s = incoming;
            send_response(&mut s, "503 Service Unavailable", "text/plain", b"server busy");
            continue;
        }
        let root = canon_root.clone();
        let tok = token.clone();
        let counter = active.clone();
        thread::spawn(move || {
            handle_client(incoming, &root, &tok);
            counter.fetch_sub(1, Ordering::SeqCst);
        });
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

pub fn check_archive_outside_dir(dir: &Path, out_abs: &Path) -> Result<(), String> {
    let canon_dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    let norm_out = if let Some(parent) = out_abs.parent()
        && parent.exists()
        && let Ok(cp) = parent.canonicalize()
        && let Some(fname) = out_abs.file_name()
    {
        cp.join(fname)
    } else {
        out_abs.to_path_buf()
    };
    if norm_out.starts_with(&canon_dir) {
        return Err(format!(
            "Refusing to write archive inside storage dir ({}); pass a path outside, e.g. ~/kyokai-storage.tar.zst",
            canon_dir.display()
        ));
    }
    Ok(())
}

pub fn pack_storage(dir: &Path, out_arg: Option<&Path>) -> Result<String, String> {
    if !dir.is_dir() {
        return Err(format!("Storage directory not found: {}", dir.display()));
    }
    let out_rel = out_arg
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(default_archive_name()));
    let out_abs = resolve_abs(&out_rel)?;
    check_archive_outside_dir(dir, &out_abs)?;
    let status = Command::new("tar")
        .args(["--zstd", "--exclude=.kyokai-token", "-cf"])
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
        let name = e.file_name().to_string_lossy().to_string();
        if name == ".kyokai-token" {
            continue;
        }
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
    let tok = read_existing_token(dir);
    let mut out = String::new();
    out.push_str("kyokai-storage\n");
    out.push_str(&format!("  service : {} ({})\n", svc, enabled));
    out.push_str(&format!("  folder  : {} (~/Storage)\n", dir.display()));
    out.push_str(&format!("  files   : {} ({})\n", files, format_bytes(bytes)));
    let suffix = tok
        .as_deref()
        .map(|t| format!("?token={}", t))
        .unwrap_or_default();
    let ips = lan_ipv4_addrs();
    if ips.is_empty() {
        out.push_str(&format!("  url     : http://127.0.0.1:{}/{}\n", port, suffix));
    } else {
        for ip in ips {
            out.push_str(&format!("  url     : http://{}:{}/{}\n", ip, port, suffix));
        }
    }
    if tok.is_none() {
        out.push_str("  token   : (not generated yet; run sudo kyokai-storage token)\n");
    }
    out
}

pub fn update_nftables_rule(enable: bool) -> bool {
    let conf_path = Path::new("/etc/nftables.conf");
    let Ok(raw) = fs::read_to_string(conf_path) else {
        return false;
    };
    if let Some(updated) = patch_nftables_storage_rule(&raw, enable) {
        if fs::write(conf_path, updated).is_ok() {
            return Command::new("nft")
                .args(["-f", "/etc/nftables.conf"])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
        }
        return false;
    }
    true
}

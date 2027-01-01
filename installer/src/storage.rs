use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::thread;

pub const DEFAULT_STORAGE_DIR: &str = "/srv/kyokai-storage";
pub const DEFAULT_STORAGE_PORT: u16 = 8090;
pub const STORAGE_SERVICE: &str = "kyokai-storage.service";
pub const NFT_STORAGE_RULE: &str = "ip saddr { 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16 } tcp dport 8090 accept";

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

fn percent_encode_path(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'/' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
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

fn safe_join(root: &Path, rel: &Path) -> Option<PathBuf> {
    let candidate = root.join(rel);
    if candidate.exists() {
        let canon = candidate.canonicalize().ok()?;
        if !canon.starts_with(root) {
            return None;
        }
        return Some(canon);
    }
    let parent = candidate.parent()?;
    let canon_parent = parent.canonicalize().ok()?;
    if !canon_parent.starts_with(root) {
        return None;
    }
    Some(canon_parent.join(candidate.file_name()?))
}

fn mime_type(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "flac" => "audio/flac",
        "wav" => "audio/wav",
        "pdf" => "application/pdf",
        "txt" | "md" | "log" | "csv" | "json" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn is_image(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp"
    )
}

fn is_video(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "mp4" | "m4v" | "webm" | "mov"
    )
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

fn send_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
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

fn serve_file(stream: &mut TcpStream, path: &Path, range_hdr: Option<&str>) {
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
    let (start, end, partial) = match range_hdr.and_then(|h| parse_range_header(h, total)) {
        Some((s, e)) => (s, e, true),
        None => (0, total.saturating_sub(1), false),
    };
    let len = if total == 0 { 0 } else { end - start + 1 };
    let header = if partial {
        format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Type: {}\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
            mime, len, start, end, total
        )
    } else {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
            mime, len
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

fn render_index_html(root: &Path, rel: &Path) -> String {
    let dir_str = rel.to_string_lossy().replace('\\', "/");
    let full = root.join(rel);
    let mut entries: Vec<(bool, String, u64)> = Vec::new();
    if let Ok(rd) = fs::read_dir(&full) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let Ok(meta) = e.metadata() else {
                continue;
            };
            entries.push((meta.is_dir(), name, meta.len()));
        }
    }
    entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));

    let mut rows = String::new();
    if !dir_str.is_empty() {
        let parent = rel
            .parent()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        rows.push_str(&format!(
            "<tr><td><a href=\"/?dir={}\">..</a></td><td>dir</td><td></td></tr>",
            percent_encode_path(&parent)
        ));
    }
    for (is_dir, name, size) in entries {
        let item_rel = if dir_str.is_empty() {
            name.clone()
        } else {
            format!("{}/{}", dir_str, name)
        };
        let enc = percent_encode_path(&item_rel);
        let esc = html_escape(&name);
        if is_dir {
            rows.push_str(&format!(
                "<tr><td><a href=\"/?dir={}\">{}/</a></td><td>dir</td><td><button type=\"button\" data-del=\"{}\">del</button></td></tr>",
                enc, esc, html_escape(&item_rel)
            ));
        } else {
            let path = full.join(&name);
            let preview = if is_image(&path) {
                format!("<div class=\"prev\"><img src=\"/file/{}\" loading=\"lazy\"></div>", enc)
            } else if is_video(&path) {
                format!("<div class=\"prev\"><video src=\"/file/{}\" controls preload=\"metadata\"></video></div>", enc)
            } else {
                String::new()
            };
            rows.push_str(&format!(
                "<tr><td><a href=\"/file/{}\" target=\"_blank\">{}</a>{}</td><td>{}</td><td><a href=\"/file/{}\" download=\"{}\">get</a> <button type=\"button\" data-del=\"{}\">del</button></td></tr>",
                enc, esc, preview, format_bytes(size), enc, esc, html_escape(&item_rel)
            ));
        }
    }
    let cur_label = if dir_str.is_empty() { "/".to_string() } else { format!("/{}", dir_str) };
    let dir_js = serde_json::to_string(&dir_str).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>kyokai-storage</title><style>\
body{{margin:0;padding:16px;background:#111;color:#e5e5e5;font:14px/1.5 ui-monospace,monospace}}\
.wrap{{max-width:900px;margin:0 auto}}h1{{font-size:16px;margin:0 0 8px;border-bottom:1px solid #333;padding-bottom:8px}}\
.bar{{display:flex;flex-wrap:wrap;gap:8px;margin:12px 0}}input,button{{background:#1b1b1b;color:#e5e5e5;border:1px solid #444;padding:6px 10px;font:inherit}}button{{cursor:pointer}}\
table{{width:100%;border-collapse:collapse;border:1px solid #2b2b2b}}th,td{{padding:8px;border-bottom:1px solid #222;text-align:left;vertical-align:top}}\
a{{color:#fff;text-decoration:none}}a:hover{{text-decoration:underline}}.prev img,.prev video{{max-width:260px;max-height:180px;display:block;margin-top:6px;border:1px solid #333}}\
#msg{{color:#aaa;margin:8px 0;min-height:20px}}</style></head><body><div class=\"wrap\">\
<h1>kyokai-storage :: {}</h1>\
<div class=\"bar\"><input id=\"files\" type=\"file\" multiple><button id=\"up\" type=\"button\">Upload</button>\
<input id=\"folder\" type=\"text\" placeholder=\"new folder\"><button id=\"mk\" type=\"button\">Create</button></div>\
<div id=\"msg\"></div><table><thead><tr><th>Name</th><th>Size</th><th>Actions</th></tr></thead><tbody>{}</tbody></table></div>\
<script>const dir={};const msg=document.getElementById('msg');\
document.getElementById('up').onclick=async()=>{{const fs=document.getElementById('files').files;if(!fs.length)return;\
for(const f of fs){{msg.textContent='Uploading '+f.name+'...';const r=await fetch('/upload?dir='+encodeURIComponent(dir)+'&name='+encodeURIComponent(f.name),{{method:'POST',body:f}});if(!r.ok){{msg.textContent='Error: '+f.name;return;}}}}location.reload();}};\
document.getElementById('mk').onclick=async()=>{{const n=document.getElementById('folder').value.trim();if(!n)return;\
const r=await fetch('/mkdir?dir='+encodeURIComponent(dir)+'&name='+encodeURIComponent(n),{{method:'POST'}});if(r.ok)location.reload();else msg.textContent='Failed';}};\
document.querySelectorAll('[data-del]').forEach(b=>b.onclick=async()=>{{if(!confirm('Delete '+b.dataset.del+'?'))return;\
const r=await fetch('/delete?path='+encodeURIComponent(b.dataset.del),{{method:'POST'}});if(r.ok)location.reload();else msg.textContent='Delete failed';}});</script></body></html>",
        html_escape(&cur_label),
        rows,
        dir_js
    )
}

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
            let html = render_index_html(root, &rel);
            send_response(&mut stream, "200 OK", "text/html; charset=utf-8", html.as_bytes());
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
            serve_file(&mut stream, &full, range_hdr.as_deref());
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
                    break;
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
            let Some(dir_full) = safe_join(root, &dir_rel) else {
                send_response(&mut stream, "404 Not Found", "text/plain", b"dir missing");
                return;
            };
            let target = dir_full.join(name_rel);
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

pub fn serve(dir: &Path, port: u16) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("Failed to create {}: {}", dir.display(), e))?;
    let canon_root = Arc::new(
        dir.canonicalize()
            .map_err(|e| format!("Failed to canonicalize {}: {}", dir.display(), e))?,
    );
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr)
        .map_err(|e| format!("Failed to bind {}: {}", addr, e))?;
    println!("kyokai-storage serving {} on http://{}", canon_root.display(), addr);
    for incoming in listener.incoming().flatten() {
        let root = canon_root.clone();
        thread::spawn(move || handle_client(incoming, &root));
    }
    Ok(())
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

pub fn print_status(dir: &Path, port: u16) {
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
    println!("kyokai-storage");
    println!("  service : {} ({})", svc, enabled);
    println!("  folder  : {} (~/Storage)", dir.display());
    println!("  files   : {} ({})", files, format_bytes(bytes));
    let ips = lan_ipv4_addrs();
    if ips.is_empty() {
        println!("  url     : http://127.0.0.1:{}", port);
    } else {
        for ip in ips {
            println!("  url     : http://{}:{}", ip, port);
        }
    }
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
            let _ = Command::new("nft").args(["-f", "/etc/nftables.conf"]).output();
        }
    } else if !enable && has_rule {
        let filtered: Vec<&str> = raw
            .lines()
            .filter(|l| !l.contains("tcp dport 8090 accept"))
            .collect();
        let _ = fs::write(conf_path, filtered.join("\n") + "\n");
        let _ = Command::new("nft").args(["-f", "/etc/nftables.conf"]).output();
    }
}

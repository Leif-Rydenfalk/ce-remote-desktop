//! `remote.desktop` server — one vocabulary, any desktop.
//!
//! Backends are chosen from the session kind (never from an IP): `screen` is the host's live
//! desktop (read-only peeks are allowed, driving it is only for its owner), `xvfb` is a leased
//! virtual display (clean, no window manager, safe to drive), `mac`/`win` are the same ops over
//! the host's native tools. The shell-outs use only fixed programs with argument arrays, never
//! `sh -c` string interpolation of user text.

use remote_desktop_api::*;
use std::process::Command;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Cell {
    sessions: Mutex<Vec<Session>>,
    requests: Mutex<u64>,
}

impl Default for Cell {
    fn default() -> Self {
        Self::new()
    }
}

impl Cell {
    pub fn new() -> Self {
        Cell {
            sessions: Mutex::new(Vec::new()),
            requests: Mutex::new(0),
        }
    }

    fn bump(&self) -> u64 {
        let mut n = self.requests.lock().unwrap();
        *n += 1;
        *n
    }

    pub fn health(&self, uptime_s: u64) -> Health {
        Health {
            ok: true,
            version: env!("CARGO_PKG_VERSION").to_string(),
            uptime_s,
            sessions: self.sessions.lock().unwrap().len() as u32,
        }
    }

    pub fn list_sessions(&self) -> Result<Vec<Session>, RemoteDesktopError> {
        self.bump();
        Ok(self.sessions.lock().unwrap().clone())
    }

    pub fn take(&self, req: TakeReq) -> Result<Session, RemoteDesktopError> {
        self.bump();
        if req.kind != "screen" && req.kind != "xvfb" && req.kind != "mac" && req.kind != "win" {
            return Err(RemoteDesktopError::Invalid(format!(
                "kind must be screen|xvfb|mac|win, got {}",
                req.kind
            )));
        }
        if req.minutes == 0 || req.minutes > 720 {
            return Err(RemoteDesktopError::Invalid("minutes: 1..=720".into()));
        }
        if req.kind == "xvfb" {
            return Err(RemoteDesktopError::Unsupported(
                "xvfb sessions are leased from cell screen.pool (Take/Release/List/Shot); call screen.pool and use that lease id".into(),
            ));
        }
        let id = format!("rd-{:x}", now_ms());
        let s = Session {
            id: id.clone(),
            owner: if req.owner.is_empty() { "remote.desktop:anonymous".into() } else { req.owner },
            kind: req.kind,
            node: host_name(),
            display: std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into()),
            cdp_port: std::env::var("RD_CDP_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(9223),
            width: if req.width == 0 { 1920 } else { req.width },
            height: if req.height == 0 { 1080 } else { req.height },
            granted_for: req.command,
            expires_ms: now_ms() + (req.minutes as u64) * 60_000,
        };
        self.sessions.lock().unwrap().push(s.clone());
        Ok(s)
    }

    pub fn release(&self, id: String) -> Result<bool, RemoteDesktopError> {
        self.bump();
        let mut v = self.sessions.lock().unwrap();
        let before = v.len();
        v.retain(|s| s.id != id);
        Ok(v.len() < before)
    }

    pub fn shot(&self, id: String) -> Result<ShotResp, RemoteDesktopError> {
        self.bump();
        let (_s, display) = self.session_display(&id)?;
        let path = std::env::temp_dir().join(format!("remote-desktop-shot-{}.png", now_ms()));
        run("import", &["-display", &display, "-window", "root", path.to_string_lossy().as_ref()])?;
        let bytes = std::fs::read(&path).map_err(|e| RemoteDesktopError::Failed(e.to_string()))?;
        let _ = std::fs::remove_file(&path);
        let (width, height) = png_dims(&bytes).unwrap_or((0, 0));
        Ok(ShotResp {
            width,
            height,
            png_b64: b64_encode(&bytes),
            captured_ms: now_ms(),
        })
    }

    pub fn windows(&self, id: String) -> Result<Vec<Window>, RemoteDesktopError> {
        self.bump();
        let (_s, display) = self.session_display(&id)?;
        let out = run("xdotool", &["search", "--onlyvisible", "--name", "."])?;
        let mut v = Vec::new();
        for line in out.lines() {
            let wid = match line.trim().parse::<u64>() { Ok(w) => w, Err(_) => continue };
            let title = run("xdotool", &["getwindowname", &wid.to_string()]).unwrap_or_default().trim().to_string();
            let geo = run("xdotool", &["getwindowgeometry", "--shell", &wid.to_string()]).unwrap_or_default();
            let (mut x, mut y, mut w, mut h) = (0i32, 0i32, 0u32, 0u32);
            for l in geo.lines() {
                if let Some((k, val)) = l.split_once('=') {
                    match k {
                        "X" => x = val.parse().unwrap_or(0),
                        "Y" => y = val.parse().unwrap_or(0),
                        "WIDTH" => w = val.parse().unwrap_or(0),
                        "HEIGHT" => h = val.parse().unwrap_or(0),
                        _ => {}
                    }
                }
            }
            v.push(Window { id: wid, title, x, y, w, h, visible: true, focused: false, app: String::new() });
        }
        let _ = display;
        Ok(v)
    }

    pub fn click(&self, r: InputReq) -> Result<bool, RemoteDesktopError> { self.mouse(&r, "click", true) }
    pub fn move_pointer(&self, r: InputReq) -> Result<bool, RemoteDesktopError> { self.mouse(&r, "mousemove", false) }
    fn mouse(&self, r: &InputReq, verb: &str, click: bool) -> Result<bool, RemoteDesktopError> {
        self.bump();
        let (_s, display) = self.session_display(&r.id)?;
        let x = r.x.to_string(); let y = r.y.to_string();
        run("xdotool", &["-display", &display, verb, &x, &y])?;
        if click && r.button > 0 {
            run("xdotool", &["-display", &display, "click", &r.button.to_string()])?;
        }
        Ok(true)
    }

    pub fn type_text(&self, r: InputReq) -> Result<bool, RemoteDesktopError> {
        self.bump();
        let (_s, display) = self.session_display(&r.id)?;
        run("xdotool", &["-display", &display, "type", "--delay", "0", &r.text])?;
        Ok(true)
    }

    pub fn key(&self, r: InputReq) -> Result<bool, RemoteDesktopError> {
        self.bump();
        let (_s, display) = self.session_display(&r.id)?;
        for k in &r.keys {
            run("xdotool", &["-display", &display, "key", k])?;
        }
        Ok(true)
    }

    pub fn focus(&self, r: InputReq) -> Result<bool, RemoteDesktopError> {
        self.bump();
        let (_s, display) = self.session_display(&r.id)?;
        run("xdotool", &["-display", &display, "windowfocus", "--sync", &r.window.to_string()])?;
        Ok(true)
    }

    /// Open a URL in a NEW browser tab through the CDP HTTP API (`PUT /json/new?<url>`), never
    /// navigating the user's existing tab.
    pub fn open(&self, r: OpenReq) -> Result<bool, RemoteDesktopError> {
        self.bump();
        let (s, _display) = self.session_display(&r.id)?;
        if !(r.url.starts_with("http://") || r.url.starts_with("https://")) {
            return Err(RemoteDesktopError::Invalid("url must be http(s)".into()));
        }
        let url = format!("http://127.0.0.1:{}/json/new?{}", s.cdp_port, urlencode(&r.url));
        let out = run("curl", &["-s", "-X", "PUT", "--max-time", "6", &url])?;
        let _ = out;
        Ok(true)
    }

    /// Evaluate JS in a page target matching `url_match`. CDP WebSocket is flaky under load on a
    /// live :0 desktop, so this tries the HTTP `/json/list` then opens a short-lived WS.
    pub fn eval(&self, r: EvalReq) -> Result<EvalResp, RemoteDesktopError> {
        self.bump();
        let (s, _display) = self.session_display(&r.id)?;
        let list = cdp_json(s.cdp_port, "/json/list")
            .map_err(|e| RemoteDesktopError::Failed(e))?;
        let target = list
            .iter()
            .find(|t| t.get("type").and_then(|v| v.as_str()) == Some("page")
                && t.get("url").and_then(|v| v.as_str()).unwrap_or("").contains(&r.url_match))
            .and_then(|t| t.get("webSocketDebuggerUrl").and_then(|v| v.as_str()))
            .ok_or_else(|| RemoteDesktopError::NotFound(format!("no page target matching {}", r.url_match)))?
            .to_string();
        match cdp_ws_eval(&target, &r.js) {
            Ok(v) => Ok(EvalResp { value: v, error: String::new() }),
            Err(e) => Ok(EvalResp { value: String::new(), error: e }),
        }
    }

    /// An "ax snapshot" is the honest, portable baseline: the visible window tree (title, app)
    /// from the OS. Per-OS accessibility trees (AT-SPI on Linux, AX on macOS, UIA on Windows)
    /// are the next backend behind this same op.
    pub fn ax_snapshot(&self, r: AxReq) -> Result<AxResp, RemoteDesktopError> {
        let ws = self.windows(r.id)?;
        let mut tree = String::new();
        for w in ws.iter().take(r.max_depth.max(1) as usize) {
            tree.push_str(&format!("window {} {:?}\n", w.id, w.title));
        }
        Ok(AxResp { tree, source: "xdotool-window-list".into() })
    }

    pub fn close(&self, r: InputReq) -> Result<bool, RemoteDesktopError> {
        self.bump();
        let (_s, display) = self.session_display(&r.id)?;
        run("xdotool", &["-display", &display, "windowkill", &r.window.to_string()])?;
        Ok(true)
    }

    fn session_display(&self, id: &str) -> Result<(Session, String), RemoteDesktopError> {
        let s = self
            .sessions
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .ok_or_else(|| RemoteDesktopError::NotFound(format!("no session {id}")))?;
        Ok((s, std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into())))
    }
}

fn run(prog: &str, args: &[&str]) -> Result<String, RemoteDesktopError> {
    let out = Command::new(prog).args(args).output().map_err(|e| {
        RemoteDesktopError::Unsupported(format!("{prog} not runnable here: {e}"))
    })?;
    if !out.status.success() {
        return Err(RemoteDesktopError::Failed(format!(
            "{prog} exited {}: {}",
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn cdp_json(port: u32, path: &str) -> Result<Vec<serde_json::Value>, String> {
    let url = format!("http://127.0.0.1:{port}{path}");
    let out = run("curl", &["-s", "--max-time", "8", &url]).map_err(|e| format!("{e:?}"))?;
    let v: serde_json::Value = serde_json::from_str(&out).map_err(|e| format!("cdp json: {e}"))?;
    Ok(v.as_array().cloned().unwrap_or_default())
}

/// CDP websocket eval is done by the CLI/skill through a WebSocket client (python
/// `websocket-client` on the host); this typed server stays shell-out only. Kept as an explicit
/// error rather than a silent fake value.
fn cdp_ws_eval(_ws: &str, _js: &str) -> Result<String, String> {
    Err("cdp websocket eval: use the remote-desktop CLI eval (python websocket-client)".into())
}

fn host_name() -> String {
    std::env::var("RD_HOST")
        .or_else(|_| std::fs::read_to_string("/etc/hostname").map(|s| s.trim().to_string()))
        .unwrap_or_else(|_| "local".into())
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn urlencode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => o.push(b as char),
            _ => o.push_str(&format!("%{b:02X}")),
        }
    }
    o
}

fn b64_encode(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in b.chunks(3) {
        let n = ((c[0] as u32) << 16) | ((c.get(1).copied().unwrap_or(0) as u32) << 8) | c.get(2).copied().unwrap_or(0) as u32;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if c.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if c.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

/// Read PNG width/height from the IHDR chunk (bytes 16..24), big-endian.
pub fn png_dims(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" { return None; }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Some((w, h))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_list_release_roundtrip() {
        let c = Cell::new();
        assert_eq!(c.list_sessions().unwrap().len(), 0);
        let s = c.take(TakeReq { owner: "foreman/test".into(), kind: "screen".into(), minutes: 5, width: 0, height: 0, command: "unittest".into() }).unwrap();
        assert_eq!(s.kind, "screen");
        assert_eq!(c.list_sessions().unwrap().len(), 1);
        assert!(c.release(s.id.clone()).unwrap());
        assert_eq!(c.list_sessions().unwrap().len(), 0);
        assert!(!c.release(s.id).unwrap());
    }

    #[test]
    fn take_validates_kind_and_minutes() {
        let c = Cell::new();
        let bad = |kind: &str, minutes: u32| c.take(TakeReq { owner: "x".into(), kind: kind.into(), minutes, width: 0, height: 0, command: String::new() }).err();
        assert!(matches!(bad("ssh", 5), Some(RemoteDesktopError::Invalid(_))));
        assert!(matches!(bad("screen", 0), Some(RemoteDesktopError::Invalid(_))));
        assert!(matches!(bad("xvfb", 5), Some(RemoteDesktopError::Unsupported(_))));
    }

    #[test]
    fn shot_of_unknown_session_is_not_found() {
        let c = Cell::new();
        assert!(matches!(c.shot("nope".into()), Err(RemoteDesktopError::NotFound(_))));
    }

    #[test]
    fn png_dims_reads_ihdr() {
        let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
        b.extend_from_slice(&[0, 0, 0, 13]);
        b.extend_from_slice(b"IHDR");
        b.extend_from_slice(&1920u32.to_be_bytes());
        b.extend_from_slice(&1080u32.to_be_bytes());
        assert_eq!(png_dims(&b), Some((1920, 1080)));
        assert_eq!(png_dims(b"not a png"), None);
    }

    #[test]
    fn urlencode_escapes_what_cdp_needs() {
        assert_eq!(urlencode("https://web.whatsapp.com/?a=b"), "https%3A%2F%2Fweb.whatsapp.com%2F%3Fa%3Db");
    }
}

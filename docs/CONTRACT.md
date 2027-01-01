# The `remote.desktop` contract (v1)

One typed capability for **any** desktop. Same ops on Debian, macOS, Windows, or a leased Xvfb screen.

```rust
ce_wire::api! {
    api RemoteDesktop = "remote.desktop", version 1;
    types {
        pub struct Health { pub ok: bool, pub version: String, pub uptime_s: u64, pub sessions: u32 }

        /// A session is a capability-gated channel to one desktop.
        ///  kind: "screen"  — the host's live desktop (Leif's :0)
        ///        "xvfb"    — an owned virtual display (clean, no WM, safe to drive)
        ///        "mac"     — a macOS desktop
        ///        "win"     — a Windows desktop
        ///        "porter"  — a remote RustDesk/anymachine session
        pub struct Session { pub id: String, pub owner: String, pub kind: String, pub node: String,
                             pub display: String, pub cdp_port: u32, pub width: u32, pub height: u32,
                             pub granted_for: String, pub expires_ms: u64 }

        pub struct TakeReq { pub owner: String, pub kind: String, pub minutes: u32,
                             pub width: u32, pub height: u32, pub command: String }

        pub struct ShotResp { pub width: u32, pub height: u32, pub png_b64: String, pub captured_ms: u64 }

        pub struct Window { pub id: u64, pub title: String, pub x: i32, pub y: i32, pub w: u32, pub h: u32,
                            pub visible: bool, pub focused: bool, pub app: String }

        pub struct InputReq { pub id: String, pub text: String, pub keys: Vec<String>,
                              pub x: i32, pub y: i32, pub window: u64, pub button: u8 }
        pub struct OpenReq { pub id: String, pub url: String, pub reuse: bool }
        pub struct EvalReq { pub id: String, pub js: String, pub url_match: String }
        pub struct EvalResp { pub value: String, pub error: String }
        pub struct AxReq { pub id: String, pub max_depth: u32 }
        pub struct AxResp { pub tree: String, pub source: String }

        pub enum RemoteDesktopError { Invalid(String), Denied(String), NotFound(String),
                                      Unsupported(String), DeniedByPasskey(String), Failed(String) }
    }
    ops {
        1 => HealthOp(()) -> Health, needs "remote.desktop:health";
        2 => ListSessions(()) -> Result<Vec<Session>, RemoteDesktopError>, needs "remote.desktop:view";
        3 => Take(TakeReq) -> Result<Session, RemoteDesktopError>, needs "remote.desktop:drive";
        4 => Release(String) -> Result<bool, RemoteDesktopError>, needs "remote.desktop:drive";
        5 => Shot(String) -> Result<ShotResp, RemoteDesktopError>, needs "remote.desktop:view";
        6 => Windows(String) -> Result<Vec<Window>, RemoteDesktopError>, needs "remote.desktop:view";
        7 => Click(InputReq) -> Result<bool, RemoteDesktopError>, needs "remote.desktop:drive";
        8 => Move(InputReq) -> Result<bool, RemoteDesktopError>, needs "remote.desktop:drive";
        9 => Type(InputReq) -> Result<bool, RemoteDesktopError>, needs "remote.desktop:drive";
        10 => Key(InputReq) -> Result<bool, RemoteDesktopError>, needs "remote.desktop:drive";
        11 => Focus(InputReq) -> Result<bool, RemoteDesktopError>, needs "remote.desktop:drive";
        12 => Open(OpenReq) -> Result<bool, RemoteDesktopError>, needs "remote.desktop:drive";
        13 => Eval(EvalReq) -> Result<EvalResp, RemoteDesktopError>, needs "remote.desktop:drive";
        14 => AxSnapshot(AxReq) -> Result<AxResp, RemoteDesktopError>, needs "remote.desktop:view";
        15 => Close(InputReq) -> Result<bool, RemoteDesktopError>, needs "remote.desktop:drive";
    }
}
```

## Backends (same ops, one server per node)

| OS / kind | ways it is served |
|---|---|
| Debian / any Linux X11 | `xdotool`, `import` (ImageMagick), `xclip`, Chrome `--remote-debugging-port` |
| headless / Xvfb | as X11, but no window manager (the reliable place to drive input) |
| macOS | `screencapture`, `osascript` (`System Events`), Chrome CDP |
| Windows | PowerShell + UIAutomation (`System.Windows.Automation`), `screencapture` via .NET / CDP |

The cell asks placement-level questions only ("Take a session of kind xvfb") and never calls a node
by IP; `screen.pool` is the tested implementation of `kind="xvfb"` today, and the `remote.desktop`
server can also attach existing display `:0` read-only with `kind="screen"`.

## Store / IPC

- Sessions live in `cell:remote.desktop` state (state.store key `sessions/<id>`) + own process group for
  `kind="xvfb"`. `Release` removes both. After restart, adopt live leases (same rule as `screen.pool`).
- Caller identity (`did:ce`) is always recorded on each op that changes the screen.

## Rights and attenuation

Two rights only:

- `remote.desktop:view` — read: health/list/shot/windows/ax
- `remote.desktop:drive` — write: take/release/click/move/type/key/focus/open/eval/close

Any granted `drive` is limited to `{owner, node, kind, minutes}` and is never a raw shell. A grant to
drive a **stranger's** desktop is by definition a lease with explicit owner consent (e.g. RustDesk
accept / `ce-pack-remotedesk`), not a silent takeover.

## Changes

`ce-wire-gen freeze crates/remote-desktop-api/src/lib.rs` on v1, then a v2 block with adapters
(`ce-wire-gen adapt ... --from src/versions/v1.rs`) — never change a request/response at the same version.

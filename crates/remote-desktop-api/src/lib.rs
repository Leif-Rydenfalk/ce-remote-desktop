//! `remote.desktop`: one capability contract to see and drive ANY desktop (X11, Wayland, macOS,
//! Windows, or a leased headless Xvfb screen) over ce-wire. Types only: depend on this crate to
//! call the cell. Op 1 is the health contract every cell exports.
//!
//! Rights: remote.desktop:view (read-only screens), remote.desktop:drive (input + actions),
//! remote.desktop:admin. A screen is not Leif's signed-in session unless it was leased from
//! `screen.pool`; the four passkey locks (Pay, SignLegal, PermanentDelete, ExternalSend) are never
//! bypassed by typing into a desktop.

ce_wire::api! {
    api RemoteDesktop = "remote.desktop", version 1;
    types {
        /// Health contract: these three fields, in this order, in every cell, plus live sessions.
        pub struct Health { pub ok: bool, pub version: String, pub uptime_s: u64, pub sessions: u32 }

        /// A session is a capability-gated channel to one desktop.
        /// kind: "screen" (the host's live desktop), "xvfb" (owned virtual display), "mac", "win".
        pub struct Session { pub id: String, pub owner: String, pub kind: String, pub node: String,
                             pub display: String, pub cdp_port: u32, pub width: u32, pub height: u32,
                             pub granted_for: String, pub expires_ms: u64 }

        pub struct TakeReq { pub owner: String, pub kind: String, pub minutes: u32,
                             pub width: u32, pub height: u32, pub command: String }

        pub struct ShotResp { pub width: u32, pub height: u32, pub png_b64: String, pub captured_ms: u64 }

        pub struct Window { pub id: u64, pub title: String, pub x: i32, pub y: i32,
                            pub w: u32, pub h: u32, pub visible: bool, pub focused: bool, pub app: String }

        pub struct InputReq { pub id: String, pub text: String, pub keys: Vec<String>,
                              pub x: i32, pub y: i32, pub window: u64, pub button: u8 }
        pub struct OpenReq { pub id: String, pub url: String, pub reuse: bool }
        pub struct EvalReq { pub id: String, pub js: String, pub url_match: String }
        pub struct EvalResp { pub value: String, pub error: String }
        pub struct AxReq { pub id: String, pub max_depth: u32 }
        pub struct AxResp { pub tree: String, pub source: String }

        pub struct SpawnReq { pub node: String, pub n: u32 }
        pub struct SpawnResp { pub ids: Vec<String> }
        pub struct InstancesReq { pub node: String }
        pub struct InstancesResp { pub ids: Vec<String> }
        pub struct StopIdReq { pub id: String }
        pub struct StopIdResp { pub stopped: bool }
        pub struct DeployReq { pub node: String, pub version: String }
        pub struct DeployResp { pub ok: bool, pub version: String }
        pub struct BenchReq { pub op: String, pub n: u32 }
        pub struct BenchResp { pub p50_ms: f64, pub p95_ms: f64, pub errors: u32 }

        pub enum RemoteDesktopError { Invalid(String), Denied(String), NotFound(String),
                                      Unsupported(String), DeniedByPasskey(String), Failed(String) }
        pub enum CellOpsError { Invalid(String), Failed(String) }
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
        900 => CellSpawn(SpawnReq) -> Result<SpawnResp, CellOpsError>, needs "remote.desktop:spawn";
        901 => CellInstances(InstancesReq) -> Result<InstancesResp, CellOpsError>, needs "remote.desktop:instances";
        902 => CellStop(StopIdReq) -> Result<StopIdResp, CellOpsError>, needs "remote.desktop:stop";
        903 => CellDeploy(DeployReq) -> Result<DeployResp, CellOpsError>, needs "remote.desktop:deploy";
        904 => CellBench(BenchReq) -> Result<BenchResp, CellOpsError>, needs "remote.desktop:bench";
    }
}

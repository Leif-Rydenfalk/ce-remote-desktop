//! `remote.phone`: one capability contract to see and drive ANY phone — a real Android device
//! over adb, an emulator, a cloud phone farm (BenchFleet / Duzz style), or an iPhone over
//! macOS iPhone Mirroring — plus the account/SIM slots that ride on those phones.
//!
//! Same shape as `remote.desktop`: pick a device by capability (`device.id` + `transport`),
//! never by IP or USB serial hardcoded in a caller. Op 1 is the health contract every cell
//! exports. Rights: remote.phone:view, remote.phone:drive, remote.phone:admin.

ce_wire::api! {
    api RemotePhone = "remote.phone", version 1;
    types {
        /// Health contract: these three fields, in this order, in every cell, plus live devices.
        pub struct Health { pub ok: bool, pub version: String, pub uptime_s: u64, pub devices: u32 }

        /// A phone is something we can see and tap. `transport` is "adb" (real Android over
        /// adb), "emulator" (local AVD / Waydroid), "cloud" (a provider-hosted phone),
        /// "ios" (iPhone through macOS iPhone Mirroring) or "sim" (simulated, tests only).
        pub struct Device { pub id: String, pub name: String, pub transport: String, pub node: String,
                            pub os: String, pub screen_w: u32, pub screen_h: u32,
                            pub online: bool, pub owner: String, pub in_use_by: String,
                            pub account: String }

        /// One account / SIM slot that a phone farm runs. A phone can host one account (one SIM,
        /// one social login) so 200 phones = 200 identities that stay put on that device.
        pub struct Account { pub account: String, pub platform: String, pub phone_id: String,
                             pub state: String, pub logged_in: bool, pub notes: String }

        pub struct ListReq { pub node: String, pub transport: String, pub online_only: bool }

        /// Lease a device. Same consent model as screen.pool: a phone is not yours to drive
        /// until it is leased, and one scripted task holds at most one lease at a time.
        pub struct AcquireReq { pub owner: String, pub phone_id: String, pub transport: String,
                                pub minutes: u32, pub purpose: String }
        pub struct Lease { pub lease_id: String, pub phone_id: String, pub owner: String,
                           pub granted_for: String, pub expires_ms: u64 }

        /// Actions on the phone. `action` is a closed verb set so scripts stay portable:
        /// shot, tap, swipe, type, key, launch, open_url, home, back, ax, close, raw.
        pub struct ActReq { pub lease_id: String, pub action: String, pub x: i32, pub y: i32,
                            pub x2: i32, pub y2: i32, pub text: String, pub key: String,
                            pub app: String, pub url: String, pub args: String }
        pub struct ActResp { pub ok: bool, pub detail: String, pub shot_b64: String,
                             pub width: u32, pub height: u32, pub probe: String }
        pub struct ShotResp { pub width: u32, pub height: u32, pub png_b64: String, pub captured_ms: u64 }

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

        /// Typed app automation: keep it generic so any app (WhatsApp, Instagram, a bank) is a
        /// script rather than a hardcoded integration.
        pub struct AppReq { pub app: String, pub intent: String, pub params: String }

        /// Account / SIM slots: list, add, assign to a phone, logout. `check` returns a live
        /// probe (logged_in / banned / captcha) without exposing the credential — the secret
        /// stays in the vault / ce-key, and a credential reference is `vault://...`.
        pub struct AccountReq { pub account: String, pub platform: String, pub phone_id: String,
                                pub secret_ref: String }
        pub struct AccountResp { pub ok: bool, pub account: String, pub state: String, pub detail: String }

        pub enum PhoneError { Invalid(String), Denied(String), NotFound(String),
                              Unsupported(String), DeniedByPasskey(String), Failed(String) }
        pub enum CellOpsError { Invalid(String), Failed(String) }
    }
    ops {
        1 => HealthOp(()) -> Health, needs "remote.phone:health";
        2 => Devices(ListReq) -> Result<Vec<Device>, PhoneError>, needs "remote.phone:view";
        3 => Lease(AcquireReq) -> Result<Lease, PhoneError>, needs "remote.phone:drive";
        4 => Release(String) -> Result<bool, PhoneError>, needs "remote.phone:drive";
        5 => Shot(String) -> Result<ShotResp, PhoneError>, needs "remote.phone:view";
        6 => Act(ActReq) -> Result<ActResp, PhoneError>, needs "remote.phone:drive";
        7 => App(AppReq) -> Result<ActResp, PhoneError>, needs "remote.phone:drive";
        8 => Accounts(String) -> Result<Vec<Account>, PhoneError>, needs "remote.phone:view";
        9 => AccountSlot(AccountReq) -> Result<AccountResp, PhoneError>, needs "remote.phone:admin";
        10 => AccountCheck(AccountReq) -> Result<AccountResp, PhoneError>, needs "remote.phone:view";
        900 => CellSpawn(SpawnReq) -> Result<SpawnResp, CellOpsError>, needs "remote.phone:spawn";
        901 => CellInstances(InstancesReq) -> Result<InstancesResp, CellOpsError>, needs "remote.phone:instances";
        902 => CellStop(StopIdReq) -> Result<StopIdResp, CellOpsError>, needs "remote.phone:stop";
        903 => CellDeploy(DeployReq) -> Result<DeployResp, CellOpsError>, needs "remote.phone:deploy";
        904 => CellBench(BenchReq) -> Result<BenchResp, CellOpsError>, needs "remote.phone:bench";
    }
}

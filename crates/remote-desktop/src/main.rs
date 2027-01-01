//! `remote-desktop serve`: see and drive ANY desktop behind `ce.door` (ce-wire).
use ce_wire::blocking::Server;
use remote_desktop_api::*;
use std::sync::Arc;
use std::time::Instant;

fn serve() -> Result<(), String> {
    let me = ce_gate::node_identity().map_err(|e| e.to_string())?;
    let started = Instant::now();
    let gate = ce_gate::Gate::<RemoteDesktop>::new(me.node_id(), ce_gate::mesh_roots()).into_fn();
    let cell = Arc::new(remote_desktop::Cell::new());
    let c_h = Arc::clone(&cell);
    let c_l = Arc::clone(&cell);
    let c_t = Arc::clone(&cell);
    let c_r = Arc::clone(&cell);
    let c_s = Arc::clone(&cell);
    let c_w = Arc::clone(&cell);
    let c_c = Arc::clone(&cell);
    let c_m = Arc::clone(&cell);
    let c_y = Arc::clone(&cell);
    let c_k = Arc::clone(&cell);
    let c_f = Arc::clone(&cell);
    let c_o = Arc::clone(&cell);
    let c_e = Arc::clone(&cell);
    let c_a = Arc::clone(&cell);
    let c_x = Arc::clone(&cell);

    Server::<RemoteDesktop>::new(gate)
        .on::<HealthOp, _>(move |_: (), _| Ok(c_h.health(started.elapsed().as_secs())))
        .on::<ListSessions, _>(move |_: (), _| Ok(c_l.list_sessions()))
        .on::<Take, _>(move |r: TakeReq, _| Ok(c_t.take(r)))
        .on::<Release, _>(move |id: String, _| Ok(c_r.release(id)))
        .on::<Shot, _>(move |id: String, _| Ok(c_s.shot(id)))
        .on::<Windows, _>(move |id: String, _| Ok(c_w.windows(id)))
        .on::<Click, _>(move |r: InputReq, _| Ok(c_c.click(r)))
        .on::<Move, _>(move |r: InputReq, _| Ok(c_m.move_pointer(r)))
        .on::<Type, _>(move |r: InputReq, _| Ok(c_y.type_text(r)))
        .on::<Key, _>(move |r: InputReq, _| Ok(c_k.key(r)))
        .on::<Focus, _>(move |r: InputReq, _| Ok(c_f.focus(r)))
        .on::<Open, _>(move |r: OpenReq, _| Ok(c_o.open(r)))
        .on::<Eval, _>(move |r: EvalReq, _| Ok(c_e.eval(r)))
        .on::<AxSnapshot, _>(move |r: AxReq, _| Ok(c_a.ax_snapshot(r)))
        .on::<Close, _>(move |r: InputReq, _| Ok(c_x.close(r)))
        .on::<CellSpawn, _>(|r: SpawnReq, _| {
            Ok(ce_wire::cellops::spawn(&r.node, r.n)
                .map(|ids| SpawnResp { ids })
                .map_err(CellOpsError::Failed))
        })
        .on::<CellInstances, _>(|r: InstancesReq, _| {
            Ok(ce_wire::cellops::instances(&r.node)
                .map(|ids| InstancesResp { ids })
                .map_err(CellOpsError::Failed))
        })
        .on::<CellStop, _>(|r: StopIdReq, _| {
            Ok(ce_wire::cellops::stop(&r.id)
                .map(|stopped| StopIdResp { stopped })
                .map_err(CellOpsError::Failed))
        })
        .on::<CellDeploy, _>(|r: DeployReq, _| {
            Ok(ce_wire::cellops::deploy(&r.node, &r.version)
                .map(|version| DeployResp { ok: true, version })
                .map_err(CellOpsError::Failed))
        })
        .on::<CellBench, _>(|r: BenchReq, _| {
            Ok(ce_wire::cellops::bench(&r.op, r.n)
                .map(|(p50, p95, errors)| BenchResp { p50_ms: p50, p95_ms: p95, errors })
                .map_err(CellOpsError::Failed))
        })
        .serve_door()
        .map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let r = match args.first().map(String::as_str) {
        Some("serve") => serve(),
        _ => Err("usage: remote-desktop serve".into()),
    };
    if let Err(e) = r {
        eprintln!("remote-desktop: {e}");
        std::process::exit(1);
    }
}

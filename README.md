# ce-remote-desktop (`remote.desktop`)

**One capability contract to see and drive ANY desktop** — Debian, macOS, Windows, headless Xvfb, or a
stranger's computer you have been granted access to — over `ce://` (ce-wire), with HTTP/CDP as fallback.

> "not just the debian desktop build generatal remote access ce:// based tools we can reuse for all desktops!"

- **API:** `remote.desktop` v1 (typed ce-wire ops, default-deny capability gate)
- **Cell:** `cell:remote.desktop` (`~/dev/ce-remote-desktop`, `cell.toml`)
- **Capability rights:** `remote.desktop:view` (read-only screens), `remote.desktop:drive` (input + actions), `remote.desktop:admin`
- **Skill:** [`skills/remote-desktop/SKILL.md`](skills/remote-desktop/SKILL.md)
- **License:** MIT
- **Live:** `ce://remote-desktop` (private PQC ce-scale route on `debian`; open with `ce-open ce://remote-desktop`) — proof in [`docs/LIVE.md`](docs/LIVE.md)

## TL;DR for agents

```sh
ce-open ce://remote-desktop                                  # what you see
ce cell call remote.desktop HealthOp '{}'                   # is the cell on this node
ce cell call remote.desktop ListSessions '{}'               # what screens exist
ce cell call remote.desktop Take '{"owner":"<you>","kind":"xvfb","minutes":30}'
ce cell call remote.desktop Shot '{"id":"<session>","path":"/tmp/shot.png"}'
```

## What problem it solves

There are already several desktop-ish pieces in CE-Net:

| piece | what it does today |
|---|---|
| `screen.pool` (`screen-pool`) | leases **virtual** Xvfb screens with Chrome + VNC on `foreman-ops-1` |
| `computer.use` (`computer-use`) | starts a Cua container desktop, then act/task/stop |
| `conn.computer-use` | captures a URL, lists desktop cells, delegates a browser task to an agent |
| `desk.queue` / `desk-remote` / `desk-view` | Leif's own-account screens and the waiting line |

None of them give you **one uniform way to operate an arbitrary real desktop** (your Debian, a Mac, a
Windows box, a leased headless screen) using the same ops. That is what this cell is.

## The contract — a `remote.desktop` v1 "session"

A **session** is a named, capability-gated channel to one desktop. It is identified by `id` and can be a
**live** desktop (whatever is on `:0` / the main screen) or an **owned** one (an Xvfb / VNC we started).

### Ops (all typed, all require a right)

| op | right | what it does |
|---|---|---|
| `HealthOp` | `remote.desktop:health` | compatibility `Health` contract |
| `ListSessions` | `remote.desktop:view` | every live session on this node (yours and others', filter by `owner`) |
| `Take` | `remote.desktop:drive` | start/attach a session: `{target: "screen" | "xvfb" | "mac" | "win", owner, minutes, width, height, grant_for}` → `Session` |
| `Release` | `remote.desktop:drive` | stop an owned session and free its screen/profile |
| `Shot` | `remote.desktop:view` | PNG of the whole screen right now (`id`), plus width/height |
| `Windows` | `remote.desktop:view` | list windows: `{id, title, x, y, w, h, visible, focused, app}` |
| `Focus` | `remote.desktop:drive` | focus a window id (`id`, `window`) |
| `Type` | `remote.desktop:drive` | type text at the focused widget (`id`, `text`) |
| `Key` | `remote.desktop:drive` | press keyed input (`id`, `keys`: `"ctrl+l"`, `"Return"`, `"shift+tab"`) |
| `Click` | `remote.desktop:drive` | click coordinates or a window-relative element (`id`, `x`, `y`, `button`, `window`) |
| `Move` | `remote.desktop:drive` | move the pointer (`id`, `x`, `y`) |
| `Open` | `remote.desktop:drive` | open a URL in the default browser or attach to an existing one — `{id, url, mode: "default" | "cdp", reuse: true}` |
| `CdP` | `remote.desktop:drive` | the browser side: `Eval` JS in the current page, `Navigate`, `ListTabs (CDP port)` — so the same contract covers the browser and no CDP port is hardcoded |
| `AxSnapshot` | `remote.desktop:view` | an accessibility/AT-SPI or macOS AX tree, when available (with `max_depth`) |

### The uniform rule

Every session follows the same rules, whatever OS:

1. **Work without a lease waits in `desk.queue`.** Anything that must use Leif's own signed-in apps puts a
   `desk.queue` ticket in first (`ce cell call desk.queue Add`).
2. **Own screen, not his** — a session taken with `target=xvfb` is a private Xvfb/Chromium/VNC pair on a
   machine with ≥ `MIN_FREE_MB` (3072) available memory (default `foreman-ops-1`).
3. **Read-only unless you hold the drive right.** `Shot`, `Windows`, `AxSnapshot`, `ListSessions` need only
   `remote.desktop:view`; anything that can change a screen needs `remote.desktop:drive`.
4. **No hidden keystrokes into someone else's desktop** — a `Click`/`Type`/`Key` op is always attributed
   to the calling `did:ce` in the audit record and is refused for a session owned by someone else unless the
   owner granted `remote.desktop:drive` (a 5-hop attenuated Ed25519 grant).
5. **Every screen gives up the truth** — `Shot` is the screenshot the caller can verify, never a re-render.
6. **Hardware passkey locks still apply:** `Pay`, `SignLegal`, `PermanentDelete`, `ExternalSend` can never be
   bypassed by a desktop automation action; a `Type`/`Key` of an approval decision is refused unless the
   passkey gate says yes.

## Implementation sketch (see `cells/remote.desktop` when built)

```
cell.toml            -> api "remote.desktop"
crates/remote-desktop-api   (ce_wire::api! contract)
crates/remote-desktop       (ce_wire::blocking::Server + ce_gate)
```

The real backend on **Debian** is `xdotool` + `import` + CDP; on **macOS** it is `osascript`/`screencapture`;
on **Windows** it is PowerShell + UIAutomation. All are behind the same ops.

## Honest status

- `skills/remote-desktop/SKILL.md` — ✅ written and usable today (it routes to the live
  `screen.pool` / `computer.use` / `conn.computer-use` cells and the `xdotool`/`import`/CDP method).
- **v0 CLI: `bin/remote-desktop` — a working thin CLI for a Debian desktop (shot/windows/type/key/click/open)**
  that speaks the same vocabulary as the contract before the typed cell lands.
- **v1 typed cell** (`remote.desktop` ce-wire ops) — spec in this README; implementation is the next wave
  (crates above, `cargo test`, `ce-dotcell` compliance, `ce://` live test on 2 devices).

## Quick use today

```sh
remote-desktop plate --ssh debian          # who is alive: X, Chrome CDP, seats
remote-desktop shot  debian --out ~/ce-files/Agent-Results/shot.png
remote-desktop windows debian
remote-desktop kbd debian "ctrl+l" https://web.whatsapp.com      # prepare an app
remote-desktop open  debian https://web.whatsapp.com
remote-desktop cdp   debian list | eval | navigate <url>        # browser-level, no port hardcoded
```

The CLI lives in [`bin/remote-desktop`](bin/remote-desktop) and is a thin router to the cell ops / to ssh.

## Reuse notes

- **Do not hardcode a desktop's identity in callers.** Say `remote.desktop` + a session concept — the
  placement layer decides which node runs it.
- Want a specific computer (Leif's Debian with his WhatsApp)? Ask for `target=screen` (live desktop) and
  lease via `desk.queue` if you need the live one; `target=xvfb` gets a clean owned one.
- Works for **any** desktop: fill a form in a signed-in browser, take a screenshot, click through an OS
  dialog, read a window title — do it by the same ops.

## Typed cell (built 2026-01-01, 5 unit tests green)

```
crates/remote-desktop-api/src/lib.rs   remote.desktop v1 (ce_wire::api!): ops 1..15 + cell ops 900..904
crates/remote-desktop/src/lib.rs       the server (std-only exec of import/xdotool/curl; no sh -c)
crates/remote-desktop/src/main.rs      `remote-desktop serve` behind ce_gate::Gate + ce_wire Server
cell.toml                              cell:remote.desktop (idle_stop=false, 512M disk)
```

Build on an admitted Linux worker (not on a Mac): `cargo build --release --offline`
(then `cargo test --offline`). The binary speaks the same 15 ops as the CLI; `bin/remote-desktop`
stays as the operator convenience shim.

Known gaps in this cut, stated plainly: `xvfb` sessions are leased from cell `screen.pool` rather
than started here; CDP-websocket eval is delegated to the CLI; `AxSnapshot` returns the visible
window list, not a full accessibility tree.

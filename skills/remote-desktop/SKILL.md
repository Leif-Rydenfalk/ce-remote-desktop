---
name: remote-desktop
description: See and drive ANY desktop (Linux/X11, Wayland, macOS, Windows, a clean virtual screen) with one capability-gated contract — screenshot, list/focus windows, click, type, key, open a URL, read a page over CDP — routed through ce:// capabilities, not hardcoded hosts. Use whenever a task needs real computer use, remote desktop control, or an app that only exists on a machine's screen (e.g. WhatsApp Web).
license: MIT
metadata:
  version: 1.0.0
  origin: ECC-ce-net
---

# Remote Desktop — general computer-use capability for every desktop

One vocabulary for **any** desktop, asked for **by capability**, never by machine, IP or ssh host.
Call the cell (`remote.desktop`) or its today-CLI (`remote-desktop`); the mesh picks the node.

## When to Activate

- A task must actually use a computer: click, type, read a screen, log into an app that is only
  installed on some machine's desktop (WhatsApp Web, WeChat, a supplier portal, a native tool).
- You need a screenshot of a desktop as proof.
- You need to operate a browser with the user's own logged-in session.
- You need a clean/private screen for a lane, not the owner's live desktop.

## Hard rules (not optional)

1. **Work that needs the owner's signed-in apps never grabs their screen.** Take a ticket in the
   waiting line (`desk.queue`), and act when it is your turn:
   `ce cell call desk.queue Add '{"lane":"<you>","minutes":30,"reason":"..."}'`
2. **Never take a live desktop when a clean screen will do.** Lease your own virtual screen; it is an
   owned display + its own browser profile + a view the owner can watch or take over:
   `ce cell call screen.pool Take '{"for_lane":"<you>","minutes":60,"url":"https://..."}'`
   → `Lease{id, display, cdp_url, vnc_url}`; `Release` when done. A lease is refused (`NoMemory`) when
   the admitted node is short on free memory, so ask the cell, don't ask a node.
3. **Never close or kill anything you did not start.** A key chord such as `ctrl+w` can close someone's
   tab; instead release your own lease. No `pkill -f`, no `killall`.
4. **Read-only is the default.** Screenshots, window lists, page reads need only the `view` right.
   Click / type / key / open / eval need `drive`. Never drive a desktop that is not yours or not granted.
5. **Passkey locks are unchanged.** Typing an answer is not an answer; `Pay`, `SignLegal`,
   `PermanentDelete`, `ExternalSend` stay at `ce://approve`.
6. **The screen can lie about itself.** A blank/near-black capture means the compositor is guarded or
   DPMS-blanked; read the state back another way (page text, tab list, window title) before claiming
   success. No OCR unless an OCR tool exists.

## The uniform ops (any desktop, any node)

| Goal | Contract op (`remote.desktop` v1) | Today's fast path |
|---|---|---|
| who is alive, what is here | `HealthOp` | `remote-desktop plate` |
| list windows | `Windows` | `remote-desktop windows` |
| screenshot | `Shot` | `remote-desktop shot --out f.png` |
| click | `Click` | `remote-desktop click X Y` |
| move pointer | `Move` | `remote-desktop move X Y` |
| type text | `Type` | `remote-desktop type "..."` |
| key chord | `Key` | `remote-desktop key ctrl+l` |
| open a URL | `Open` | `remote-desktop open <url>` |
| read a page / eval JS | `Eval` | `remote-desktop eval "<js>"` |
| lease a clean screen | `Take`/`Release` | `remote-desktop lease <lane>` / `release <id>` |
| wait in line for the owner's desktop | — | `desk.queue` Add |

The CLI takes a host only as an *optional* first argument (a thin ssh fallback). The intended call is
`ce cell call remote.desktop <Op> '<json>'` with no host at all. <!-- place-check: allow fleet-mesh-doc -->

## Recipe: screenshot a remote desktop (read-only)

```sh
remote-desktop shot --out /tmp/shot.png          # whole screen, real pixels
remote-desktop windows                          # id -> title of visible windows
```

Under the hood (per OS): Linux X11 uses `import -window root <file>` and `xdotool search/getwindowname`;
macOS uses `screencapture` + AppleScript; Windows uses PowerShell + UIAutomation.

## Recipe: open a site without touching the user's current tab

Two ways that work; **prefer the first** (no focus stealing):

```sh
# A: ask the browser's own control endpoint for a new tab
curl -s -X PUT --max-time 8 'http://127.0.0.1:9223/json/new?https://web.whatsapp.com'

# B: new tab + omnibox, only on a screen you own
remote-desktop key   ctrl+t
remote-desktop type  'https://web.whatsapp.com'
remote-desktop key   Return
```

Then read the state back (never assume a keystroke landed):

```sh
remote-desktop tabs                 # lists each page target: url | title
remote-desktop eval "document.title + ' :: ' + document.body.innerText.slice(0,300)"
```

Common pitfalls from the field:

- A DevTools WebSocket handshake returns **403** when the Origin header is unknown → allow the origin
  (`suppress_origin` in `websocket-client`, or `--remote-allow-origins=*` on a browser you launched).
- A **WebSocket timeout** under heavy load is not a dead endpoint — HTTP `json/list` still answers;
  retry a couple of times and record honestly.
- Do not assume a fresh tab is reachable by `ctrl+t` on every desktop (some composited sessions with no
  window manager don't deliver it).

## Recipe: a clean screen for a task

```sh
remote-desktop lease <lane> --min 120 --url https://web.whatsapp.com
#   -> {"id": "...", "display": ":11", "cdp_url": "...", "vnc_url": "...", "expires_ms": ...}
remote-desktop leases
remote-desktop lease-shot <id> --out /tmp/lease.png
remote-desktop release <id>
```

## Anti-Patterns

- ❌ Hardcoding a machine or IP in a skill; ask the capability and let placement decide.
- ❌ Grabbing someone's live desktop to read a page or type.
- ❌ `pkill -f chrome`, `killall`, closing tabs you did not open.
- ❌ Assuming a blank screenshot means "nothing happened".
- ❌ A new one-off script per host — add an op to `remote.desktop` instead.

## Verification Checklist

- [ ] `shot` is a real, non-black screenshot of the actual screen (check mean brightness).
- [ ] The claimed state was read back (tab list, window title, DOM text, or accessibility tree).
- [ ] A leased screen is released (`screen.pool List` shows none left); a live desktop was not modified.
- [ ] Tabs opened by others were not navigated or closed.
- [ ] A receipt is logged (Diary / Foreman feed).
- [ ] No passkey-locked action was taken by typing (money, legal, deletes, external send).

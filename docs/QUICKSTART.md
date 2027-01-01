# Quickstart — see and drive any desktop in one minute

The point: **one vocabulary, any desktop.** Whether the machine is Leif's Debian, a Mac, a Windows box,
or a clean Xvfb screen leased from `screen.pool`, the words are the same.

## 0. One command: is it alive?

```sh
remote-desktop plate debian
```
```
host: debian   kernel: Linux 6.1.0-49-amd64
mem: 15933MB total, 1095MB avail
load: 212.32 197.63 232.92
X: 1920 1080
cdp: Chrome/149.0.7827.200
bins: xdotool=y import=y Xvfb=y x11vnc=y tesseract=n
```

## 1. Look (read-only)

```sh
remote-desktop windows debian                       # id -> title of every visible window
remote-desktop shot    debian --out /tmp/shot.png   # PNG of the real screen
remote-desktop tabs    debian                       # browser tabs via CDP /json/list
remote-desktop eval    debian "document.title"      # read a page's DOM text (CDP)
```

On a rebranded host set env vars: `RD_HOST=leif-desk RD_DISPLAY=:0 RD_CDP_PORT=9223`.

## 2. Act (needs the `drive` right; only on a screen that is yours)

```sh
remote-desktop type  debian "hello world"     # type at the focused widget
remote-desktop key   debian "ctrl+l"          # press a chord
remote-desktop click debian 960 540           # left click at coordinates
remote-desktop open  debian https://web.whatsapp.com          # a NEW tab via CDP
remote-desktop open  debian https://example.com --omnibox     # ctrl+t then type
```

`open` uses CDP (`PUT /json/new?<url>`) by default so **the user's existing tab is never navigated**.

## 3. A clean screen for work (never hijack someone's live desktop)

```sh
remote-desktop leases                                    # what is already leased
remote-desktop lease foreman/you --min 90 --url https://web.whatsapp.com
#   -> {"id":"...","display":":11","cdp_url":"http://...","vnc_url":"...","expires_ms":...}
remote-desktop lease-shot <id> --out /tmp/lease.png
remote-desktop release <id>
```

Under the hood: `ce cell call screen.pool Take/Release/List/Shot --on foreman-ops-1` (a cell on a
machine with ≥ 3072 MB available; `NoMemory` refusal otherwise). The VNC URL lets Leif watch or take
over from his Mac.

## Routes it uses (each verified 2026-01-01 on Debian)

| action | real command on the host |
|---|---|
| screenshot | `import -display :0 -window root shot.png` |
| window list | `xdotool search --onlyvisible --name "."` + `xdotool getwindowname` |
| type | `xdotool type --clearmodifiers --delay 45 "text"` |
| key | `xdotool key --clearmodifiers ctrl+l` |
| click/move | `xdotool mousemove X Y click 1` / `xdotool mousemove X Y` |
| open URL | `curl -X PUT http://127.0.0.1:9223/json/new?<url>` |
| read page | CDP WebSocket `Runtime.evaluate` (via `/json/list`) |
| leased screen | `ce cell call screen.pool Take` |
| line for Leif's own apps | `ce cell call desk.queue Add` |

## Notes from the field (Debian, 2026-01-01)

- **`:0` is Leif's live GNOME + Chrome session** — read-only. A fresh seat (lease) or a waiting ticket
  in `desk.queue` is the respectful path.
- **`:0` screenshots are near-black** (mean brightness ~18) — windows are mapped but the compositor is
  guarded (`mutter guard window`). Use it as evidence, not as a reliable OCR source.
- **`xdotool` input on `:0` is unreliable** — no `_NET_ACTIVE_WINDOW` support means `windowactivate`
  errors out. Inputs are best sent to a leased Xvfb (no window manager).
- **CDP WebSocket on a loaded host can time out** (`Runtime.evaluate` hangs) even though HTTP
  `/json/list` and `/json/version` answer. Retry; on a fresh leased Chromium it is fast.
- **No `tesseract` on Debian** — read content via CDP or window titles, not OCR.
- **Memory starvation is the real blocker**: debian had 1095–1452 MB available and load 212–400+;
  `screen.pool` won't lease there (`MIN_FREE_MB=3072`) — it runs on `foreman-ops-1`.

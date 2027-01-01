---
name: remote-phone
description: Lease, see and drive ANY phone (Android via adb/emulator, iOS via phone-operate, cloud phone farms, simulators) with one capability-gated contract — exclusive time-bounded lease, screenshot, tap, swipe, type, key, launch app, open URL, home, back, accessibility tree — routed through ce:// capabilities, never by IP or USB serial. Use whenever a task needs a real phone, a phone farm, or an app that only exists on a phone.
license: MIT
metadata:
  version: 1.0.0
  origin: ECC-ce-net
---

# Remote Phone — general phone-use capability behind CE-Net

One vocabulary for **any** phone, asked for **by capability** (`device.id` + `transport`), never by
machine, IP, port or USB serial. The mesh picks the node and the transport.

A phone is a **leased, consent-gated device**: one task holds a lease at a time, like a stand
at a counter.

## When to Activate

- A task must actually use a phone: WhatsApp, an app installed only on a phone, an operator
  portal, a 2FA-style flow.
- You need a fleet of phones for parallel work (a phone farm: BenchFleet/Duzz style cloud phones,
  adb devices, emulators, or simulators).
- You need a screenshot / accessibility tree of a phone as proof.
- You must pick an account / SIM slot for a task without ever seeing its secret.

## Hard rules (not optional)

1. **Never address a phone by IP, port or USB serial.** Pick a phone by its capability:
   `device.id` + `transport` (`adb`, `emulator`, `cloud`, `ios`, `sim`). Nodes can move.
2. **Read-only first.** `shot` and `ax` need only the `view` right and **no lease**.
   Every other verb needs a live exclusive lease and the `drive` right.
3. **One task, one phone, one lease.** Leases are exclusive and capped at 720 minutes.
   A phone with a live lease refuses a second one (`AlreadyExists`).
   Release it by `lease_id` when done.
4. **Accounts never expose credentials.** An account slot holds a `vault://…` reference only;
   a raw secret in `AccountSlot` fails closed (`InvalidInput`). The phone app logs in from
   the vault-backed profile, never from this cell's memory.
5. **Gray zones are refused, not worked around.** Never bypass a device lock, TCC prompt, MDM.
   The 4 passkey locks (`Pay`, `SignLegal`, `PermanentDelete`, `ExternalSend`) remain at
   `ce://approve`. Typing an answer into a phone is not an answer.
6. **Read the state back another way before claiming success.** A blank capture is not proof;
   check `ax` or `accounts.check` too. No fabricated state.

## The uniform ops (`remote.phone` v1)

| Goal | Contract op | Today's path |
|---|---|---|
| health / fleet counts | `HealthOp` | `ce cell call remote.phone HealthOp '{}'` |
| list phones in my scope | `ListPhones` *(filter by node, phone_id, transport)* | `ce cell call remote.phone ListPhones '{}'` |
| take a phone for a task | `Lease` | `ce cell call remote.phone Lease '{"phone_id":"sim-01","transport":"sim","purpose":"whatsapp"}'` |
| give it back | `Release` | `ce cell call remote.phone Release '{"lease_id":"l-…"}'` |
| screenshot | `Act{"verb":"shot"}` | view right only, no lease |
| accessibility tree | `Act{"verb":"ax"}` | view right only, no lease |
| tap / swipe | `Act{"verb":"tap"|"swipe"}` | needs lease + drive |
| type / key | `Act{"verb":"type"|"key"}` | needs lease + drive |
| launch app / open URL | `Act{"verb":"launch"|"open_url"}` | needs lease + drive |
| home / back | `Act{"verb":"home"|"back"}` | needs lease + drive |
| raw transport command | `Act{"verb":"raw"}` | needs lease + drive |
| list account slots | `Accounts` | view |
| assign an account | `AccountSlot` | admin, `vault://…` only |
| check an account's login | `AccountCheck` | view |
| delegate a narrower grant | `DelegateGrant` | admin, attenuated only |
| revoke a grant now | `RevokeGrant` | admin |

## Grant rights

| right | may |
|---|---|
| `remote.phone:health` | HealthOp |
| `remote.phone:list-phones` | ListPhones |
| `remote.phone:view` | Shot, Ax, Accounts, AccountCheck |
| `remote.phone:drive` | Lease, Release, Act |
| `remote.phone:admin` | AccountSlot, DelegateGrant, RevokeGrant |

`admin` is a **superset**, not a bypass: a narrowed caller cannot be widened by delegation.
Delegation is strict: subset of rights, subset of allowed phones, expiry ≤ parent's,
expiry ≠ 0 — otherwise `EscalationDenied`. Expired (`ExpiredGrant`), missing
(`MissingGrant`), revoked (`RevokedGrant`) and wrong-scope (`DeviceScopeDenied`)
grants fail closed before any device is touched.

## Transports (implemented honestly)

| transport | backend | state |
|---|---|---|
| `sim` | simulator | **live** — all verbs report applied, no real device |
| `adb` | Android `adb` | offline unless adb is installed on an admitted node |
| `emulator` | Android emulator / Waydroid | offline unless installed |
| `cloud` | BenchFleet / Duzz-style farm API | offline unless a provider is configured |
| `ios` | `phone-operate` (iPhone Mirroring + OCR) | offline unless a Mac broker is connected |

The cell never pretends: an offline phone refuses `Lease` (`NotFound`) and every verb
returns `applied: false` with an honest `detail`.

## For agents

```sh
# see what exists (by capability, not by IP)
ce cell call remote.phone HealthOp '{}'
ce cell call remote.phone ListPhones '{}'

# take one phone for one task
ce cell call remote.phone Lease '{"phone_id":"sim-01","transport":"sim","purpose":"whatsapp","minutes":15}'

# see + act
ce cell call remote.phone Act '{"phone_id":"sim-01","verb":"shot"}'
ce cell call remote.phone Act '{"phone_id":"sim-01","verb":"open_url","detail":"https://web.whatsapp.com"}'

# give it back
ce cell call remote.phone Release '{"lease_id":"l-…"}'
```

A typed reasoner may call the Rust contract types in `crates/remote-phone-api/src/lib.rs`
(the `ce-wire` contract) while the running cell is the Pure Blood 0.0.26 package in
`crates/remote-phone/` — one op vocabulary, two bindings.

## Anti-patterns

- Never `adb -s <serial>` in a loop; ask the cap for a phone by transport.
- Never hardcode a node's IP or port; the mesh knows where the phone is.
- Never put a password/API key in an account slot — only `vault://…` and fail-closed.
- Never leave a lease held: `Release` on every exit, including failures.
- Never close an app with `raw kill` instead of `close` unless the transport demands it.

## Verification checklist

- [ ] `HealthOp` counts what you expect (`phones`, `online`, `leases`).
- [ ] `ListPhones` returns only phones inside your grant scope.
- [ ] With no grant, with a revoked grant and with an expired grant every op fails closed.
- [ ] A second lease on the same phone returns `AlreadyExists`.
- [ ] `AccountSlot` refuses any secret that is not a `vault://…` reference.
- [ ] A `view`-only grant can `shot`/`ax` but cannot `tap`.
- [ ] Delegation cannot widen rights, phones or expiry.
- [ ] Release removes the phone from leases; another task can then lease it.

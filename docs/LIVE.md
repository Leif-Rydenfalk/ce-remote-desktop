# `ce://remote-desktop` — live on the PQC mesh

- **Native URI:** `ce://remote-desktop` (also `ce://remote-desktop/.well-known/ce-capability.json`)
- **Host:** `debian` (`100.98.158.89:18736`), private ce-scale PQC route, `required_cap = net.scale:app:remote-desktop`
- **Open on Mac (CE Browser):** `ce-open ce://remote-desktop` — verified in the running CE Browser window (`remote.desktop · CE-Net`)
- **Fail-closed proof:** `ce-scale open ce://remote-desktop --caps-dir /tmp/empty-caps` → `capability_denied`
- **Second device proof:** `ce-scale-deploy verify remote-desktop` from debian → `status 200`, `fail_closed_pqc: true`

## What the browser page is

`app/index.html` is the static front door: it documents the capability contract and rights, lists the typed operations and passkey locks, and — when a cell bridge is running — calls `remote.desktop` over CE-Net. Static HTML cannot invoke the typed ce-wire door directly, so the page almost always shows the capability manifest and degrades to the typed cell call instead.

## Operator calls (agents + humans)

```sh
ce cell call remote.desktop HealthOp '{}'
ce cell call remote.desktop ListSessions '{}'
ce cell call remote.desktop Take '{"owner":"foreman/you","kind":"xvfb","minutes":30}'
```

On another machine use `--on <node>` if placement matters, or let the mesh route it by capability name (never by IP/port).

## Re-deploy from scratch

```sh
rsync -az ./app/ debian:dev/ce-remote-desktop/app/
ssh debian 'cd ~/dev/ce-remote-desktop && ~/.local/bin/ce-scale-deploy remote-desktop ./app'
```

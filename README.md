<p align="center">
  <img src="docs/assets/hero.svg" alt="Adoreble Wi-Fi — loopback control plane for the GSV mesh: token-gated POSTs, fail-open release" width="100%">
</p>

# Adoreble Wi-Fi

> GSV-ecosystem Wi-Fi control plugin: a **loopback-only** control plane for
> scanning, staging/applying settings and running a managed Wi-Fi topology
> (client / hotspot / bridge) for GSV mesh peers.

The API binds **`127.0.0.1:9770` and nothing else** — phones and mesh peers
never talk to this plugin directly, they talk to the
[GSV](https://github.com/platinoff/GSV) hub. Mutating routes require a
per-host random token; settings are staged in memory and only persisted and
applied on explicit Save; any SLA failure against the hub fails open to the
last-known-good profile instead of leaving the host offline.

## Quick start

Prerequisites: stable Rust (see `rust-toolchain.toml`; edition 2024
workspace). Windows is the primary host (WinRT tethering hotspot); Linux
currently gets a read-only sysfs Wi-Fi probe.

```bash
# Build + test the whole workspace
cargo test --workspace

# Run the loopback API (creates data/adoreble.token on first start)
cargo run -p adoreble-api

# In another terminal: health, status, capability scan
curl http://127.0.0.1:9770/health
cargo run -p adoreble-cli --bin adoreble-wifi -- status
cargo run -p adoreble-cli --bin adoreble-wifi -- scan
cargo run -p adoreble-cli --bin adoreble-wifi -- probe-hub
```

Then open the operator UI at `http://127.0.0.1:9770/ui` and unlock it with
the token from `data/adoreble.token` (gitignored, created on first start;
the UI keeps it in `localStorage`). All `POST`s — settings stage/apply,
probe-hub, hotspot start/stop — require the `x-adoreble-token` header, as
does `GET /api/join` (QR onboarding payloads). Read-only `GET`s
(`/health`, `/api/status`, `/api/adapters`, `/api/settings` redacted,
`/api/logs`) answer on loopback without a token.

Useful knobs, all verified against the code:

| Knob | Effect |
|---|---|
| `ADOREBLE_DATA_DIR` | Data directory override (default `data/`): token, `adoreble.json` settings |
| `ADOREBLE_URL` | Health URL for `adoreble-wifi status` (default `http://127.0.0.1:9770/health`) |
| `cargo run -p adoreble-api --features topcoat-ui` | Optional Topcoat UI shell (pinned `topcoat =0.12.1`, default off) |
| `cargo run -p adoreble-xtask --bin xtask -- verify` | fmt + clippy + workspace test |
| `cargo run -p adoreble-xtask --bin xtask -- watch` | Silent watcher: probes `/health`, respawns the API, logs to `data/adoreble-watchdog.log` |

On Windows, `adoreble-wifi hotspot start|stop|status|qr` drives the WinRT
Mobile Hotspot; SSID/passphrase are generated and persisted to
`data/adoreble.json` if not set. Prefer generated secrets over passing a
passphrase on the command line (argv is visible to other local processes
and shell history). `hotspot qr` writes `data/peer-join.html`, which
contains the Wi-Fi passphrase by design — treat it as a secret file and
delete it after peer onboarding.

## Architecture

<p align="center">
  <img src="docs/assets/architecture.svg" alt="Architecture: web UI, CLI and xtask watcher over the loopback axum API (127.0.0.1:9770), domain core with stage/apply and fail-open policy, Windows and Linux backends, read-only GSV hub probe" width="100%">
</p>

| Crate | Purpose |
|---|---|
| `adoreble-core` | Domain model: `WifiMode`, `AdapterCapabilities`, `Settings` (stage/apply), fail-open policy, redaction |
| `adoreble-api` | Loopback HTTP API (axum, `127.0.0.1:9770`), token gate, `/ui`, QR join, SSE logs, SLA watchdog |
| `adoreble-cli` | `adoreble-wifi` binary: `scan`, `probe-hub`, `release` (dry-run), `hotspot`, `status`, `version` |
| `adoreble-windows` | Windows backend: WinRT `NetworkOperatorTetheringManager` hotspot, `netsh` read-only parsing |
| `adoreble-linux` | Linux/Pi4 backend: read-only sysfs probe; AP via `nl80211`/`hostapd` is owner-gated, not implemented |
| `adoreble-ui` | Thin WASM UI glue (placeholder exports) |
| `adoreble-xtask` | `verify`, silent `watch`, `autostart` |

Design invariants (see `AGENTS.md` and `docs/ADR-001`/`ADR-002`):
loopback only; no live mutation without Save; fail-open to the
last-known-good profile; no secrets in the repo or logs (redacted
everywhere); scratch stays in the repo or `target/`.

## Status

Version 0.1.0, MIT. Working today: loopback API + UI + CLI, token-gated
mutations, staged settings, Windows hotspot (ADO-3, live on the owner's
host), QR peer onboarding, silent watcher + autostart, SLA watchdog with
fail-open release *planning* (live profile switching stays owner-gated),
Linux read-only probe (ADO-5 phase 1). Not yet: Linux AP/bridge mode,
live `netsh wlan connect` switching. Details: `docs/HANDOFF_NEW_SESSION.md`,
`docs/WIFI_MATRIX.md`.

Rust share: 99.16% of product code lines counting `.rs` against
`.rs`+`.json` (the GSV ratio method); 89.46% if the single-file HTML UI
shell is counted as product code too. Docs and SVG assets are not product
code and do not move either number.

## Security

See [SECURITY.md](SECURITY.md) for the threat model, the 2026-12 audit
results and the honest list of known limitations. Short version: loopback
bind + token-gated mutations + redacted secrets, and never expose
`127.0.0.1:9770` through a proxy or port forward.

## Relation to GSV

Adoreble Wi-Fi is a satellite plugin of
[GSV (Galaxy StarWalker Vision)](https://github.com/platinoff/GSV): it
keeps the host's Wi-Fi topology healthy so mesh peers can reach the GSV hub
(`:9999`), probing the hub read-only via `/api/health` and failing open
when the hub is unreachable. It owns no GSV code and copies no VDT kit;
global ecosystem rules live in the GSV repo.

## License

MIT — see [LICENSE](./LICENSE).

# Security — Adoreble Wi-Fi

## Threat model

This plugin controls the host's Wi-Fi topology, so its control plane is
deliberately unreachable from the network:

- **Loopback only.** `adoreble-api` binds `127.0.0.1:9770` (hard-coded
  `SocketAddr`, no config knob). A routable bind requires a new
  owner-gated ADR (`docs/ADR-001-loopback-security.md`). Never expose the
  port through a proxy, tunnel or port forward — the token gate assumes a
  trusted local machine.
- **Token-gated mutations.** Every `POST` (settings stage/apply,
  probe-hub, hotspot start/stop) and `GET /api/join` require the
  `x-adoreble-token` header: a per-host 32-byte random token created on
  first start in `data/adoreble.token` (gitignored; `0600` on Unix).
  Comparison is constant-time. Read-only `GET`s (`/health`, `/api/status`,
  `/api/adapters`, `/api/settings` with the password wiped, `/api/logs`)
  answer unauthenticated on loopback — they expose topology metadata
  (including the hotspot SSID) to any local process, which is accepted
  under the trusted-local-machine assumption.
- **Stage, then apply.** Settings mutate nothing until
  `/api/settings/apply` persists them to `data/adoreble.json`
  (gitignored; `0600` on Unix). Fail-open: sustained GSV-hub SLA loss
  plans a release to the last-known-good profile; live profile switching
  is still owner-gated and not executed.
- **Secrets.** The hotspot passphrase lives only in `data/adoreble.json`
  at runtime and in the QR onboarding artifacts (`/api/join` QR payload,
  `data/peer-join.html`) that exist to hand it to a peer — treat those as
  secret files and delete `peer-join.html` after onboarding. Logs and API
  responses redact it (`password_set: bool`, never the value).

## Audit 2026-12-18

Scope: workspace code, tracked files, local git history (shallow clone —
full upstream history was not available to this audit), dependency
advisories.

- **Dependencies:** `cargo deny check advisories` — **ok** (no RUSTSEC
  advisories, no yanked crates; `pin-project-lite` was un-yanked to
  0.2.19 in `177a260`). `bans` and `sources` also ok. There is no
  `deny.toml`, so `licenses` runs against the default (empty) allowlist
  and fails by construction — adding a `deny.toml` with an explicit
  license allowlist is recommended so the full `cargo deny check` can
  gate CI. `cargo audit` was not installed on the audit box; deny's
  advisory DB check covers the same RUSTSEC data.
- **Secrets scan:** no real passwords, tokens or keys in tracked files or
  in the available history. Hits were test fixtures and the documented
  default SSID/profile names; concrete SSID and LAN address values appear
  in handoff docs and default probe candidates — operational metadata,
  not credentials, but worth scrubbing before any wider publication.
- **Fixed in this audit** (`981a7c6`): the API startup log printed the
  first 8 characters of the token (and would panic on a short/corrupt
  token file); token comparison was not constant-time. Both are fixed,
  with a unit test.
- **`unsafe`:** confined to the Windows backend's WinRT/COM calls
  (`RoInitialize`/`RoUninitialize` pairing in `adoreble-windows`); none
  in core/api/cli/linux. The UI CSP allows `'unsafe-inline'` for the
  current single-file shell (documented in code, with `no-store`,
  `nosniff`, `frame-ancestors 'none'`); externalizing the inline JS/CSS
  would let that be dropped.
- **`unwrap`/`expect` in production code:** 14 sites, mostly
  `Mutex::lock().unwrap()` in the API (a poisoned lock panics the
  handler rather than corrupting state) plus xtask/main startup paths.
  Acceptable for a loopback operator tool; revisit if the API ever grows
  untrusted input.

## Update 2026-12-28 (T8, cargo-deny 0.22.3)

`deny.toml` now pins `advisories.unmaintained = "all"` and
`unsound = "all"` explicitly, because cargo-deny 0.22.0 narrowed the
`unmaintained` default from `all` to `workspace` and added `unsound`
defaulting to `workspace` — an empty `[advisories]` would silently stop
reporting transitive findings. Measured per graph with cargo-deny 0.22.3
before and after the pin: `cargo deny --target <triple> check advisories`
is `advisories ok` (0 unmaintained, 0 unsound, 0 vulnerabilities,
0 yanked) on both `x86_64-pc-windows-gnu` and `x86_64-unknown-linux-gnu`,
before and after; the pin opened no new findings and no ignores were
added. `check licenses bans` is `bans ok, licenses ok` on both graphs
before and after (warnings only: 14 on windows-gnu — 13 duplicate-version
plus 1 `license-not-encountered` — and 13 duplicate-version on
linux-gnu). The gate deny step remains licenses/bans only; advisories
stay visible for the rustsec/OSV radar, and the gate prints the installed
cargo-deny version against the 0.22.3 pin (warns, does not fail, on
mismatch; a missing cargo-deny is still a loud SKIP).

## Known limitations / recommendations

1. **Token & settings files on Windows** rely on the `data/` directory's
   inherited ACLs; the `0600` hardening is Unix-only. Set an explicit
   user-only ACL on Windows, and create files with restrictive
   permissions atomically instead of write-then-chmod (brief window on
   Unix).
2. **Passphrase via CLI argv** (`hotspot start --passphrase`) is visible
   in process lists and shell history. Prefer generated secrets; a
   stdin/env input path would be safer.
3. **UI token in `localStorage`** is XSS-sensitive; the CSP above is the
   mitigation. Keep the UI same-origin and dependency-free.
4. **`probe-hub` candidates** are operator-supplied URLs fetched
   server-side (token-gated POST, 2s timeout, GET only). Fine on
   loopback; do not widen who can call it.
5. Add `deny.toml` and run `cargo deny check` in CI alongside
   fmt/clippy/test.

## Reporting

This is a personal-ecosystem plugin (MIT, no support SLA). Report issues
via the GitHub repository's issue tracker; do not include tokens,
passphrases, SSIDs of private networks, or `data/` contents in reports.

**T3 update — 2026-12-29:** `.config/nextest.toml` pins
`nextest-version = "0.9.150"`, the security floor for cargo-nextest
(RUSTSEC-2026-0412 / GHSA-vc25-qg58-w57c: 0.9.125..=0.9.149 allow
arbitrary code execution via a malicious portable recording under the
experimental record feature; fixed in 0.9.150). Older nextest refuses
to run in this repo (exit 92). The floor only moves up. sccache, if
used, must be 0.23.0+ (GHSA-cq5h-xgh7-v798 / GHSA-gr75-9mh4-3p26,
sccache-dist path traversal, fixed in 0.23.0; dist not enabled before
upgrade); sccache is not installed or configured by this repo.

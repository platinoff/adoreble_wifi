# adoreble_wifi — HANDOFF_NEW_SESSION

## 2026-12-28 (Muse Linux): T8 cargo-deny 0.22.3 — advisories scope pinned
- `deny.toml`: явно `unmaintained = "all"` + `unsound = "all"` з обґрунтуванням (0.22.0 звузив дефолт all→workspace) і піном cargo-deny 0.22.3; політику не послаблено, ignore не додано. Останній T8 з 10 доступних проєктів реєстру 16.
- Gate друкує версію cargo-deny проти піна (warn-only), контрактний тест `deny_toml_pins_advisory_scope_all` у xtask.
- Deny до/після (0.22.3, обидва графи): advisories ok, 0 unmaintained/unsound/vulnerability/yanked; licenses/bans ok, warnings 14 windows-gnu / 13 linux-gnu — пін нових знахідок не відкрив.
- Gate Linux (Rust 1.101.0): `cargo xtask gate` PASS 356.3 с холодний / 3.6 с теплий — fmt/clippy/test/deny PASS, тести 34/0/0.
- Windows/MSYS2 не перевірялось; приймання під Windows: `cargo xtask gate` у MSYS2 bash з `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu`.

## 2026-12-22 (SubQ Windows): `topcoat-ui` flipped to default
- `adoreble-api`: `topcoat-ui` тепер у `default` (Topcoat outer, axum API inside via `TowerRoute`); `/ui` віддає Topcoat-сторінку.
- Security headers `/ui` (no-store, nosniff, CSP) збережено новим `UiSecurityHeaders` layer-ом (`response_headers(cx)`), бо `topcoat::serve` обходить axum-хендлер.
- Parity-контракти в `topcoat_ui::tests`: head/body `/ui` збігаються з axum-сторінкою, headers ті самі, `/health` проходить через Topcoat до axum.
- `cargo xtask gate` PASS 134.4s (fmt/clippy/test/deny, windows-gnu toolchain).

## Приймання `linux-port` 2026-12-20 (SubQ Windows, MSYS2): MERGED
- `linux-port` (snapshot `4791263`: Muse 2026-12-18..20 — cursor rules, deny.toml, README/SECURITY/SVG, xtask gate, OpenCode V2) → `main` merge `0c216fe` (`--no-ff`). `linux-port` видалено локально й на remote.
- Windows-гейт: перша спроба `cargo xtask gate` впала на лінкуванні `link.exe` (exit 101): `rust-toolchain.toml` гілки host-agnostic `channel = "stable"`, а дефолтний rustup-host цього боксу — `x86_64-pc-windows-msvc` без MSVC build tools. Файл не змінювався гілкою; локальна збірка проєкту історично на gnu. Повторено з `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu`: **PASS 163.8s** — fmt PASS 3.8s · clippy PASS 58.9s (`--workspace --all-targets -D warnings`) · test PASS 77.9s (**31 passed / 0 failed**: api 7 + core 12 + linux 3 + ui 1 + windows 7 + xtask 1) · deny PASS обидва графи 10.4s+9.5s (`bans ok, licenses ok`).
- Власнику на майбутнє: або ставити MSVC build tools, або тримати gnu toolchain (як у GSV); `cargo xtask gate` під MSYS2 потребує `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu`.

## 🔴 ПРИЙМАННЯ 2026-12-18/19 — Muse (Linux) → SubQ (Windows S:/rust)

Власник скаже: **«продовжуй згідно планів»** — це і є інструкція прийняти цю гілку.
Автор роботи нижче: **Muse у Linux** (2026-12-18/19), Windows-збірка НЕ перевірялась — її перевіряє **SubQ під Windows**.

- **Гілка:** `linux-port` поверх `main` (`319c134`), лежить на remote у GitHub snapshot-комітами (історія банд — локально у Muse і в повідомленнях комітів); SubQ ще не мерджив. Приймання: `git fetch origin && git checkout linux-port`.
- **Коміти Muse (від бази до HEAD):**
  - `177a260` deps unyank pin-project-lite 0.2.19
  - `981a7c6` constant-time token compare, токен не логується
  - `199d162` README/SVG/SECURITY
  - `fb665a0` docs(handoff) приймання
  - `c39b768` deps(license): cargo-deny policy (GSV pattern), linux openssl позначено
  - `c88de0d` gate: `cargo xtask gate` (timing, deny per-graph, PASS/FAIL summary)
  - `5feec5d` deps(tls): per-target TLS split + openssl-бан у deny.toml (remote snapshot `b4cf916`)
  - `12fadc9` docs(cursor): власні `.cursor/rules/*.mdc` проєкту (4 файли, remote snapshot `6561624`)
  - цей коміт (2026-12-20) chore(opencode): конфіг V1→V2 — `skills` масивом, MCP під `mcp.servers`; значення і Windows-шляхи (`S:/rust/GSV/...`) дослівно без змін, тільки формат (як у LinFS/telenetis/llama-rs). Гейт Linux: `cargo xtask gate` PASS 9.6 с — fmt PASS, clippy PASS, test 30/0, deny PASS (licenses+bans, обидва графи).
- **Cursor rules (2026-12-19):** додано мінімальний власний набір за зразком GSV `.cursor/rules`, без хардкоду імені/диска/версії rustc: `adoreble-environment.mdc` (MSYS2 UCRT64 + windows-gnu на боксі власника, без npm, Linux override `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`), `rust-first.mdc` (edition 2024, `cargo xtask`, TLS schannel/rustls, openssl-бан), `git-band-gate.mdc` (одна банда/один коміт, `cargo xtask gate` з deny, стейджинг поіменно), `adoreble-invariants.mdc` (loopback `127.0.0.1:9770`, ADR-001 owner-gate, staged→apply, constant-time токен, fail-open). Гейт Linux: `cargo xtask gate` PASS 2.6 с — fmt PASS, clippy PASS, test 30/0, deny licenses+bans ok обидва графи. SubQ: правила підхопляться у вікні проєкту самі; перевірити, що MSYS2-гейт під Windows так само зелений.
- **Що зроблено:** верифікація: проєкт уже був зелений на Linux; токен-порівняння constant-time, префікс токена з логів прибрано; README без scaffold-брехні; deny.toml + `cargo xtask gate`; **TLS split як у GSV/telenetis**: у `adoreble-api`/`adoreble-cli` reqwest 0.13 на Windows — дослівно той самий набір `["json", "http2", "native-tls"]` (schannel), поза Windows — `["json", "http2", "rustls"]`; у deny.toml додано GSV-бан `openssl`/`openssl-sys`. `cargo tree`: openssl/openssl-sys нема в жодному з двох графів (windows-gnu, linux-gnu); у lockfile лишились тільки як unix-ребро native-tls, жоден перевірений граф їх не компілює.
- **Гейт на Linux (Muse, 2026-12-19):** `cargo xtask gate` PASS за 215.2 с (перша збірка aws-lc-sys через cmake): fmt PASS, clippy PASS, test PASS (30/0), deny PASS обидва графи (`bans ok, licenses ok` ×2, з активним openssl-баном).
- **Ризики саме Windows-збірки:** WiFi-специфіка Windows; SSID у handoff-доках — почистити за бажанням власника. TLS: windows-граф незмінний (native-tls/schannel, ті самі фічі), але Cargo.lock виріс на rustls/aws-lc/quinn-пакети для off-windows графа — Windows їх не компілює і cmake/NASM не треба; перший `cargo build` під Windows може докачати лише windows-граф.
- **Наступні банди за планом:** за планом проєкту; loopback security ADR-001 тримати як є без власника.

**Кроки приймання SubQ (MSYS2 bash, канон):**
```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN  # rust-toolchain.toml пінить stable-x86_64-pc-windows-gnu; ${USER} в MSYS порожній
cd /s/rust/adoreble_wifi
git fetch origin && git checkout linux-port && git status -sb
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
# ratio: канонічний loc-audit проєкту/GSV --stretch-96, де він є
git checkout main && git merge --no-ff linux-port
git push origin main && git branch -d linux-port && git push origin --delete linux-port
```

**Критерії готовності приймання:** MSYS2-гейт зелений на Windows, merge у базову гілку, гілку `linux-port` видалено локально й на remote, цей handoff оновлено одним рядком про merge (дата, merge-коміт). Якщо гейт червоний — не мерджити, зафіксувати першу помилку тут і окремою бандою фіксити; Windows-гілки коду не переписувати заради Linux.
**Не чіпати без власника:** RS27-5 рішення, owner-gate проєкти, секрети/`.env*`/`data/*`, `git add -A` заборонено.

---

## Сталий стан (2026-11-27 — HEAD `eb471e3` clean/pushed; ADO-3 Hotspot LIVE; WSH/VBS вотчер замінено на Rust; ADO-5 phase 1 додано)

| **Silent watcher 2026-11-25 (`e738362`)** | `scripts/adoreble-watch.vbs` видалено: після ребуту WSH показував діалог `Illegal assignment: 'log'` (800A01F5, рядок 5 — `Log` зарезервоване в VBScript). `adoreble-xtask watch` тепер сам пробує `127.0.0.1:9770/health`, при потребі тихо респавнить `adoreble-api.exe` (`CREATE_NO_WINDOW`) і пише в `data/adoreble-watchdog.log` (gitignored). HKCU Run `AdorebleWiFi` → `"...\xtask.exe" watch`; жодних системних вікон. `cargo xtask verify` green. |

| **ADO-5 phase 1 (2026-11-27, `eb471e3`)** | `crates/adoreble-linux/src/lib.rs`: read-only sysfs Wi-Fi probe — чистий `probe_from_net_dir(&Path)` знаходить `/sys/class/net/<if>` з маркером `wireless/`/`phy80211`, читає `operstate`; Linux `probe()` викликає його, інші хости лишаються порожніми. Невідомі можливості чесно `false`/`None`/порожньо (guid None, bands [], hosted_network false, wpa3 false). TDD: синтетичне sysfs-дерево в `target/` (wlan0 знайдено, eth0 пропущено, missing dir → порожньо) — 3 тести green. Гейти: fmt/clippy `-D warnings` RC=0, `cargo test` EXIT=0 (локально gnu-toolchain; CI без змін). **AP через `nl80211`/`hostapd` (phase 2) не робився — owner-gated системні зміни.** |
| Що | Значення |
|---|---|
| Repo | `S:/rust/adoreble_wifi` → `github.com/platinoff/adoreble_wifi` (**MIT, public**, owner 2026-11-18) |
| Crate | **0.1.0** — workspace: `adoreble-core` · `adoreble-windows` · `adoreble-linux` · `adoreble-api` · `adoreble-cli` · `adoreble-ui` (wasm-bindgen cdylib) · `adoreble-xtask` |
| Rust | **1.100.0** (host default = `stable-x86_64-pc-windows-gnu`; CI: ubuntu=`stable`, windows=`stable-x86_64-pc-windows-msvc`) |
| API | **loopback `127.0.0.1:9770`** — `GET /health` · `GET /api/{status,adapters,settings,settings/stage,settings/apply}` · токен POSTs (`x-adoreble-token`; файл `data/adoreble.token`, 0600 unix) |
| Безпека | loopback-only; settings **staged-in-memory → apply** (POST `/api/settings/apply`); паролі тільки в `data/adoreble.json` (gitignored, user-only); redact у всьому виводі |
| Статус | **ADO-3 Hotspot LIVE** — SSID `GSV-Peers-6442` · 2.4 GHz · WPA2 · шлюз `192.168.137.1` · хаб `:9999` reachable з AP-підмережі · CLI `hotspot {start,stop,status,qr}` + API `/api/hotspot/*` · пірів очікуємо (QR-онбординг) |
| **ADO-6 Auto-start DONE 2026-11-19** | Бут API підіймає хотспот (`auto_start` + enabled + mode=hotspot) · SLA watchdog (30с probe → auto-release на STA при 3× fail × threshold) · **autostart task**: `cargo run --bin xtask autostart install|uninstall|status` (HKCU Run або schtasks) · **25 тестів green** · встановлено на цьому боксі (HKCU Run AdorebleWiFi) |
| Owner-рішення | канал **(C)** WinRT Tethering (не Pi 4); `auto_start=on` + **Save/Apply** замість live-мутації; **MIT**; ADO-3 go — хотспот + авто-підключення пірів |
| ADO-2 | dry-run LAN-client scaffold — `probe-hub` / `POST /api/probe-hub`, `ReleasePlan`, `evaluate_release`; live `netsh wlan connect` не виконується |
| План | [`GSV docs/superpowers/plans/2026-11-18-adoreble-wifi-plan.md`](../../GSV/docs/superpowers/plans/2026-11-18-adoreble-wifi-plan.md) |

## Наступні кроки

| Банд | Опис |
|---|---|
| **ADO-1** | ✅ done (`60cdf60`) — capability matrix у `docs/WIFI_MATRIX.md`; AC-8265: hosted-network No, WinRT Tethering **Enabled**, MaxClientCount 8 |
| **ADO-2** | ✅ done (dry-run only) — `adoreble-wifi probe-hub` / `POST /api/probe-hub`, `ReleasePlan`, `evaluate_release`; **live switch (`netsh wlan connect`) не виконується — owner-gate** |
| **ADO-3** | ✅ **LIVE** — хотспот `GSV-Peers-6442` (2.4 GHz/WPA2, BELL409 shared); хаб reachable з AP-підмережі (`192.168.137.1:9999`); `client_count=0` до онбордингу пірів (QR у `data/peer-join.html`); відкат — `hotspot stop` |
| **ADO-4** | Web UI (WASM/HTML на `127.0.0.1:9770/ui/`, темна тема, QR-набір, SSE логи) |
| **ADO-5** | Pi 4 relay (`hostapd` 4addr br0) — делегується у пізніший банд (owner: Pi не чіпати зараз) |
| **ADO-6** | auto-start (schtask ONLOGON / systemd user unit), SLA watchdog auto-release, GSV PRODUCTS.md row |

## Важливо

- ADO-3 працює у **Live** — хотспот працює; `peer-join.html` містить Wi-Fi пароль — видалити після онбордингу пірів.
- ADO-2 (`netsh wlan connect`) навмисно не реалізований — ADO-3 обмежився хотспотом за рішенням owner.
- **Паролі ніколи не комітимо** — `data/` у `.gitignore`; `data/adoreble.token` створюється на першому старті.
- GSV kit: global-first [`GOBALSkit`](../../GSV/AGENTS.md); MSYS2 bash only; ніколи не kill `S:/rust/GSV/target/live/`.
- **deny.toml (2026-12-18, закрито 2026-12-19):** додано за зразком GSV (licenses+bans, обидва графи зелені). Per-target TLS split зроблено (windows native-tls=schannel дослівно, off-windows rustls в adoreble-api/adoreble-cli), GSV-бан openssl/openssl-sys додано, deny обидва графи PASS з баном.

- **Gate automation (2026-12-18, linux-port):** наявний `xtask verify`
  розширено до канонічного гейту однією командою `cargo xtask gate`
  (alias у `.cargo/config.toml` → `run -p adoreble-xtask --bin xtask --`;
  `verify` лишається синонімом). Кроки: `fmt --all -- --check` →
  `clippy --workspace --all-targets -- -D warnings` → `test --workspace` →
  deny per graph (`cargo deny --target <triple> check licenses bans` по
  кожному `[graph]` target з `deny.toml`; чесний SKIP без cargo-deny).
  Таймінг кроків, підсумок PASS/FAIL, non-zero exit при фейлі. loc-audit у
  проєкті нема — не вигадували. SubQ під Windows (MSYS2 bash):
  `unset RUSTUP_TOOLCHAIN`, `cd /s/rust/adoreble_wifi`, `cargo xtask gate`.
  Linux-перевірка 2026-12-18: gate PASS (30 тестів, deny обидва графи).

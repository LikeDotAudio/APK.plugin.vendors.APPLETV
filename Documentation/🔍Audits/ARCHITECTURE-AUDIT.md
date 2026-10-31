# 🔍 Architecture audit — PLUGIN.APPLETV (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
Apple TV / AirPlay receivers on the LAN. It browses eight mDNS service types, joins them by hostname into one row per device and decodes TXT records (browse agent). It also turns console `Control/<Verb>` writes into AirPlay HTTP requests on port 7000 (control agent). Rust crate `apkaudio-appletv` (about 1,370 lines, 17 `#[test]`s) plus a GUI panel template. 24 tracked files. All source, `Cargo.toml`, `config.ini`, `gui/`, compose and CI were read or grepped.

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| APK.plugin.SDK (`apk-plugin-runner`, `apkaudio-contracts`) | git deps at tag `sdk-v0.5`. The runner owns config, last will, `incoming/api`, presence (`APK.audio/Discovery/appletv/{deviceId}`) and panels | Shared Kernel (versioned) |
| APK.plugin.protocol.MAC_LOOKUP | `apkaudio-maclookup` at `rev = 7ba39dd…`, recovers the MAC from SLAAC | Customer–Supplier (pinned) |
| Consoles / OS / DockTor panes | `APK.audio/System/Protocols/appletv/Device/{host}/{field}` (not kept), `…/paired` (retained), `…/Control/<Verb>` (heard) | Published Language |
| Panel orchestrator | `gui/manifest.json` + `gui/appletv/appletv.json`, merged into the device-type table and published at `Gui/Panels/<device>` | Conformist (house rule) |
| DISCOVERY.Engine | compose `extends: ../../../DISCOVERY.Engine/Docker/plugin-base.yml`, shared `apk-plugins:local` image, workspace member | Conformist |
| Apple receivers | mDNS (`mdns-sd`), raw HTTP over `TcpStream` to :7000 (`src/airplay.rs`) | External, behind `airplay.rs` |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 3 | Builds from its own repo, with SDK and MAC_LOOKUP pinned; client ids unique per node and process; the compose `extends:` into DISCOVERY.Engine is the recorded house pattern. In-process handoff between browse and control (`remember_address`) is deliberate and documented |
| Boundary Integrity | 3 | AirPlay is isolated in `src/airplay.rs` and mDNS in `run_browse_agent`. Payloads are decoded scalars per leaf (model name, codec lists), not raw TXT, and the raw `ft` is published under its own clearly named leaf |
| Duplication Control | 3 | Every topic from `topics::protocols`; session and `say`/`restate` from the runner |
| Testing & Contracts | 3 | 21 unit tests incl. the panel's every write held to `plan`, a self test, CI via the SDK at `@sdk-v0.5` |
| Change management | 2 | SDK and CI by tag; crate stays at 0.1.0; the README documents leaves and retain semantics, but there is no deprecation path if a leaf is renamed |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good: identity and presence.** `deviceId` is the MAC recovered from SLAAC by `apkaudio-maclookup`, else the hostname, never the friendly name or IP (README "What it publishes"). A host is published only once an identifying role resolves, so `_sleep-proxy` alone is not an Apple TV.
2. **Good: the runner owns the bus boilerplate.** `src/bin/apk-appletv.rs` is a single `apk_plugin_runner::main!` line. Config, will, API, telemetry, self test and panels expiry (`panels_expire_after_s` in `config.ini`) come from the SDK; both agents' sessions are the runner's `Session`.
3. **Good: the config is honest.** `config.ini` says why there are no `topic*` keys ("a declared triple that nothing reads is dead config").
4. **No leaf deprecation path.** A renamed leaf would vanish from consoles without a stated transition; no audit item was raised for it.

Findings 4–8 of the 2026-10-30 audit (topic literals, duplicated helpers, fixed client ids, no panel contract test, CI `@main`) are delivered — see [🌍Publishing/DELIVERY.md](../%F0%9F%8C%8DPublishing/DELIVERY.md).

**Needs owner:** repin `apkaudio-maclookup` from `rev = "7ba39dd…"` to `tag = "maclookup-v0.2.0"` once the owner pushes LIB.MAC_LOOKUP and publishes that tag (W03 handoff). Workspace builds already get the new cache and `Mac` through the engine `[patch]`; only a standalone build waits on the tag.

# Delivery — PLUGIN.APPLETV

How it is built, tested and shipped, and where it lands.

← [Publishing](INDEX.md) · [Wiki home](../README.md)

## Build

- **No Dockerfile of its own.** `apk-appletv` is built into the shared plugin image `apk-plugins:local` by `PODS/POD.THICK/DISCOVERY.Engine/Docker/Dockerfile` (`cargo build --release --locked --bins --keep-going` over the `DISCOVERY.Engine/SRC` workspace; this crate is a member). A crate that fails to compile becomes a sleeping stub listed in `/usr/local/bin/FAILED`.

## Test

By hand, before a push, and by `.github/workflows/ci.yml` (`plugin-ci.yml@sdk-v0.9`):

```sh
cd PODS/POD.THICK/DISCOVERY.Engine/SRC
cargo test -p apkaudio-appletv
```

`python3 .apk.scripts/smoke.py PODS/POD.THICK/PLUGINS/PLUGIN.APPLETV` writes [SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md): is HEAD pushed, is `Plugin-APPLETV` up and healthy.

## Ship

- **Where it lands:** container `Plugin-APPLETV` in the compose project `apk-audio`, host networking, started by DockTor when a node declares the `vendors` role; `DISCOVERY.Engine/Docker/docker-compose.yml` `include:`s `Docker/docker-compose.yml` (marked `x-apk-plugin: true`). Its `audio.apk.purpose*` labels are what DockTor shows.
- **No port, no volume** beyond the shared log and OUI-cache volumes from `plugin-base.yml`. It dials receivers on TCP 7000.
- **Live URL:** none; it is reached through the bus and its device console.
- **Source:** pushed with the monorepo's `.apk.scripts/deploy_all.py`.

## Not automated

- The monorepo root CI builds and tests nothing here (deliberately); this repo's own `ci.yml` calls `plugin-ci.yml@sdk-v0.9` (the tag that carries the runner `Session` and `plugin-volumes.yml`).
- No registry: the image is built on each bench.
- Control against a real receiver is checked by hand; a current tvOS answers `pairing required`.

## Delivered 2026-10-31: portable file names (no `:` `|` or case twins)

- The monorepo now checks out on Windows and macOS: no tracked name holds `<>:"|?*`, a trailing dot or space, a device name or a case-only twin. Colon folders became dot folders (the POD.x convention).
- Renamed: `SRC/Discovery:AppleTV` → `SRC/Discovery.AppleTV`; `.gitignore` and docs follow, and DISCOVERY.Engine's `SRC/members/PLUGIN.APPLETV` link points at the new folder.
- Verified: `cargo check -p apkaudio-appletv` in the DISCOVERY.Engine workspace.
- Reaching a running node needs `up-stack.sh DISCOVERY.Engine` (the image still carries the old names until rebuilt).

## Delivered from the 2026-10-30 audit

Part of the shared plugin image (`apk-plugins:local`, container `Plugin-APPLETV`).

- **Unique per-node client ids** — the fixed `apkaudio-appletv` (`src/lib.rs`) and `apkaudio-appletv-control` (`src/control.rs`) are the runner's `Session::new("appletv", "browse").spawn_drained()` and `Session::new("appletv", "control").connect()` — id `apk-appletv-<role>-<node>-<pid>-<nonce>`, credentials and keep-alive from the runner; the control loop keeps its own paced `broker_backoff::step` (with `session::is_refusal`) so the watchdog ticks per event. Standalone build needs the next SDK tag (publishing tags = needs owner).
- **Topics from `apkaudio_contracts`** — the row prefix is `device_prefix(key)` = `topics::protocols("appletv", ["Device", key])` (scan and alias cleanup), the `paired` readout `topics::protocols("appletv", ["Device", dev, "paired"])`, the filter/strip root `device_root()`; no hand-concatenated prefix is left. Test `a_device_prefix_is_built_by_the_contract`.
- **`say`/`restate` from the runner** — local copies deleted; `apk_plugin_runner::unkept::{say, restate}`. `nothing_this_agent_publishes_is_kept` now holds that `lib.rs` publishes only through them.
- **Panel ↔ control contract test** — `control::plan` (pure) decides every write; `every_write_the_panel_can_emit_is_understood` reads `gui/appletv/appletv.json`, emits each `device_control` in its widget's form (fader number, button press, text input) and asserts none is unknown or dropped. It found `PairPin` falling through to "no AirPlay command"; it is now held (`Plan::Hold`) until pairing lands. Also `a_retained_or_released_press_is_not_a_press_but_a_level_is_a_level`; the tautological MediaRemote test now asserts `plan`.
- **CI pinned** — `ci.yml` → `plugin-ci.yml@sdk-v0.5`.
- **Compose volumes** — `include: ../../../DISCOVERY.Engine/Docker/plugin-volumes.yml` replaces the copied block (`docker compose config` byte-identical); the relative `extends` is Kept by design (house plugin pattern, PRINCIPLES.md).

Verified: `cargo test -p apkaudio-appletv` 21 passed (was 17), no warnings.
- **LIB.MAC_LOOKUP pinned by tag** (owner-authorised tag wave, 2026-10-31) — `apkaudio-maclookup` repinned from `rev = "7ba39dd…"` to `tag = "maclookup-v0.2.0"` (b670f2c), beside the SDK at `sdk-v0.6`; the engine `[patch]`/`members/` design is unchanged. A standalone build now gets the multi-writer cache and `Mac` as well as the runner `Session`/`unkept` this crate adopted: verified by copying the crate alone (no `.cargo` patch, no lock) and running `cargo test` against GitHub — passes, as does the workspace `cargo test -p`.
- **SDK repinned to `sdk-v0.7`** (d721e64) — the crate's `Cargo.toml` takes the runner and contracts, and `.github/workflows/ci.yml` calls `plugin-ci.yml`, at the same tag; it ships `docker/plugin-volumes.yml`, so plugin CI's standalone compose check resolves. Verified 2026-10-31: `git archive HEAD` alone, `cargo test` against GitHub — 21 pass; plugin-ci's compose step reproduced (`plugin-base.yml` + `plugin-volumes.yml` from `sdk-v0.7`, `docker compose config -q`) passes.
- **SDK `sdk-v0.9`** (PLAN-3432.01) — `SRC/Discovery.AppleTV/Cargo.toml` takes the SDK at `tag = "sdk-v0.9"`; `.github/workflows/ci.yml` calls `plugin-ci.yml@sdk-v0.9`; LIB.MAC_LOOKUP at `maclookup-v0.3.0` (each released on `sdk-v0.9`). Verified 2026-10-31: the tree alone (`git archive`, no `.cargo` patch) against GitHub, `cargo test --workspace --locked` in `SRC/Discovery.AppleTV` — 21 pass; one `apkaudio-contracts` in the lock.

## Delivered 2026-11-11 – 2026-11-12

From this repository's own commits (the commit message is the record):

- pin sdk-v2.4 and the providers re-released on it (ROAD-3731: contracts 2.4.0 published) (`807e10e`)
- ROAD-3731: error/warn prints go through apk_plugin_runner::elog! (4 lines) so they reach System/Log/<token>/<level> (`658127b`)

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — on `sdk-v2.0` (contracts 2.0.0); every manifest says 2.0.0; GitHub release `v2.0.0`.

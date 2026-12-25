# PLUGIN.APPLETV contracts

Paths are under `SRC/Discovery.AppleTV/`.

## Network

| Item | Use | Kept at |
|---|---|---|
| mDNS browse | `_airplay`, `_raop`, `_homekit`, `_hap`, `_companion-link`, `_mediaremotetv`, `_touch-able` (`._tcp`), `_sleep-proxy._udp` | `src/lib.rs:86-95` |
| AirPlay HTTP, port 7000 | `POST /rate`, `/stop`, `/volume`, `/scrub`; `GET /playback-info` | `src/airplay.rs:42` |
| Telemetry `127.0.0.1:8193` | `/status`, `/telemetry` | `agent.toml` |

## Bus topics (root `APK.audio/System/Protocols/appletv`)

| Topic | Retained | Content |
|---|---|---|
| `Device/<host>/<field>` | no, restated every 30 s | `device`, `model`, `model_id`, `os_version`, `airplay_version`, `roles`, `audio_codecs`, `metadata`, `features_raw`, `addresses`, `mac`, `vendor`, `status`, `last_online`, `online_since` (`src/lib.rs:139`) |
| `Device/<host>/paired` | yes | `yes`, `pairing required`, `refused (<code>)`, `unreachable`, `needs MediaRemote pairing` (`src/control.rs:282`) |
| `Device/<host>/Control/<Verb>` (subscribed) | presses must not be retained | number, `true`/`on`, or `{"value": …}` |
| `APK.audio/Discovery/appletv/<deviceId>` | yes | presence document (runner) |
| `APK.audio/System/Gui/Panels/appletv-<host>` | yes | device panel (runner) |

## Verbs (`src/control.rs:177`)

| Verb | Request |
|---|---|
| `Volume` 0-100 | `POST /volume?volume=0.0-1.0` |
| `Mute` | `POST /volume`, restores the last level |
| `Play`, `Pause` | `POST /rate?value=1.0` or `0.0` |
| `Stop` | `POST /stop` |
| `PairBegin`, `PairFinish` | `GET /playback-info` only |
| `PairPin` | held, not sent |
| other navigation keys | not sent |

## `config.ini` `[appletv]`

`raise=on-sighting`, `enabled`, `domain=local.`, `presence_protocols`, `presence_inactive_after_s=0`, `panels_expire_after_s=120`. `APK_PLUGIN_CONFIG` can name another file.

## GUI contract

`gui/manifest.json` declares family `appletv`, tab `8_Apple_TV`, tree `7_Device_Consoles`, BIM part `protocol/appletv`, model `apple/apple-tv`. The template is `gui/appletv/appletv.json`.

## Container and dependencies

`Plugin-APPLETV`, profile `vendors`, host network, labels `audio.apk.raise=on-sighting`, `audio.apk.serves=appletv`. SDK tag `sdk-v2.5`.

## Shared runner contracts

The binary is built on `apk-plugin-runner` (the `APK.plugin.SDK` repository). The runner keeps these contracts for this module. File paths are those of the monorepo engine tree.

| Contract | Value | Kept by |
|---|---|---|
| Broker | `MQTT_HOST`, `MQTT_PORT`, `APK_MQTT_USERNAME`, `APK_MQTT_PASSWORD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:363` (usage text), `Docker/plugin-base.yml` |
| Config, retained | `APK.audio/System/Protocols/appletv/config` (the compiled-in `config.ini` as JSON), `/status` = `online`, `/host` on a broker the bench owns | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:181` |
| Last will, retained | `APK.audio/System/Protocols/appletv/incoming/state` = `unavailable` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:36` |
| Tick | `APK.audio/System/Protocols/appletv/incoming/telemetry`: `uptime_s`, `pid`, `last_tick_age_s`, `image_rev`, `counters` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:409` |
| API description | `APK.audio/System/Protocols/appletv/incoming/api` (retained); asked again on `APK.audio/System/Protocols/appletv/outgoing/api_get` | `DISCOVERY.Engine/SRC/RUNNER/src/api.rs:262`, `wire.rs:152` |
| Self test | `APK.audio/System/Protocols/appletv/outgoing/selftest` and `/outgoing/selftest_run`; the result comes back in the `incoming/` family | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:159`, `wire.rs:337` |
| Override | `APK_PLUGIN_CONFIG` = a `config.ini` file that replaces the compiled-in one | `DISCOVERY.Engine/SRC/RUNNER/src/group.rs:34` |
| Watchdog | `APK_PLUGIN_STALL_SECS` (default 120), `APK_PLUGIN_DRAIN_SECS` (default 8), `APK_POD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:369` |
| Command line | no arguments runs; `--help`, `--version` print and exit; anything else exits 2 | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:355` |
| Disable | `enabled = false` in the module section: the process idles and reports `stub`, "disabled in config" | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:446` |
| Health check | `apk-plugin-health` reads the file the tick writes | `DISCOVERY.Engine/Docker/plugin-base.yml` |
| Loopback telemetry | `GET /status` and `GET /telemetry` on `127.0.0.1:8193`; `APK_TELEMETRY_PORT` moves it, `0` turns it off | `SRC` `agent.toml` `[telemetry]`, `DISCOVERY.Engine/SRC/RUNNER/src/loopback.rs:53` |
| Device panels, retained | `APK.audio/System/Gui/Panels/appletv-<host>`, from `gui/manifest.json` | `DISCOVERY.Engine/SRC/RUNNER/src/panels.rs:92` |

The control loop subscribes to `APK.audio/System/Protocols/appletv/Device/#`. It reads each row's `addresses` leaf (first entry) and its `Control/<Verb>` leaves (`src/control.rs:52-120`).

## Names in the source that are not contracts

The source holds these names. Each one is not a contract, for the reason given.

| Name | File and line | Why |
|---|---|---|
| `APK.audio/System/Protocols/appletv/Device/Living_Room_local` | `SRC/Discovery.AppleTV/src/lib.rs:669` | test value in unit test code: instance of pattern `APK.audio/System/Protocols/<protocol>/Device/<device path>` |

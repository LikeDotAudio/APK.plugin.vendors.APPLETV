# PLUGIN.APPLETV contracts

Paths are under `SRC/Discovery.AppleTV/`.

## Network

| Item | Use | Kept at |
|---|---|---|
| mDNS browse | `_airplay`, `_raop`, `_homekit`, `_hap`, `_companion-link`, `_mediaremotetv`, `_touch-able` (`._tcp`), `_sleep-proxy._udp` | `src/lib.rs:86-95` |
| AirPlay HTTP, port 7000 | `POST /rate`, `/stop`, `/volume`, `/scrub`; `GET /playback-info`. Plain HTTP/1.1, `User-Agent: APK.audio/1.0`, `Content-Length: 0`, `Connection: close`, 5 s timeouts. The control agent always dials 7000 (`src/control.rs:246`) | `src/airplay.rs:42-44`, `:89-180` |
| AirPlay answer | 2xx = done; 401 or 403 = pairing required; all else = refused with the code (0 when unreadable) | `src/airplay.rs:183-197` |
| Telemetry `127.0.0.1:8193` | `/status`, `/telemetry`. A packet is an mDNS found, resolved or removed event, or an answered AirPlay request | `agent.toml:15-24`, `src/lib.rs:377-382`, `src/airplay.rs:157` |
| mDNS domain | `domain` + trailing dot, default `local.` | `src/lib.rs:103-114` |

## Bus topics (root `APK.audio/System/Protocols/appletv`)

| Topic | Retained | Content |
|---|---|---|
| `Device/<host>/<field>` | no, restated every 30 s | `device`, `model`, `model_id`, `os_version`, `airplay_version`, `roles`, `audio_codecs`, `metadata`, `features_raw`, `addresses`, `mac`, `vendor`, `status`, `last_online`, `online_since` (`src/lib.rs:139-160`). Sent with `unkept::say` (QoS 0, not retained) |
| `Device/<host>/paired` | yes, QoS 1 | `yes`, `pairing required`, `refused (<code>)`, `unreachable`, `needs MediaRemote pairing` (`src/control.rs:233`, `:257-291`) |
| `Device/<host>/Control/<Verb>` (subscribed) | presses must not be retained | number, `true`/`on`, or `{"value": …}` (`src/control.rs:126-153`, `:184-187`) |
| `APK.audio/Discovery/appletv/<deviceId>` | yes | presence document (runner) |
| `APK.audio/System/Gui/Panels/appletv-<host>` | yes | device panel (runner) |

`<host>` is `sanitize_segment(hostname)` (`src/lib.rs:458`). A row is made only for a host with the role `airplay`, `airplay-audio`, `homekit`, `homekit-hap` or `media-remote` (`src/lib.rs:443-448`). Only addresses that contain a `.` are kept (`src/lib.rs:407-412`). Fields are restated each 30 s (`src/lib.rs:124`, `:368-371`); a missing TXT value is `-`, and `status` is `identified`.

## Values

| Contract | Value | Kept at |
|---|---|---|
| Role labels | `airplay`, `airplay-audio`, `homekit`, `homekit-hap`, `continuity`, `media-remote`, `remote-legacy`, `sleep-proxy` | `src/lib.rs:86-95` |
| TXT keys read | `am` (model), `ov` (tvOS), `vs` (AirPlay version), `cn` (codecs), `md` (metadata), `ft` (features, raw); first non-empty value wins | `src/lib.rs:415-420`, `:464-481` |
| Codecs | 0 PCM, 1 ALAC, 2 AAC, 3 AAC-ELD; unknown codes are dropped | `src/lib.rs:186-202` |
| Metadata | 0 text, 1 artwork, 2 progress | `src/lib.rs:205-219` |
| Model names | Apple TV and HomePod identifiers; unknown identifiers pass through; empty is `Unknown` | `src/lib.rs:167-181` |
| Device class | `Media Player`, `Speaker`, `Home Accessory`, `AirPlay Device` | `src/lib.rs:229-240` |
| Presence record | protocol `appletv`, address = hostname, class, maker (default `Apple`), model, status Identified, serial = MAC, raw IDN = model id, firmware = tvOS, notes `reachable at …`; gone when the last service is removed | `src/lib.rs:386-396`, `:545-583` |

## Verbs (`src/control.rs:177-206`)

| Verb | Request |
|---|---|
| `Volume` 0-100 | `POST /volume?volume=0.0-1.0` |
| `Mute` | `POST /volume` 0.0; un-mute sends the last `Volume` level, or nothing when none is known (`src/airplay.rs:65-71`, `:116-121`) |
| `Play`, `Pause` | `POST /rate?value=1.0` or `0.0` |
| `Stop` | `POST /stop` |
| `PairBegin`, `PairFinish` | `GET /playback-info` only |
| `PairPin` | held, not sent |
| `Next`, `Previous`, `Menu`, `Home`, `Select`, `Up`, `Down`, `Left`, `Right` | not sent; `paired` says `needs MediaRemote pairing` |
| any other | not sent, one log line |

## `config.ini` `[appletv]`

`raise=on-sighting`, `enabled=true`, `domain=local.`, `presence_protocols=appletv`, `presence_inactive_after_s=0`, `panels_expire_after_s=120` (`config.ini:5-30`; `agent.toml:33` lists the keys that code reads). `APK_PLUGIN_CONFIG` can name another file.

## GUI contract

`gui/manifest.json` declares family `appletv`, tab `8_Apple_TV`, tree `7_Device_Consoles`, BIM part `protocol/appletv`, model `apple/apple-tv`, `device_depth: 1` (`gui/manifest.json:7-17`). The template is `gui/appletv/appletv.json`.

The template reads (`device_state`): `device`, `model`, `vendor`, `model_id`, `os_version`, `airplay_version`, `roles`, `audio_codecs`, `metadata`, `features_raw`, `addresses`, `status`, `online_since`, `paired`. It writes (`device_control`): `PairBegin`, `PairPin`, `PairFinish`, `Volume` (fader 0-100, default 30), `Mute`, `Previous`, `Play`, `Pause`, `Stop`, `Next`, `Menu`, `Up`, `Home`, `Left`, `Select`, `Right`, `Down`. A test makes each write match a verb (`src/control.rs:331-356`).

## Code interface

`lib.rs`: `run_browse_agent`, `run_control_agent`, `device_root`, `decode_model`, `decode_codecs`, `decode_metadata`, modules `airplay` (`AIRPLAY_PORT`, `Outcome`, `Receiver::{new, rate, stop, scrub, volume, muted, status}`, `mute_level`), `control`, `self_test`. Both agents run in the one binary (`src/bin/apk-appletv.rs:14`) with MQTT sessions `appletv`/`browse` (capacity 32) and `appletv`/`control` (capacity 64).

## Self test

Module `appletv`, all at depth Own: `landing_spots_build`, `config_section_still_names_this_module`, `a_model_string_is_decoded`, `an_unknown_model_is_carried_through_rather_than_blanked`, `the_codec_and_metadata_bitfields_decode` (`src/self_test.rs:33-105`; door `self_test_json`, `:146`).

## Container and dependencies

`Plugin-APPLETV`, profile `vendors`, project `apk-audio`, `x-apk-plugin: true`, command `apk-appletv`, host network from the base service; labels `audio.apk.raise=on-sighting`, `audio.apk.serves=appletv`, `audio.apk.purpose`, `.purpose.what`, `.purpose.why`, `audio.apk.endpoint.1` (`Docker/docker-compose.yml:10-39`, paths from the repository root). SDK tag `sdk-v2.5`, `maclookup-v2.5.0` (`Cargo.toml:7-13`); CI is the shared `plugin-ci.yml@sdk-v2.5`. No authentication: anyone who can publish on the broker can drive a receiver, and for a host that the browse agent has not resolved, the `addresses` leaf from the bus says where to send (`src/control.rs:95-103`, `:228`).

## Shared runner contracts

The binary is built on `apk-plugin-runner` (the `APK.plugin.SDK` repository). The runner keeps these contracts for this module. File paths are those of the monorepo engine tree.

| Contract | Value | Kept by |
|---|---|---|
| Broker | `MQTT_HOST`, `MQTT_PORT`, `APK_MQTT_USERNAME`, `APK_MQTT_PASSWORD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:360-373` (usage text), `Docker/plugin-base.yml` |
| Config, retained | `APK.audio/System/Protocols/appletv/config` (the compiled-in `config.ini` as JSON), `/status` = `online`, `/host` on a broker the bench owns | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:181` |
| Last will, retained | `APK.audio/System/Protocols/appletv/incoming/state` = `unavailable` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:36` |
| Tick | `APK.audio/System/Protocols/appletv/incoming/telemetry`: `uptime_s`, `pid`, `last_tick_age_s`, `image_rev`, `counters` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:400-431`, `wire.rs:68` |
| API description | `APK.audio/System/Protocols/appletv/incoming/api` (retained); asked again on `APK.audio/System/Protocols/appletv/outgoing/api_get` | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:152`, `:264-280` |
| Self test | `APK.audio/System/Protocols/appletv/outgoing/selftest` and `/outgoing/selftest_run`; the result comes back in the `incoming/` family | `DISCOVERY.Engine/SRC/RUNNER/src/wire.rs:159-165`, `wire.rs:337` |
| Override | `APK_PLUGIN_CONFIG` = a `config.ini` file that replaces the compiled-in one | `DISCOVERY.Engine/SRC/RUNNER/src/group.rs:34` |
| Watchdog | `APK_PLUGIN_STALL_SECS` (default 120), `APK_PLUGIN_DRAIN_SECS` (default 8), `APK_POD` | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:370-372` |
| Command line | no arguments runs; `--help`, `--version` print and exit; anything else exits 2 | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:374-388` |
| Disable | `enabled = false` in the module section: the process idles and reports `stub`, "disabled in config" | `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs:433-445` |
| Health check | `apk-plugin-health` reads the file the tick writes | `DISCOVERY.Engine/Docker/plugin-base.yml` |
| Loopback telemetry | `GET /status` and `GET /telemetry` on `127.0.0.1:8193`; `APK_TELEMETRY_PORT` moves it, `0` turns it off | `SRC` `agent.toml` `[telemetry]`, `DISCOVERY.Engine/SRC/RUNNER/src/loopback.rs:53` |
| Device panels, retained | `APK.audio/System/Gui/Panels/appletv-<host>`, from `gui/manifest.json` | `DISCOVERY.Engine/SRC/RUNNER/src/panels.rs:92` |

The control loop subscribes to `APK.audio/System/Protocols/appletv/Device/#`. It reads each row's `addresses` leaf (first entry) and its `Control/<Verb>` leaves (`src/control.rs:46-119`, QoS 1).

## Names in the source that are not contracts

The source holds these names. Each one is not a contract, for the reason given.

| Name | File and line | Why |
|---|---|---|
| `APK.audio/System/Protocols/appletv/Device/Living_Room_local` | `SRC/Discovery.AppleTV/src/lib.rs:669` | test value in unit test code: instance of pattern `APK.audio/System/Protocols/<protocol>/Device/<device path>` |

## Audit coverage

Read line by line: all files under `SRC/Discovery.AppleTV/src/`, `agent.toml`, `config.ini`, `Cargo.toml`, `gui/manifest.json`, `gui/appletv/appletv.json`, the generated `.cargo/config.toml`, `Docker/docker-compose.yml`, `.github/workflows/ci.yml`, `README.md`.

Not read: `Cargo.lock`, `.gitignore`, and the shared runner and `apkaudio-maclookup` sources (the runner table was checked only at the cited lines of `lib.rs`, `wire.rs`, `group.rs`, `loopback.rs` and `panels.rs`).

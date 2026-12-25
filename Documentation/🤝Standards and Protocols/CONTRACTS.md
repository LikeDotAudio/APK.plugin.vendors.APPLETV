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

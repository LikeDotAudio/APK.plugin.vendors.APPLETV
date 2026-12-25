# APK:plugin:APPLETV

AppleTV browse and control, one container.

| | |
|---|---|
| **Recipe** | `Docker/docker-compose.yml` — no Dockerfile: it `extends:` the `plugin-host` service in `PODS/POD.THICK/DISCOVERY.Engine/Docker/plugin-base.yml` and runs one binary from the shared `apk-plugins:local` image (target `plugins` of `DISCOVERY.Engine/Docker/Dockerfile`) |
| **Container** | `Plugin-APPLETV`, compose project `apk-audio`, `network_mode: host` (mDNS needs the LAN) |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.vendors.APPLETV.git) — crate `apkaudio-appletv` in `SRC/Discovery.AppleTV`, bin `apk-appletv`; a member of the `DISCOVERY.Engine/SRC` Cargo workspace |
| **Profile** | `vendors` |
| **Talks to** | the broker; mDNS on the LAN (browse only); each receiver's AirPlay HTTP port **7000** when a console sends a command |
| **Module token** | `appletv` — the `[appletv]` section of `config.ini`, the `{proto}` in `APK.audio/System/Protocols/{proto}/…` |

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles (with the code that keeps each), architecture, delivery.

## What runs

`src/bin/apk-appletv.rs` is one line: `apk_plugin_runner::main!(token = "appletv", …, run = [run_browse_agent, run_control_agent])`.
The runner (`DISCOVERY.Engine/SRC/RUNNER`) owns the broker connection, the
retained config, the last will, the telemetry tick, the self test and the
watchdog; it starts the two agents below on their own threads and exits the
process non-zero if either returns or panics, so Docker restarts it.

Browse and control live in ONE process on purpose: two copies would be two
publishers on one tree (PLAN-3316.01).

| Agent | File | Does |
|---|---|---|
| `run_browse_agent` | `src/lib.rs` | browses eight mDNS service types, joins them by **hostname** into one row per device, decodes the `_raop` TXT |
| `run_control_agent` | `src/control.rs` + `src/airplay.rs` | turns console `Control/<Verb>` writes into AirPlay HTTP requests, and reports whether the receiver obeyed |

### Services browsed (`APPLE_SERVICES`, `src/lib.rs`)

`_airplay._tcp`, `_raop._tcp`, `_homekit._tcp`, `_hap._tcp`,
`_companion-link._tcp`, `_mediaremotetv._tcp`, `_touch-able._tcp`,
`_sleep-proxy._udp`. A host is published only once an *identifying* role has
resolved (airplay, airplay-audio, homekit, homekit-hap, media-remote):
`_sleep-proxy` alone is a Bonjour feature a router can offer, not an Apple TV.

## What it publishes

| Topic | Kept? | Written by |
|---|---|---|
| `APK.audio/System/Protocols/appletv/Device/{host}/{field}` — `device`, `model`, `model_id`, `os_version`, `airplay_version`, `roles`, `audio_codecs`, `metadata`, `features_raw`, `addresses`, `mac`, `vendor`, `status`, `last_online`, `online_since` | **no** — QoS 0, retain clear, restated every 30 s | browse agent (`unkept::say`) |
| `APK.audio/System/Protocols/appletv/Device/{host}/paired` — `yes` / `pairing required` / `refused (<code>)` / `unreachable` / `needs MediaRemote pairing` | retained, QoS 1 | control agent (`report`) |
| `APK.audio/Discovery/appletv/{deviceId}` presence document, and `presence_topic` + identity leaves beside the device | retained | `apk_plugin_runner::presence` |
| `APK.audio/System/Protocols/appletv/config`, `/status`, `/host`, `incoming/api`, `incoming/state`, `incoming/telemetry`, `outgoing/selftest` | as the runner sets them | `apk-plugin-runner` |

`{host}` is the mDNS hostname run through `sanitize_segment`. `deviceId` is the
MAC (recovered from a SLAAC IPv6 address by `apkaudio-maclookup`) when there is
one, else the hostname — never the friendly name and never the IP.

The model id (`am`) is decoded to a marketing name only where the mapping is
unambiguous (`decode_model`); `cn` and `md` are decoded to codec and metadata
lists; the `ft` feature bitmask is published raw.

## What it listens to

The control agent subscribes to `APK.audio/System/Protocols/appletv/Device/#`:

* `{host}/addresses` — the first address becomes that device's AirPlay endpoint,
  as a fallback: the browse agent in the same process hands the control agent
  each resolved address directly (`remember_address` / `address_of`), so a press
  does not wait for the 30 s restate of this unkept topic.
* `{host}/Control/<Verb>` (`topics::DEVICE_CONTROL_LEAF`) — payload is a number,
  `true`/`on`, or the console's `{"value": …}` envelope.

| Verb | AirPlay request |
|---|---|
| `Volume` (0–100) | `POST /volume?volume=<0.0–1.0>` |
| `Mute` | `POST /volume?volume=0.0`; un-mute returns to the last level a `Volume` command set (the console's retained fader arrives on connect); with no level known it sends nothing and logs it |
| `Play` / `Pause` | `POST /rate?value=1.0` / `0.0` |
| `Stop` | `POST /stop` |
| `PairBegin` / `PairFinish` | `GET /playback-info` only, to report where the device stands — pairing is **not** implemented |
| `Next`, `Previous`, `Menu`, `Home`, `Select`, `Up`, `Down`, `Left`, `Right` | not sent; `paired` reads `needs MediaRemote pairing` |

`Volume` and `Mute` are levels and are obeyed however they arrive; every other
verb is a press and is obeyed only when live (not retained) and truthy, so a
retained payload cannot replay a press at every reconnect.

**Reach, stated plainly:** a receiver with no pairing requirement (AirPlay
speakers, older Apple TVs, "Require Password" off) is driven. A current tvOS
refuses at the transport — it wants a HomeKit-style SRP6a + Curve25519 +
ChaCha20-Poly1305 pairing that is not written here — and the refusal is shown
on `paired` instead of a button that silently does nothing.

## Nothing the browse agent publishes is kept

Every discovery topic goes out at **QoS 0 with the retain flag clear** — the one
combination MQTT offers that the broker neither stores on the topic, nor queues
for an absent subscriber, nor writes to its persistence file. A discovery
announcement describes what is on the network *now*; retained, it goes on
describing a device that has left the network, and the agent that would correct it need not be running.

**Stopping is the retraction.** There is no empty-retained-payload delete in
the crate — there is nothing left to delete.

### The restate timer is load-bearing

mDNS resolution is an *event*, not a schedule. Publishing only on that event would put the picture on the bus once
and leave it invisible to every subscriber that connected afterwards. So the
full set is restated every **30 s** (`RESTATE`) from values already in hand,
and every field is written on every resolution: skipping a write is free only
while the broker is holding the last copy of it. The "is this news" comparison
left in the loop only decides whether to print a log line.

| | |
|---|---|
| A fresh subscriber | has the full picture within 30 s |
| A device that leaves | stops being restated; nothing to clear |
| While the agent is down | the tree is **empty** |

Presence (`Discovery/appletv/{id}`) and the `config.ini` publication stay
retained: both belong to `apk-plugin-runner`, are shared with every plugin, and
presence is what says a device has *gone* rather than merely gone quiet.

Every publish is the runner's `apk_plugin_runner::unkept::say` / `restate`;
the test `nothing_this_agent_publishes_is_kept` (`src/lib.rs`) holds that
`lib.rs` makes no publish call of its own and names no QoS. Both agents'
broker sessions are the runner's `Session` (client ids unique per node and
process), and every row topic is built by `topics::protocols`.

The pairing state in `control.rs` (`{device}/paired`) is **not** covered and stays retained: it is control state, not a discovery announcement, and a console opened an hour from now must be told the device needs pairing without pressing a button to find out.

## Configuration — `SRC/Discovery.AppleTV/config.ini`

Compiled into the binary (`include_str!`); `APK_PLUGIN_CONFIG=<file>` overrides
it at run time. Published retained at `APK.audio/System/Protocols/appletv/config`.

| Key | Value | Read by |
|---|---|---|
| `enabled` | `true` | the runner's config publication |
| `domain` | `local.` | published only; the browse list in `lib.rs` is fixed to `.local.` |
| `presence_protocols` | `appletv` | `apk_plugin_runner::presence` |
| `presence_inactive_after_s` | `0` — departures only: mdns-sd re-resolves a host only when a record changes, and a host goes offline when the last of its services is removed | `apk_plugin_runner::presence` |

Environment (from `plugin-base.yml`): `MQTT_HOST` (`APK_BAREMETAL_MQTT_HOST`,
default `127.0.0.1`), `MQTT_PORT` (default `1883`), `APK_MQTT_USERNAME`,
`APK_MQTT_PASSWORD`, `APK_NODE`, `APK_IMAGE_REV`.

## Console

`SRC/Discovery.AppleTV/gui/manifest.json` declares the `appletv` family (tab
`8_Apple_TV`, tree `7_Device_Consoles`); its panel template is
`gui/appletv/appletv.json`. The orchestrator merges every crate's manifest into
one table, so the family is declared only here. Each Apple TV presents its own panel (PLAN-3413.01): `apk-appletv.rs` names `panels = [appletv]`, so apk-plugin-runner binds the template to every Apple TV under `…/appletv/Device/<host>` (`device_depth: 1`) and keeps it retained at `APK.audio/System/Gui/Panels/appletv-<host>`, emptied when `last_online` says offline or after `panels_expire_after_s` (120 s) of silence. The "Online since" field reads `online_since`.

## Build, run, test

```sh
# tests (from the workspace root)
cd PODS/POD.THICK/DISCOVERY.Engine/SRC && cargo test -p apkaudio-appletv

# the container, on its own
COMPOSE_PROFILES=vendors docker compose -f 'PODS/POD.THICK/PLUGINS/PLUGIN.APPLETV/Docker/docker-compose.yml' up -d --build
```

Normally it starts with the other plugins, by node role — see
`PODS/POD.THICK/DISCOVERY.Engine/Docker/docker-compose.yml`.

The self test (`src/self_test.rs`, module `appletv`) checks, without a socket:
the self-test topics build, `config.ini` still names the module, `AppleTV14,1`
decodes to a name, an unknown model passes through, and the `cn`/`md` lists
decode. Last checked 2026-10-30: `cargo test -p apkaudio-appletv` — 21 passed (incl. `every_write_the_panel_can_emit_is_understood`).

## Philosophy

What this code actually does, and where it does it.

* **One device, many roles, one row.** Eight mDNS services are joined on the
  hostname into one device with a `roles` column, never one row per service —
  `run_browse_agent`, `src/lib.rs`.
* **Identity is hardware, not a name or an address.** Topics are keyed on the
  hostname because the friendly name changes while services resolve; the
  presence `deviceId` is the MAC first, hostname second, never the IP —
  `src/lib.rs` (the `sanitize_segment(&host)` key and the `Sighting` built with
  `.serial(mac)`).
* **Refusal over fabrication.** Unknown model ids pass through raw
  (`decode_model`), unknown codec codes are skipped (`decode_codecs`), the
  feature bitmask is published raw rather than guessed at, and `_sleep-proxy`
  alone is not called an Apple TV — `src/lib.rs`.
* **An honest control surface.** A command the agent cannot complete is reported
  on the retained `paired` readout (`pairing required`, `needs MediaRemote
  pairing`) instead of silently doing nothing; the HomeKit pairing is not
  half-written — `src/control.rs`, `src/airplay.rs`.
* **A press is an event, a level is state.** Retained or falsy presses are
  ignored; `Volume`/`Mute` are obeyed however they arrive — `handle_control`,
  `src/control.rs`.
* **Discovery is not kept; stopping is the retraction.** QoS 0, no retain, a
  30 s restate, the runner's `unkept::say` — `src/lib.rs`, enforced by a test.
* **One plugin, one process, one restart domain.** The binary is the runner
  macro; a returned or panicked agent exits the container — `src/bin/apk-appletv.rs`.
* **The self test leaves nothing.** Own-depth checks open no socket and read the
  compiled-in `config.ini` — `src/self_test.rs`.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 2/2 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->

## Documentation

- [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) (Simplified Technical English, with screenshot)
- [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md)
- [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md)
- [Development ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)

# Architecture — PLUGIN.APPLETV

How to use it and how it works inside. The repo [README](../../README.md) has the topic and verb tables; this page is the map of the code. Paths are under `SRC/Discovery.AppleTV/`.

← [Manual and Artifacts](INDEX.md) · [Wiki home](../README.md)

## Using it

1. Start it on a node with the `vendors` role (DockTor `K8.runner.py up`), or alone: `COMPOSE_PROFILES=vendors docker compose -f 'PODS/POD.THICK/PLUGINS/PLUGIN.APPLETV/Docker/docker-compose.yml' up -d`.
2. Devices appear under `APK.audio/System/Protocols/appletv/Device/<host>/…` within seconds of resolving, restated every 30 s.
3. Drive one from its console (`gui/appletv/appletv.json`, presented as a device panel): publish to `…/Device/<host>/Control/<Verb>` — `Volume` 0–100, `Mute`, `Play`, `Pause`, `Stop`, `PairBegin`. Read the outcome on `…/Device/<host>/paired`.

## Entry point

`src/bin/apk-appletv.rs` — `apk_plugin_runner::main!(token = "appletv", lib = apkaudio_appletv, run = [run_browse_agent, run_control_agent])`. The runner owns the broker session, retained config, last will, telemetry, self test and watchdog.

## Inside

| File | Role |
|---|---|
| `src/lib.rs` | `run_browse_agent`: one mDNS browse per `APPLE_SERVICES` entry, events joined by hostname into `DnssdHost`-style records, TXT merged (`_raop` wins), decoded (`decode_model`, `decode_codecs`, `decode_metadata`), published through the runner's `unkept::say` on its `Session`, restated every `RESTATE` (`unkept::restate`); presence through `apk_plugin_runner::presence`; each address handed to control (`remember_address`); `device_root()` / `device_prefix(key)` build `…/Protocols/appletv/Device[/key]` through `topics::protocols`, the one spelling scan and control share. `control.rs`: `plan(verb, value, retained)` decides each `Control/<Verb>` write without a network (held to the panel by a test), `handle_control` carries it out; the `paired` readout topic is `topics::protocols("appletv", ["Device", dev, "paired"])`. |
| `src/control.rs` | `run_control_agent`: subscribes `…/Device/#`, keeps an address/level book, parses the console envelope (`Value::parse`), maps verbs to AirPlay calls (`handle_control`), retains the outcome (`report`). |
| `src/airplay.rs` | `Receiver`: blocking HTTP/1.1 to port 7000 — `rate`, `stop`, `scrub`, `volume`, `muted`, `status`; `classify` turns the status line into `Done` / `PairingRequired` / `Refused` / `NoLevelToRestore`. |
| `src/self_test.rs` | Own-depth checks: self-test topics build, `config.ini` names the module. |
| `config.ini` | `[appletv]` module config, compiled in and published by the runner. |
| `gui/` | `manifest.json` + `appletv/appletv.json`: the device console template. |

## Data flow

```
 mDNS (8 service types) ─▶ join by hostname ─▶ decode TXT ─▶ say() <topic>/Device/<host>/<field>  (QoS 0, restated 30 s)
                                            └─▶ remember_address(host) ─┐   └─▶ presence (retained, by MAC/host)
 console ─▶ …/Device/<host>/Control/<Verb> ─▶ handle_control ◀───────────┘ (address_of, else bus-learned)
          ─▶ Receiver (HTTP :7000) ─▶ classify ─▶ report …/<host>/paired (retained)
```

## Tests

`cd PODS/POD.THICK/DISCOVERY.Engine/SRC && cargo test -p apkaudio-appletv` — 21 tests. Checked 2026-10-30: 21 passed.

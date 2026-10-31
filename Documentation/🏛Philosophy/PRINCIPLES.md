# Principles — PLUGIN.APPLETV

The rules this plugin keeps, each pointed at the code that keeps it. Ecosystem rules (identity is serial/MAC never IP, unreachable is dead, no hard-coded discovery lists) live in the monorepo's root `Documentation/🏛Philosophy/` and are cited, not copied. The repo [README](../../README.md#philosophy) has the short list. Paths below are under `SRC/Discovery.AppleTV/`.

← [Philosophy](INDEX.md) · [Wiki home](../README.md)

## Kept

| Principle | Where the code keeps it |
|---|---|
| **One device, many roles, one row.** Eight mDNS services are joined on the hostname into one device with a `roles` column. | `src/lib.rs:85` (`APPLE_SERVICES`), `:262` (`run_browse_agent`, the `devices` map keyed by host) |
| **Identity is hardware, not a name or an address.** Topics are keyed on the hostname; presence `deviceId` is the MAC first, hostname second, never the IP or the friendly name. | `src/lib.rs` (`let key = sanitize_segment(&host)`; the `Sighting` built with `.serial(mac)`) |
| **Refusal over fabrication.** Unknown model ids pass through, unknown codec codes are skipped, the `ft` bitmask is published raw, `_sleep-proxy` alone is not an Apple TV. | `src/lib.rs:145` (`decode_model`), `:164` (`decode_codecs`), the `identifying` check in `run_browse_agent` |
| **An honest control surface.** A command the agent cannot complete is reported on the retained `paired` readout; HomeKit pairing is not half-written. | `src/control.rs:242` (`report`); `src/airplay.rs:179` (`classify`), header |
| **A press is an event, a level is state.** Retained or falsy presses are ignored; `Volume`/`Mute` are obeyed however they arrive. | `src/control.rs:153` (`handle_control`, `momentary`) |
| **Un-mute returns to a level it knows, never to one it guesses.** The last `Volume` per device is remembered; un-mute with none known sends nothing. | `src/airplay.rs:65` (`mute_level`), `Receiver::muted`; `src/control.rs` (`Endpoint.level`) |
| **One discovery, two readers, no wait.** The browse agent hands each address to the control agent in-process; the unkept `addresses` topic is the fallback. | `src/lib.rs:252` (`remember_address`), `address_of`; `src/control.rs` (`handle_control`) |
| **Discovery is not kept; stopping is the retraction.** The runner's `unkept::say` (QoS 0, no retain), a 30 s restate; this crate chooses no QoS of its own, held by a test that reads the source. | `use apk_plugin_runner::unkept::{restate, say}` and `RESTATE` in `src/lib.rs`; test `nothing_this_agent_publishes_is_kept` |
| **Every console write is understood.** Each `device_control` the shipped panel writes, in its widget's form, plans to an AirPlay request, a held text, or a named `needs MediaRemote pairing` — never "no command". | `plan`, `src/control.rs`; test `every_write_the_panel_can_emit_is_understood` |
| **One plugin, one process, one restart domain.** Browse and control are one binary so there is one publisher per tree; a returned or panicked agent exits the container. | `src/bin/apk-appletv.rs`; the runner (`DISCOVERY.Engine/SRC/RUNNER`) |

## Where the code falls short

- **Current tvOS refuses every control verb.** AirPlay's HTTP surface needs a HomeKit pairing (SRP6a + Curve25519 + ChaCha20-Poly1305) that is not implemented; such devices read `pairing required` (`src/airplay.rs` header).
- **Navigation keys have nowhere to go.** `Next`, `Menu`, the arrows and `Select` live behind MediaRemote, which is inside that pairing; they are reported, not sent (`src/control.rs`).
- **One tick for two agents.** Browse and control both call `apk_plugin_runner::tick()` each pass, but the runner keeps one process-wide clock (`LAST_TICK` in `DISCOVERY.Engine/SRC/RUNNER/src/lib.rs`), so one agent wedged while the other keeps ticking is not caught by the stall watchdog.
- **The `paired` leaf is retained** while every discovery leaf is not: a device that leaves keeps its last `paired` value on the broker.

## Where the code bends a rule

* **The compose file and build reach into DISCOVERY.Engine by relative path (kept by design).**
  `extends: ../../../DISCOVERY.Engine/Docker/plugin-base.yml`, the `plugin-volumes.yml` include and the
  `members/PLUGIN.APPLETV` symlink are the house plugin pattern (`.apk.scripts/plugin_standalone.py`).
* **`PairPin` is held, not sent.** The console's PIN field is understood (`Plan::Hold`) but nothing uses
  it until HomeKit pairing is implemented (`airplay.rs` header) — sending it would claim a pairing step
  that does not exist.

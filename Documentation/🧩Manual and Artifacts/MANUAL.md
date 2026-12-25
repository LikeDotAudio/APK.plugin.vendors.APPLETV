# PLUGIN.APPLETV manual

This manual uses ASD-STE100 Simplified Technical English.

## Purpose

The plugin finds Apple TV and AirPlay receivers on your network. It sends a small set of AirPlay commands to a receiver.

## Before you start

- The receiver and the host must be on the same network segment.
- A broker must run on the node.
- You must have the APK.audio monorepo and Docker.

CAUTION: A press on a panel button can stop the playback in a room.

## Start the plugin

1. Go to the repository root.
2. Run `COMPOSE_PROFILES=vendors docker compose -f PODS/POD.THICK/PLUGINS/PLUGIN.APPLETV/Docker/docker-compose.yml up -d --build`.
3. Run `docker logs Plugin-APPLETV`.
4. Wait 30 seconds for the device list.

## The panel

Each receiver has its own panel. The picture shows the first page of the shipped template with no device. A dash is a value that no device filled.

![The first page of the Apple TV panel template: identity fields](../%F0%9F%93%B8Shots/panel.png)

*The Touch Panel Builder draws the template. The header says that the panel sends nothing.*

| Panel part | Content |
|---|---|
| Identity | Device, model, vendor, versions, roles, codecs, address and status |
| Pairing | Pair buttons, a PIN field and the `paired` readout |
| Transport | Volume, mute, play, pause, stop and navigation buttons |

## Control a receiver

1. Open the panel of the receiver.
2. Move the volume fader, or push **Play**, **Pause** or **Stop**.
3. Read the `paired` field.

| `paired` shows | Meaning |
|---|---|
| `yes` | The receiver did the command. |
| `pairing required` | The receiver refuses without pairing. |
| `needs MediaRemote pairing` | The button has no AirPlay command. |
| `refused (<code>)` | The receiver answered with an error. |
| `unreachable` | No answer. |

## Troubleshooting

| Problem | Cause | Action |
|---|---|---|
| No devices show. | mDNS does not cross the network. | Put the host on the same segment. |
| A button does nothing. | The receiver needs a pairing. | Read `paired`. |
| Un-mute does nothing. | No volume level is known. | Move the fader. |
| The panel goes away. | The device said nothing for 120 seconds. | Check the device. |
| `vendor` is empty. | The device uses a private address. | No action. |

## Limits

- HomeKit pairing is not implemented. A current tvOS refuses all commands.
- The navigation buttons are not sent.
- Discovery messages are not retained.

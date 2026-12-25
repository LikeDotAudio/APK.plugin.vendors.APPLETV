# PLUGIN.APPLETV character

## What it cares about

It does not let a button look successful when it did nothing. It does not keep a picture of the network that can be old.

## Its voice

- "A transport button that cannot work should say so, not look like it worked." (`SRC/Discovery.AppleTV/src/airplay.rs`, header).
- "it is NOT half-written here" (same file, about the pairing cryptography).
- "THE LEAF COMES FROM THE CONTRACT, not from a literal here." (`src/control.rs`).
- "Nothing this agent publishes is kept, so this is not a refresh of a stored value" (`src/lib.rs`, `RESTATE`).
- A log line: `⚠️  [ATV-CTL] <device> requires pairing — <verb> refused`.

## Odd choices and their reasons

| Choice | Reason |
|---|---|
| Discovery is QoS 0 and not retained. | A retained record keeps describing a device that left. |
| `paired` is retained. | A console opened later must see it. |
| Devices are keyed by hostname, never by name or IP. | The friendly name changes while services resolve. |
| `_sleep-proxy` alone is not an Apple TV. | A router can offer it. |
| The feature bitmask is published raw. | Its bits are only partly public. |
| Unknown model ids pass through. | A guess would be a false name. |

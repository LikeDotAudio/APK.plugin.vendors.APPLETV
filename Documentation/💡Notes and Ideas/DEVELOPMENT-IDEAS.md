# PLUGIN.APPLETV development ideas

Directions that the code and history show. Work items are only in the monorepo `roadmap.htm`; the code cites `ROAD-3478`, `ROAD-3535` and `ROAD-3731`.

- **HomeKit pairing is the missing door.** The code names SRP6a, Curve25519 and ChaCha20-Poly1305, and holds `PairPin` for that day. It waits for hardware to test against.
- **Same shape as the Cast bridge.** Consoles write a verb; all protocol detail stays in the plugin.
- **Panels come from the plugin.** The plugin presents one panel for each device, and they expire when the device goes quiet.
- **One process for browse and control.** Two processes would be two publishers on one tree.

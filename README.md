# APK:plugin:APPLETV

AppleTV browse and control, one container.

| | |
|---|---|
| **Recipe** | `Docker/docker-compose.yml` — no Dockerfile: it runs a binary from the shared plugin image built by `APK:plugins:Build` |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.vendors.APPLETV.git) — crate `SRC/Discovery:AppleTV`, bin `apk-appletv`; built by the shared plugin image |
| **Profile** | `vendors` |
| **Talks to** | the broker only |

Two threads in `workers/discovery.rs`. Browse and control in ONE process: two copies would be two publishers on one retained tree. Moved into its own container by PLAN-3316.01.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

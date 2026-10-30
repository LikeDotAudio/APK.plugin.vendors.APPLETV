// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! `apk-appletv` — AppleTV browse AND control, in one process on purpose: audit §10.2 says exactly one copy of the
//! pair, because two would put two publishers on one retained tree (PLAN-3316.01).

//!
//! `panels = [appletv]`: every Apple TV presents its own panel, retained at
//! `APK.audio/System/Gui/Panels/appletv-<host>` (`device_depth: 1`).

apk_plugin_runner::main!(token = "appletv", lib = apkaudio_appletv, run = [run_browse_agent, run_control_agent], panels = [appletv]);

// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
//! The bridge between an Apple TV console and an AirPlay receiver.
//!
//! Same shape as the Cast bridge, and for the same reason: the console publishes
//! a value on `.../Device/<device>/Control/<Verb>` and knows nothing about
//! AirPlay, while everything protocol-shaped happens here.
//!
//! # It also publishes back
//!
//! The Cast bridge only sends. This one also retains a `paired` topic per
//! device, because AirPlay has an answer Cast does not: *the device is there,
//! and it will not talk to you yet*. The console's Pairing block reads that
//! topic, so an operator pressing PLAY against a current tvOS is told why
//! nothing happened instead of watching a button do nothing.
//!
//! That readout is the honest half of an incomplete capability. See
//! [`crate::airplay`] for exactly which receivers this drives today and what
//! completing the rest requires.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::airplay::{Outcome, Receiver};

/// `…/Protocols/appletv/Device/#` — every command under every device row.
fn device_filter() -> String {
    format!("{}/#", crate::device_root())
}

/// `…/Protocols/appletv/Device/` — stripped off a command topic to leave
/// `<device>/<verb>`.
fn topic_root() -> String {
    format!("{}/", crate::device_root())
}

#[derive(Clone, Debug, Default)]
struct Endpoint {
    address: String,
    /// The last level a `Volume` command set, as a unit float — what un-mute
    /// returns to. The console's fader is retained, so it arrives on connect.
    level: Option<f32>,
}

/// Blocking control loop — run this on a dedicated thread.
pub fn run_control_agent(mqtt_host: &str, mqtt_port: u16) {
    // The runner's session: client id unique per node and process (the fixed
    // `apkaudio-appletv-control` had two `vendors` nodes on one broker evicting
    // each other), credentials, keep-alive. Read here rather than drained,
    // because this agent acts on what arrives.
    let (client, mut connection) = apk_plugin_runner::session::Session::new("appletv", "control")
        .to(mqtt_host, mqtt_port)
        .capacity(64)
        .connect();

    let filter = device_filter();
    let root = topic_root();
    if let Err(e) = client.subscribe(filter.as_str(), rumqttc::QoS::AtLeastOnce) {
        apk_plugin_runner::elog!(error, "❌ [ATV-CTL] could not subscribe: {e}");
        apk_plugin_runner::loopback::fatal(format!("control could not subscribe: {e}"));
        return;
    }

    let book: Arc<Mutex<HashMap<String, Endpoint>>> = Arc::new(Mutex::new(HashMap::new()));

    println!("🚀 [ATV-CTL] listening for console commands on {filter}");

    // Paced: an unpaced refusal here reconnects inside the same
    // millisecond. See apkaudio_contracts::broker_backoff.
    let mut backoff = apkaudio_contracts::broker_backoff::Backoff::new();
    for event in connection.iter() {
        // Ticks the runner's watchdog. The session pings every 30 s and a
        // refused broker is retried within 60 s, so an idle console still comes
        // round; a command handler that never returns is a stall.
        apk_plugin_runner::tick();
        let Some(event) = apkaudio_contracts::broker_backoff::step(
            "appletv:control", &mut backoff, event, apk_plugin_runner::session::is_refusal) else {
            continue;
        };
        let rumqttc::Event::Incoming(rumqttc::Packet::Publish(publish)) = event else {
            continue;
        };
        let Some(rest) = publish.topic.strip_prefix(root.as_str()) else {
            continue;
        };
        let payload = String::from_utf8_lossy(&publish.payload).to_string();
        let parts: Vec<&str> = rest.split('/').collect();
        // <device>/<key...>
        if parts.len() < 2 {
            continue;
        }
        let device = parts[0].to_string();

        match &parts[1..] {
            ["addresses"] => {
                // The first address is the routable one the browse agent puts
                // first; the rest are link-local, which no HTTP client can use
                // without a scope id.
                let first = payload.split(',').next().unwrap_or("").trim().to_string();
                if !first.is_empty() && first != "N/A" {
                    let mut b = book.lock().unwrap_or_else(|e| e.into_inner());
                    b.entry(device).or_default().address = first;
                }
            }
            // THE LEAF COMES FROM THE CONTRACT, not from a literal here. This
            // arm and its twin in the other vendor crate arrived at `"Control"`
            // independently, and `panel_template::bind_control` writes the same
            // word a third time — a grammar fourteen consoles depend on, agreed
            // by four spellings and held by nothing. `topics::DEVICE_CONTROL_LEAF`
            // is that word, and `topics::device_control` composes the whole
            // address. PLAN-914.01.
            [leaf, verb] if *leaf == apkaudio_contracts::topics::DEVICE_CONTROL_LEAF => {
                let value = Value::parse(&payload);
                handle_control(&client, &device, verb, &value, publish.retain, &book);
            }
            _ => {}
        }
    }
}

pub(crate) struct Value {
    number: Option<f64>,
    truthy: bool,
}

impl Value {
    pub(crate) fn parse(payload: &str) -> Self {
        let raw = extract_value(payload).unwrap_or_else(|| payload.trim().to_string());
        let number = raw.parse::<f64>().ok();
        let truthy = match &number {
            Some(n) => *n != 0.0,
            None => {
                let t = raw.trim().trim_matches('"');
                t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("on")
            }
        };
        Self { number, truthy }
    }
}

/// Pull `"value": …` out of the browser's envelope — see the Cast bridge for why
/// this is scanned rather than deserialized.
fn extract_value(payload: &str) -> Option<String> {
    let key = "\"value\"";
    let at = payload.find(key)? + key.len();
    let rest = payload[at..].trim_start().strip_prefix(':')?.trim_start();
    if let Some(quoted) = rest.strip_prefix('"') {
        let end = quoted.find('"')?;
        return Some(quoted[..end].to_string());
    }
    let end = rest.find(|c: char| c == ',' || c == '}').unwrap_or(rest.len());
    Some(rest[..end].trim().to_string())
}

/// What one `Control/<Verb>` write asks of the receiver — decided without a
/// network, so the panel's writes can be held to it by a test.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Plan {
    /// A press that is retained or not truthy: not a press (see below).
    Ignore,
    /// A text field (`PairPin`): kept until the press that uses it. Nothing
    /// uses it yet — completing a HomeKit pairing is not implemented (see
    /// [`crate::airplay`]) — so it is held, never sent.
    Hold,
    Volume(f32),
    Mute(bool),
    Rate(f32),
    Stop,
    /// Ask the device where it stands (the pairing buttons).
    Status,
    /// A real console key AirPlay's HTTP surface has nowhere to send.
    NeedsMediaRemote,
    /// No AirPlay command at all.
    Unknown,
}

pub(crate) fn plan(verb: &str, value: &Value, retained: bool) -> Plan {
    if verb == "PairPin" {
        return Plan::Hold;
    }
    // Same rule as the Cast bridge: a level is state and is obeyed however it
    // arrives; a press is obeyed only when it is a live, truthy press, so a
    // retained payload cannot replay it at every reconnect.
    let momentary = !matches!(verb, "Volume" | "Mute");
    if momentary && (retained || !value.truthy) {
        return Plan::Ignore;
    }
    match verb {
        "Volume" => value.number.map(|v| Plan::Volume(((v / 100.0) as f32).clamp(0.0, 1.0))).unwrap_or(Plan::Ignore),
        "Mute" => Plan::Mute(value.truthy),
        "Play" => Plan::Rate(1.0),
        "Pause" => Plan::Rate(0.0),
        "Stop" => Plan::Stop,
        // The pairing buttons reach the device only to ask it where it stands.
        // Completing a HomeKit pairing is not implemented — see `airplay` — and
        // a BEGIN that pretended otherwise would be worse than one that reports
        // the truth to the readout below.
        "PairBegin" | "PairFinish" => Plan::Status,
        // Deliberately not mapped: AirPlay's HTTP surface has no queue or
        // directional keys. Those live behind the MediaRemote channel, which is
        // inside the pairing this agent does not yet complete. Saying so beats
        // sending a request that would 404.
        "Next" | "Previous" | "Menu" | "Home" | "Select" | "Up" | "Down" | "Left" | "Right" => Plan::NeedsMediaRemote,
        _ => Plan::Unknown,
    }
}

fn handle_control(
    client: &rumqttc::Client,
    device: &str,
    verb: &str,
    value: &Value,
    retained: bool,
    book: &Arc<Mutex<HashMap<String, Endpoint>>>,
) {
    let plan = plan(verb, value, retained);

    let (address, remembered) = {
        let mut b = book.lock().unwrap_or_else(|e| e.into_inner());
        let entry = b.entry(device.to_string()).or_default();
        // Remembered before the address check: a retained fader that lands
        // before discovery has found the device is still the level to restore.
        if let Plan::Volume(level) = plan {
            entry.level = Some(level);
        }
        // The browse agent's own resolution first (same process, no wait for
        // the 30 s restate); the address learned off the bus second.
        (crate::address_of(device).or(Some(entry.address.clone())), entry.level)
    };
    match plan {
        Plan::Ignore | Plan::Hold => return,
        Plan::NeedsMediaRemote => {
            report(client, device, "needs MediaRemote pairing");
            return;
        }
        Plan::Unknown => {
            println!("⚠️  [ATV-CTL] {device}: no AirPlay command for '{verb}'");
            return;
        }
        _ => {}
    }
    let Some(address) = address.filter(|a| !a.is_empty()) else {
        println!("⚠️  [ATV-CTL] {device} has no address yet — {verb} dropped");
        return;
    };
    let receiver = Receiver::new(address, crate::airplay::AIRPLAY_PORT);

    let outcome = match plan {
        Plan::Volume(level) => receiver.volume(level),
        Plan::Mute(muted) => receiver.muted(muted, remembered),
        Plan::Rate(rate) => receiver.rate(rate),
        Plan::Stop => receiver.stop(),
        Plan::Status => receiver.status(),
        Plan::Ignore | Plan::Hold | Plan::NeedsMediaRemote | Plan::Unknown => return,
    };

    match outcome {
        Ok(Outcome::NoLevelToRestore) => {
            println!("⚠️  [ATV-CTL] {device}: un-mute with no level known yet — move the fader; nothing sent");
        }
        Ok(Outcome::Done) => report(client, device, "yes"),
        Ok(Outcome::PairingRequired) => {
            println!("⚠️  [ATV-CTL] {device} requires pairing — {verb} refused");
            report(client, device, "pairing required");
        }
        Ok(Outcome::Refused(code)) => {
            println!("⚠️  [ATV-CTL] {device} refused {verb} with {code}");
            report(client, device, &format!("refused ({code})"));
        }
        Err(e) => {
            println!("⚠️  [ATV-CTL] {device} {verb} failed: {e}");
            report(client, device, "unreachable");
        }
    }
}

/// Retain what this agent knows about its standing with a device.
///
/// Retained because it is state, not an event: a console opened an hour from now
/// must be told the device needs pairing without having to press a button to
/// find out.
fn report(client: &rumqttc::Client, device: &str, state: &str) {
    // Built by the contract: `device` is one segment off a topic this agent
    // subscribed to, so a refusal is a topic it never heard — said, not sent.
    match apkaudio_contracts::topics::protocols("appletv", &["Device", device, "paired"]) {
        Ok(topic) => {
            apk_plugin_runner::loopback::published(client.publish(topic, rumqttc::QoS::AtLeastOnce, true, state.as_bytes()).is_ok());
        }
        Err(e) => apk_plugin_runner::elog!(warn, "⚠️  [ATV-CTL] {device}: no `paired` topic — {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_browsers_envelope_is_unwrapped_to_its_value() {
        let v = Value::parse(r#"{"servername":"APK-Shop","topic":"x","value":70}"#);
        assert_eq!(v.number, Some(70.0));
        assert!(v.truthy);
        assert!(!Value::parse(r#"{"value":0}"#).truthy);
        assert_eq!(Value::parse("55").number, Some(55.0));
    }

    #[test]
    fn a_key_that_needs_pairing_is_named_rather_than_sent() {
        // Real buttons on the authored console, which AirPlay's HTTP surface
        // genuinely has nowhere to send: the readout names what is in the way.
        let press = Value::parse(r#"{"value":true}"#);
        for verb in ["Next", "Previous", "Menu", "Home", "Select", "Up", "Down", "Left", "Right"] {
            assert_eq!(plan(verb, &press, false), Plan::NeedsMediaRemote, "{verb}");
        }
    }

    #[test]
    fn a_retained_or_released_press_is_not_a_press_but_a_level_is_a_level() {
        assert_eq!(plan("Play", &Value::parse(r#"{"value":true}"#), true), Plan::Ignore);
        assert_eq!(plan("Play", &Value::parse(r#"{"value":false}"#), false), Plan::Ignore);
        assert_eq!(plan("Play", &Value::parse("on"), false), Plan::Rate(1.0));
        assert_eq!(plan("Volume", &Value::parse(r#"{"value":70}"#), true), Plan::Volume(0.7));
        assert_eq!(plan("Volume", &Value::parse("250"), false), Plan::Volume(1.0), "clamped to unit");
        assert_eq!(plan("Mute", &Value::parse("0"), true), Plan::Mute(false));
    }

    /// THE PANEL CONTRACT (audit 2026-10-30): every `device_control` the
    /// shipped console (`gui/appletv/appletv.json`) writes, in the form its
    /// widget writes it (a fader a number, a button a press, a text input
    /// text, each in the browser's `{"value": …}` envelope), is a write this
    /// agent understands — none falls through to "no AirPlay command".
    #[test]
    fn every_write_the_panel_can_emit_is_understood() {
        let panel = include_str!("../gui/appletv/appletv.json");
        let mut controls: Vec<(String, String)> = Vec::new();
        // (widget type, verb): the nearest `"type"` before each `"device_control"`.
        for (at, _) in panel.match_indices("\"device_control\"") {
            let rest = panel[at + 16..].trim_start().strip_prefix(':').unwrap().trim_start();
            let rest = rest.strip_prefix('"').unwrap();
            let verb = rest[..rest.find('"').unwrap()].to_string();
            let before = &panel[..at];
            let t = before.rfind("\"type\"").expect("a widget has a type");
            let ty = before[t + 6..].trim_start().strip_prefix(':').unwrap().trim_start().strip_prefix('"').unwrap();
            controls.push((ty[..ty.find('"').unwrap()].to_string(), verb));
        }
        assert!(controls.len() >= 10, "{controls:?}");
        for (widget, verb) in &controls {
            let write = match widget.as_str() {
                "_CustomFader" | "_Fader" | "_Knob" => r#"{"value":55}"#,
                "_TextInput" => r#"{"value":"1234"}"#,
                _ => r#"{"value":true}"#,
            };
            let planned = plan(verb, &Value::parse(write), false);
            assert_ne!(planned, Plan::Unknown, "the panel's {widget} writes `{verb}`, which nothing obeys");
            assert_ne!(planned, Plan::Ignore, "the panel's {widget} `{verb}` press is never acted on");
        }
    }
}

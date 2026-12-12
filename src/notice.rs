//! Notices over the game, shown by aLogs in the player's chosen place, queued with every other plug-in's
//! (docs/plugin-makers.md, "Notices over the game").
//!
//! A notice is a JSON file in `%LOCALAPPDATA%\aLogs\meter\notices\`, written whole then renamed, named so the names
//! sort by time. Send one only while `%LOCALAPPDATA%\aLogs\meter\status.json` says `"notices": true` and is under
//! 5 s old: otherwise nobody shows it and it would pile up.

use crate::{now_ms, write_whole};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

fn meter_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("aLogs").join("meter"))
}

/// Whether aLogs takes notices now.
pub fn allowed() -> bool {
    let Some(status) = meter_dir()
        .and_then(|d| fs::read_to_string(d.join("status.json")).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return false;
    };
    if status.get("notices").and_then(Value::as_bool) != Some(true) {
        return false;
    }
    // "time" is the meter's clock in seconds since 1970 (a number with a fraction); take milliseconds too
    let Some(t) = status.get("time").and_then(Value::as_f64) else { return false };
    let t_ms = if t < 1e11 { t * 1000.0 } else { t };
    (now_ms() as f64 - t_ms).abs() < 5000.0
}

/// One notice: `head` (bold, up to 120 characters), `detail`, an `accent` colour `#rrggbb`, and `from`, a kind
/// from plugin.json's "notices".
pub fn send(head: &str, detail: &str, accent: &str, from: &str) -> std::io::Result<()> {
    let Some(dir) = meter_dir().map(|d| d.join("notices")) else { return Ok(()) };
    fs::create_dir_all(&dir)?;
    let body = json!({"head": head, "detail": detail, "accent": accent, "screen": null, "from": from});
    let name = format!("{}-{}-{}.json", now_ms(), from, std::process::id());
    write_whole(&dir.join(name), body.to_string().as_bytes())
}

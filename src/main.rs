//! An aLogs plug-in's program: the smallest one that does everything aLogs asks of it
//! (github.com/AniiLogs/aLogs, docs/plugin-makers.md, "How a plug-in talks to aLogs").
//!
//! aLogs starts it while the plug-in's switch is on, when plugin.json's `runs` says: "game" (this template: only
//! while the game is open), "page" (while its page is open in aLogs) or "always" (whenever aLogs runs), as
//!
//! ```text
//! example.exe <args from plugin.json> --parent <aLogs' process id> --data <its data folder>
//! ```
//!
//! with no window, its install folder as the working folder. It then:
//!
//! - writes `<data>\hosted\status.json` every second, with `"time"` (ms since 1970): its page shows it, and one older
//!   than 5 s counts as not running. Written whole to a .tmp, then renamed, so nobody reads half a file;
//! - picks up `<data>\hosted\cmd-*.json` (commands from its page, and `quit` from aLogs) and deletes each one;
//!   on `quit` it saves and exits at once (aLogs ends it after 3 s);
//! - re-reads `<data>\settings.json` when it changes (its settings page writes it through aLogs);
//! - exits when aLogs' process is gone.
//!
//! Run it by hand for a try: `cargo run -- --data data` (no --parent: it runs until a quit command or Ctrl+C).
//! Everything it writes stays in its data folder, never in its install folder: aLogs checks those files against the
//! approved download and refuses a changed copy.

mod capture;
mod notice;

use serde_json::{Map, Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The notice kind it sends: plugin.json's "notices" lists it.
const NOTICE_KIND: &str = "example";

fn main() {
    let (parent, data) = args();
    let hosted = data.join("hosted");
    let _ = fs::create_dir_all(&hosted);

    let started = now_ms();
    let mut settings = Settings::load(&data);
    let mut last_command: Value = Value::Null;
    let mut hellos = 0u64;
    let mut last_status = Instant::now() - Duration::from_secs(1);

    loop {
        // aLogs is gone (closed, or crashed): so is the plug-in
        if parent.is_some_and(|pid| !process_alive(pid)) {
            break;
        }

        // commands, oldest first (the names sort by time)
        let mut quit = false;
        for cmd in take_commands(&hosted) {
            let name = cmd.get("command").and_then(Value::as_str).unwrap_or("").to_string();
            match name.as_str() {
                "quit" => quit = true,
                "say-hello" => {
                    hellos += 1;
                    let greeting = settings.greeting();
                    // only while aLogs takes notices (its overlay is up): see notice.rs
                    if settings.notices() && notice::allowed() {
                        let _ = notice::send(&greeting, &format!("Hello number {hellos}"), "#5cb8ff", NOTICE_KIND);
                    }
                }
                _ => {} // an unknown command: ignore it, a newer page may send more than this program knows
            }
            last_command = json!({"command": name, "time": now_ms()});
        }
        if quit {
            break;
        }

        settings.reload_if_changed();

        if last_status.elapsed() >= Duration::from_secs(1) {
            last_status = Instant::now();
            let status = json!({
                "time": now_ms(),
                "started": started,
                "greeting": settings.greeting(),
                "hellos": hellos,
                "last_command": last_command,
                "notices_allowed": notice::allowed(),
                "capture": capture::header(),
            });
            let _ = write_whole(&hosted.join("status.json"), status.to_string().as_bytes());
        }

        std::thread::sleep(Duration::from_millis(200));
    }

    // save what needs saving here, then go: aLogs ends a plug-in that takes more than 3 s
    let _ = fs::remove_file(hosted.join("status.json"));
}

/// `--parent <pid>` and `--data <folder>` (also ALOGS_PLUGIN_DATA); other arguments are plugin.json's "args".
fn args() -> (Option<u32>, PathBuf) {
    let mut parent = None;
    let mut data = std::env::var_os("ALOGS_PLUGIN_DATA").map(PathBuf::from);
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--parent" => parent = it.next().and_then(|p| p.parse().ok()),
            "--data" => data = it.next().map(PathBuf::from),
            _ => {}
        }
    }
    (parent, data.unwrap_or_else(|| PathBuf::from("data")))
}

/// Each `cmd-*.json` in `hosted`, read and deleted, in name order.
fn take_commands(hosted: &Path) -> Vec<Value> {
    let Ok(dir) = fs::read_dir(hosted) else { return Vec::new() };
    let mut files: Vec<PathBuf> = dir
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.starts_with("cmd-") && name.ends_with(".json")
        })
        .collect();
    files.sort();
    let mut out = Vec::new();
    for p in files {
        let cmd = fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
        let _ = fs::remove_file(&p);
        out.extend(cmd);
    }
    out
}

/// The plug-in's settings.json, as its settings page saved it (aLogs merges each save into the file).
struct Settings {
    path: PathBuf,
    seen: Option<SystemTime>,
    values: Map<String, Value>,
}

impl Settings {
    fn load(data: &Path) -> Settings {
        let mut s = Settings { path: data.join("settings.json"), seen: None, values: Map::new() };
        s.reload_if_changed();
        s
    }

    fn reload_if_changed(&mut self) {
        let modified = fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        if modified == self.seen {
            return;
        }
        self.seen = modified;
        self.values = fs::read_to_string(&self.path)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
    }

    fn greeting(&self) -> String {
        let g = self.values.get("greeting").and_then(Value::as_str).unwrap_or("").trim();
        if g.is_empty() { "Hello from the example plug-in".into() } else { g.chars().take(80).collect() }
    }

    fn notices(&self) -> bool {
        self.values.get("notices").and_then(Value::as_bool).unwrap_or(true)
    }
}

/// Writes a file whole: to `<file>.tmp`, then renamed over it.
pub fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if h.is_null() {
            return false;
        }
        let alive = WaitForSingleObject(h, 0) == WAIT_TIMEOUT;
        CloseHandle(h);
        alive
    }
}

#[cfg(not(windows))]
fn process_alive(_: u32) -> bool {
    true
}

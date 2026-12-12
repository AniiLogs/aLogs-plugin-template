//! The game's picture: aLogs captures the game once and shares it with every plug-in through the named shared memory
//! `Local\aLogs.Capture.v2` (github.com/AniiLogs/aLogs, docs/shared-capture.md). A plug-in never captures the screen
//! on its own while aLogs runs; it says `"needs": ["capture"]` in plugin.json and reads this.
//!
//! This example only reads the header, which costs nothing: no picture is taken while no reader asks for one. To get
//! pixels, claim a request slot, write the area you want and a new request id, and copy your picture once the app has
//! served it: the steps are in docs/shared-capture.md ("Reading"), and the field offsets at the top of aLogs'
//! crates/alogs-app/src/capture.rs. Sanctum Helper's crates/alogs-sanctum/src/shared_capture.rs
//! (github.com/AniiLogs/SanctumHelper) is a whole reader to learn from.
//!
//! The mapping exists only while the game does: no mapping is no picture, not an error.

use serde_json::{Value, json};

/// Header fields (little-endian), from docs/shared-capture.md.
const MAGIC: usize = 0; // u32 "ALCP"
const SEQ: usize = 8; // u64, odd while the header is written
const CLIENT_W: usize = 16; // u32
const CLIENT_H: usize = 20; // u32
const FLAGS: usize = 28; // u32: bit 0 a valid image; bits 4-7 the source
const PICTURE_TIME: usize = 32; // u64 unix ms of the newest picture
const CAPTURE_OFF: usize = 60; // u32: 1 while the player switched screen capture off
const HEARTBEAT: usize = 2048; // u64 unix ms: the capture thread is alive

/// What the header says now, or null when there is no shared capture (no game, or aLogs not running).
pub fn header() -> Value {
    read_header().unwrap_or(Value::Null)
}

#[cfg(windows)]
fn read_header() -> Option<Value> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Memory::{FILE_MAP_READ, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile};

    let name: Vec<u16> = "Local\\aLogs.Capture.v2".encode_utf16().chain([0]).collect();
    unsafe {
        let h = OpenFileMappingW(FILE_MAP_READ, 0, name.as_ptr());
        if h.is_null() {
            return None;
        }
        // size 0: the whole mapping (read-only: this example asks for nothing)
        let view = MapViewOfFile(h, FILE_MAP_READ, 0, 0, 0);
        if view.Value.is_null() {
            CloseHandle(h);
            return None;
        }
        let base = view.Value as *const u8;
        let u32_at = |o: usize| std::ptr::read_unaligned(base.add(o) as *const u32);
        let u64_at = |o: usize| std::ptr::read_unaligned(base.add(o) as *const u64);

        let mut out = None;
        if &u32_at(MAGIC).to_le_bytes() == b"ALCP" {
            // read between two equal, even header seqs: the app isn't writing it meanwhile
            for _ in 0..3 {
                let s1 = u64_at(SEQ);
                let v = json!({
                    "width": u32_at(CLIENT_W),
                    "height": u32_at(CLIENT_H),
                    "valid": u32_at(FLAGS) & 1 == 1,
                    "source": (u32_at(FLAGS) >> 4) & 0xf,
                    "picture_time": u64_at(PICTURE_TIME),
                    "switched_off": u32_at(CAPTURE_OFF) == 1,
                    "heartbeat": u64_at(HEARTBEAT),
                });
                if s1 % 2 == 0 && u64_at(SEQ) == s1 {
                    out = Some(v);
                    break;
                }
            }
        }
        UnmapViewOfFile(view);
        CloseHandle(h);
        out
    }
}

#[cfg(not(windows))]
fn read_header() -> Option<Value> {
    None
}

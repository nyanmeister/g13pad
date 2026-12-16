// SPDX-License-Identifier: GPL-3.0-or-later
//! Application voice states are separate from system microphone levels (`audio`).
use crate::audio::{CaptureMonitor, CaptureSample};
use crate::draw::Draw;
use crate::{lcd::Bitmap, screen};
use std::{fs, io::Read, os::unix::fs::OpenOptionsExt, path::Path, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Unavailable,
    Disconnected,
    Muted,
    Unmuted,
    Transmitting,
}
impl State {
    fn label(self) -> &'static str {
        match self {
            Self::Unavailable => "UNAVAILABLE",
            Self::Disconnected => "DISCONNECTED",
            Self::Muted => "MUTED",
            Self::Unmuted => "UNMUTED",
            Self::Transmitting => "TRANSMITTING",
        }
    }
    fn colour(self) -> [u8; 3] {
        match self {
            Self::Muted => [255, 0, 0],
            Self::Unmuted => [0, 255, 0],
            Self::Transmitting => [0, 0, 255],
            Self::Unavailable | Self::Disconnected => [255, 180, 0],
        }
    }
}

pub fn directory() -> Option<std::path::PathBuf> {
    std::env::var_os("G13MAP_VOICE_DIR")
        .map(Into::into)
        .or_else(|| std::env::var_os("XDG_RUNTIME_DIR").map(|p| Path::new(&p).join("g13map/voice")))
}
fn monotonic_ms() -> u64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // Same boot clock as the native Mumble plugin; independent of wall-clock adjustments.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec as u64 * 1000 + ts.tv_nsec as u64 / 1_000_000
}
fn parse(text: &str, now: u64) -> Option<(u64, State)> {
    let mut words = text.split_whitespace();
    let (Some("mumble"), Some("1"), Some(timestamp), Some(state), None) = (
        words.next(),
        words.next(),
        words.next(),
        words.next(),
        words.next(),
    ) else {
        return None;
    };
    let timestamp: u64 = timestamp.parse().ok()?;
    if now.checked_sub(timestamp)? > 2000 {
        return None;
    }
    let state = match state {
        "disconnected" => State::Disconnected,
        "muted" => State::Muted,
        "unmuted" => State::Unmuted,
        "transmitting" => State::Transmitting,
        "unavailable" => State::Unavailable,
        _ => return None,
    };
    Some((timestamp, state))
}
#[derive(Clone, Copy)]
struct Reading {
    pid: u32,
    state: State,
}
fn read_record_at(directory: &Path, now: u64) -> Option<Reading> {
    let Ok(entries) = fs::read_dir(directory) else {
        return None;
    };
    let mut best = None;
    // Bounded work and bounded reads, including a damaged or hostile feed directory.
    for entry in entries.take(128).flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some(pid) = name
            .strip_prefix("mumble-")
            .and_then(|s| s.strip_suffix(".state"))
        else {
            continue;
        };
        if pid.is_empty() || !pid.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Some(pid) = pid.parse::<u32>().ok().filter(|p| *p > 0) else {
            continue;
        };
        let Ok(file) = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(entry.path())
        else {
            continue;
        };
        if !file.metadata().is_ok_and(|m| m.is_file() && m.len() <= 128) {
            continue;
        }
        let mut record = String::new();
        if file.take(129).read_to_string(&mut record).is_err() || record.len() > 128 {
            continue;
        }
        if let Some((timestamp, state)) = parse(&record, now) {
            // With multiple clients, a connected client wins over a disconnected one;
            // actual transmission wins over an idle client. Then use the freshest sample.
            let rank = match state {
                State::Transmitting => 3,
                State::Muted | State::Unmuted => 2,
                State::Disconnected => 1,
                State::Unavailable => 0,
            };
            let candidate = (rank, timestamp, pid, state);
            if best
                .as_ref()
                .is_none_or(|b: &(u8, u64, u32, State)| (rank, timestamp, pid) > (b.0, b.1, b.2))
            {
                best = Some(candidate);
            }
        }
    }
    best.map(|b| Reading {
        pid: b.2,
        state: b.3,
    })
}
fn reading() -> Option<Reading> {
    directory().and_then(|p| read_record_at(&p, monotonic_ms()))
}
#[cfg(test)]
fn read_at(directory: &Path, now: u64) -> State {
    read_record_at(directory, now)
        .map(|r| r.state)
        .unwrap_or(State::Unavailable)
}
#[derive(Clone, Copy)]
struct Status {
    application: State,
    system_muted: Option<bool>,
}
impl Status {
    fn label(self) -> &'static str {
        match (self.application, self.system_muted) {
            (State::Muted, Some(true)) => "MUTED (BOTH)",
            (State::Muted, _) => "MUTED (MUMBLE)",
            (_, Some(true)) => "MUTED (SYSTEM)",
            (State::Unmuted, None) => "MIC UNAVAILABLE",
            (state, _) => state.label(),
        }
    }
    fn colour(self) -> [u8; 3] {
        match (self.application, self.system_muted) {
            (State::Muted, _) | (_, Some(true)) => [255, 0, 0],
            (State::Unmuted, None) => [255, 180, 0],
            (state, _) => state.colour(),
        }
    }
}
fn level_label(peak: Option<f32>) -> String {
    peak.map(|p| format!("{}DB", crate::audio::dbfs(p).round() as i32))
        .unwrap_or("--DB".into())
}
fn paint(status: Status, sample: &CaptureSample, discord: bool) -> screen::Painted {
    let mut bm = Bitmap::blank();
    crate::meter::text(&mut bm, 0, 0, if discord { "DISCORD" } else { "MUMBLE" }, 1);
    if !discord {
        let db = level_label(sample.peak);
        crate::meter::text(&mut bm, 160 - db.len() as i32 * 6, 0, &db, 1);
    }
    crate::meter::text(
        &mut bm,
        0,
        9,
        if discord {
            "NOT CONFIGURED"
        } else {
            status.label()
        },
        1,
    );
    if discord {
        crate::meter::text(&mut bm, 0, 30, "INTEGRATION COMING LATER", 1);
    } else {
        for x in 0..160 {
            if x % 4 == 0 {
                bm.set(x, 28, true);
            }
            if let Some(peak) = sample.history.at(x) {
                let height = (((crate::audio::dbfs(peak) + 60.0) / 60.0) * 21.0).round() as i32;
                bm.fill(x as i32, 42 - height, 1, height + 1, true);
                if peak >= 0.999 {
                    bm.set(x, 19, true);
                }
            }
        }
    }
    (bm, Some(status.colour()))
}
pub fn start(rest: [u8; 3], discord: bool) -> screen::Live {
    let capture = (!discord).then(CaptureMonitor::start);
    screen::Live::start(rest, Duration::from_millis(40), "voice", move |_| {
        let reading = (!discord).then(reading).flatten();
        let sample = capture
            .as_ref()
            .map(|c| c.sample(reading.map(|r| r.pid)))
            .unwrap_or_default();
        paint(
            Status {
                application: reading.map(|r| r.state).unwrap_or(State::Unavailable),
                system_muted: sample.muted,
            },
            &sample,
            discord,
        )
    })
}
pub fn command(args: &[&str]) -> Result<String, String> {
    match args {
        ["status"] => {
            let reading = reading();
            let sample = reading
                .and_then(|r| crate::audio::capture_status(r.pid).ok())
                .unwrap_or_default();
            let status = Status {
                application: reading.map(|r| r.state).unwrap_or(State::Unavailable),
                system_muted: sample.muted,
            };
            Ok(format!("Mumble: {}", status.label()))
        }
        _ => Err("usage: g13map mumble status".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "exports the requested layout comparison; set G13MAP_VOICE_MOCKUP"]
    fn dump_mumble_histogram_mockup() {
        let dir = std::env::var_os("G13MAP_VOICE_MOCKUP").expect("G13MAP_VOICE_MOCKUP");
        let dir = Path::new(&dir);
        fs::create_dir_all(dir).unwrap();
        let save = |name: &str, bm: Bitmap| {
            let mut data = b"P1\n160 43\n".to_vec();
            for y in 0..43 {
                for x in 0..160 {
                    data.extend(if bm.get(x, y) { b"1 " } else { b"0 " });
                }
                data.push(b'\n');
            }
            fs::write(dir.join(format!("{name}.pbm")), data).unwrap();
        };
        for (name, label) in [
            ("b-transmitting", "TRANSMITTING"),
            ("b-system", "MUTED (SYSTEM)"),
            ("b-mumble", "MUTED (MUMBLE)"),
            ("b-both", "MUTED (BOTH)"),
        ] {
            let mut history = crate::audio::History::default();
            for x in 0..160 {
                let peak = match (x / 13) % 5 {
                    0 => 0.002,
                    1 => 0.06,
                    2 => 0.6,
                    3 => 0.018,
                    _ => 0.14,
                };
                let shaped: f32 = peak * (0.65 + (x % 7) as f32 / 20.0);
                history.push(Some(
                    if x < 126 || label == "TRANSMITTING" || label == "MUTED (MUMBLE)" {
                        shaped
                    } else {
                        0.0
                    },
                ));
            }
            let sample = CaptureSample {
                history,
                peak: Some(if label == "TRANSMITTING" || label == "MUTED (MUMBLE)" {
                    0.06
                } else {
                    0.0
                }),
                ..Default::default()
            };
            let status = Status {
                application: if label.contains("MUMBLE") || label.contains("BOTH") {
                    State::Muted
                } else {
                    State::Transmitting
                },
                system_muted: Some(label.contains("SYSTEM") || label.contains("BOTH")),
            };
            save(name, paint(status, &sample, false).0);
        }
    }
    #[test]
    fn live_voice_restores_colour_after_editor_and_then_profile_handoff() {
        let _sandbox = crate::test_support::Sandbox::new("voice-editor");
        let dir = directory().unwrap();
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("mumble-1.state"),
            format!("mumble 1 {} transmitting", monotonic_ms()),
        )
        .unwrap();
        let pipe = crate::test_support::PanelPipe::new();
        let live = start([19, 0, 127], false);
        let consume = |rgb: &[u8]| {
            let mut bytes = pipe.read();
            if bytes.len() < rgb.len() + crate::lcd::BYTES {
                bytes.extend(pipe.read());
            }
            assert!(
                bytes.starts_with(rgb),
                "missing colour restoration: {} bytes",
                bytes.len()
            );
            assert_eq!(bytes.len(), rgb.len() + crate::lcd::BYTES);
        };
        consume(b"rgb 0 0 255\n");
        pipe.expect_quiet();
        let editor = crate::lcd::editor_lock().unwrap();
        std::thread::sleep(Duration::from_millis(80));
        pipe.expect_quiet();
        drop(editor);
        consume(b"rgb 0 0 255\n");
        drop(live);
        assert_eq!(pipe.read(), b"rgb 19 0 127\n");
        pipe.expect_quiet();
    }
    #[test]
    fn actual_transmission_colours_and_strict_expiry() {
        for (word, state, colour) in [
            ("muted", State::Muted, [255, 0, 0]),
            ("unmuted", State::Unmuted, [0, 255, 0]),
            ("transmitting", State::Transmitting, [0, 0, 255]),
        ] {
            assert_eq!(
                parse(&format!("mumble 1 1000 {word}\n"), 3000),
                Some((1000, state))
            );
            assert_eq!(
                paint(
                    Status {
                        application: state,
                        system_muted: Some(false)
                    },
                    &CaptureSample::default(),
                    false
                )
                .1,
                Some(colour)
            );
            assert_eq!(parse(&format!("mumble 1 1000 {word}"), 3001), None);
        }
        for record in [
            "mumble 1 3001 transmitting",
            "mumble 2 3000 transmitting",
            "mumble 1 3000 talking",
            "mumble 1 3000 transmitting extra",
            "discord 1 3000 transmitting",
        ] {
            assert_eq!(parse(record, 3000), None, "{record}");
        }
        if let Some(dir) = std::env::var_os("G13MAP_VOICE_DUMP") {
            let dir = Path::new(&dir);
            fs::create_dir_all(dir).unwrap();
            for state in [
                State::Muted,
                State::Unmuted,
                State::Transmitting,
                State::Disconnected,
                State::Unavailable,
            ] {
                let bm = paint(
                    Status {
                        application: state,
                        system_muted: Some(false),
                    },
                    &CaptureSample::default(),
                    false,
                )
                .0;
                let mut pgm = b"P5\n160 43\n255\n".to_vec();
                pgm.extend(bm.gray());
                fs::write(dir.join(format!("{}.pgm", state.label())), pgm).unwrap();
            }
        }
    }
    #[test]
    fn independent_mutes_take_priority_over_transmission_and_unknown_levels() {
        for (peak, label) in [
            (None, "--DB"),
            (Some(0.0), "-60DB"),
            (Some(0.1), "-20DB"),
            (Some(1.0), "0DB"),
            (Some(0.9999), "0DB"),
        ] {
            assert_eq!(level_label(peak), label);
        }
        for (application, system, label, colour) in [
            (
                State::Transmitting,
                Some(true),
                "MUTED (SYSTEM)",
                [255, 0, 0],
            ),
            (State::Muted, Some(false), "MUTED (MUMBLE)", [255, 0, 0]),
            (State::Muted, Some(true), "MUTED (BOTH)", [255, 0, 0]),
            (State::Muted, None, "MUTED (MUMBLE)", [255, 0, 0]),
            (State::Unmuted, Some(false), "UNMUTED", [0, 255, 0]),
            (
                State::Transmitting,
                Some(false),
                "TRANSMITTING",
                [0, 0, 255],
            ),
            (State::Unmuted, None, "MIC UNAVAILABLE", [255, 180, 0]),
        ] {
            let status = Status {
                application,
                system_muted: system,
            };
            assert_eq!(status.label(), label);
            assert_eq!(status.colour(), colour);
        }
        let mut sample = CaptureSample::default();
        sample.history.push(Some(0.1)); // -20dBFS -> fourteen pixels above baseline42.
        sample.peak = Some(0.1);
        let bm = paint(
            Status {
                application: State::Transmitting,
                system_muted: Some(false),
            },
            &sample,
            false,
        )
        .0;
        assert!(bm.get(159, 28));
        assert!(!bm.get(159, 27));
        assert!(!bm.get(159, 19));
        sample.history.push(Some(1.0));
        assert!(paint(
            Status {
                application: State::Muted,
                system_muted: Some(true)
            },
            &sample,
            false
        )
        .0
        .get(159, 19));
    }
    #[test]
    fn generated_valid_records_and_single_field_corruptions() {
        let mut seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;
        for _ in 0..512 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let timestamp = 100_000 + seed % 1_000_000;
            let (word, state) = [
                ("muted", State::Muted),
                ("unmuted", State::Unmuted),
                ("transmitting", State::Transmitting),
                ("disconnected", State::Disconnected),
            ][(seed % 4) as usize];
            let record = format!("mumble 1 {timestamp} {word}");
            assert_eq!(parse(&record, timestamp + 500), Some((timestamp, state)));
            assert_eq!(parse(&record, timestamp + 20_000), None);
            assert_eq!(parse(&record, timestamp - 1), None);
            assert_eq!(
                parse(&record.replacen("mumble 1", "mumble 9", 1), timestamp),
                None
            );
            assert_eq!(parse(&format!("{record} muted"), timestamp), None);
        }
    }
    #[test]
    fn feed_selection_crash_expiry_and_untrusted_files() {
        let sandbox = crate::test_support::Sandbox::new("voice");
        let dir = sandbox.dir.join("feeds");
        fs::create_dir(&dir).unwrap();
        let put = |name: &str, record: &str| fs::write(dir.join(name), record).unwrap();
        put("mumble-11.state", "mumble 1 1000 transmitting");
        put("mumble-12.state", "mumble 1 1100 disconnected");
        assert_eq!(read_at(&dir, 1200), State::Transmitting);
        put("mumble-11.state", "mumble 1 1200 muted");
        assert_eq!(read_at(&dir, 1250), State::Muted);
        put("mumble-12.state", "mumble 1 1300 unmuted");
        assert_eq!(read_at(&dir, 1400), State::Unmuted);
        put("mumble-13.state", &"x".repeat(200));
        put("discord-14.state", "mumble 1 1400 transmitting");
        std::os::unix::fs::symlink(dir.join("discord-14.state"), dir.join("mumble-15.state"))
            .unwrap();
        assert_eq!(read_at(&dir, 1400), State::Unmuted);
        assert_eq!(read_at(&dir, 3400), State::Unavailable);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Now-playing presentation. Acquisition outlives profile visibility; no controls.
use super::{mpd_send_status, Client, Error};
use crate::draw::Draw;
use crate::{
    audio::MusicPeaks,
    lcd::{Bitmap, BYTES, W},
};
use serde_json::Value;
use std::{
    ffi::c_void,
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::{Duration, Instant},
};
mod small;
mod title;
#[cfg(test)]
use title::Long;
use title::Look;
#[link(name = "mpdclient")]
unsafe extern "C" {
    fn mpd_send_current_song(p: *mut c_void) -> bool;
}
fn value<'a>(p: &'a [(String, String)], key: &str) -> Option<&'a str> {
    p.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}
/// The host of a stream's address, without the login or port that may be around it.
fn host(address: &str) -> &str {
    let authority = address.split('/').next().unwrap_or(address);
    let host = authority.rsplit('@').next().unwrap_or(authority);
    host.rsplit_once(':')
        .filter(|(_, port)| port.bytes().all(|b| b.is_ascii_digit()))
        .map_or(host, |(host, _)| host)
}
fn number(p: &[(String, String)], key: &str) -> Option<f64> {
    value(p, key)?
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n >= 0.)
}
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(256).collect()
}
#[derive(Clone, Default, Debug)]
struct Track {
    id: Option<u32>,
    uri: String,
    song: String,
    artist: String,
    playing: bool,
    paused: bool,
    elapsed: Option<f64>,
    duration: Option<f64>,
    count: Option<u64>,
    last: Option<u64>,
}
impl Track {
    fn metadata(status: &[(String, String)], song: &[(String, String)]) -> Result<Self, Error> {
        let id = value(status, "songid").and_then(|v| v.parse().ok());
        let song_id = value(song, "Id").and_then(|v| v.parse().ok());
        if id != song_id {
            return Err(Error::Offline);
        }
        let uri = value(song, "file").unwrap_or("").to_owned();
        let tag = |key| value(song, key).filter(|s| !s.is_empty()).map(clean);
        let (name, artist) = if uri.is_empty() {
            ("MPD: STOPPED".into(), Some(String::new()))
        } else if let Some((_, address)) = uri.split_once("://") {
            // A station sends its name, and the song (often "artist - song") as the title.
            match (tag("Title"), tag("Name")) {
                (Some(title), station) => (title, tag("Artist").or(station)),
                (None, station) => (
                    station.unwrap_or_else(|| clean(host(address))),
                    tag("Artist"),
                ),
            }
        } else {
            let filename = uri.rsplit('/').next().unwrap_or(&uri);
            let stem = filename.rsplit_once('.').map_or(filename, |(stem, _)| stem);
            (tag("Title").unwrap_or_else(|| clean(stem)), tag("Artist"))
        };
        let nobody = if uri.contains("://") {
            "Stream"
        } else {
            "Unknown artist"
        };
        Ok(Self {
            id,
            uri,
            song: name,
            artist: artist.unwrap_or_else(|| nobody.into()),
            playing: value(status, "state") == Some("play"),
            paused: value(status, "state") == Some("pause"),
            elapsed: number(status, "elapsed"),
            duration: number(status, "duration")
                .or_else(|| number(song, "duration"))
                .filter(|n| *n > 0.),
            ..Default::default()
        })
    }
    /// Artist and song in one text, for the one-row look.
    fn identity(&self) -> String {
        if self.artist.is_empty() {
            return self.song.clone();
        }
        let both = format!("{} - {}", self.artist, self.song);
        both.chars().take(256).collect()
    }
    fn history(&mut self, endpoint: &str, response: &Value) {
        // A previous song's snapshot, or another MPD endpoint, must not leak counts.
        self.count = None;
        self.last = None;
        if response["uri"].as_str() != Some(&self.uri)
            || response["endpoint"].as_str() != Some(endpoint)
        {
            return;
        }
        self.count = response["playcount"].as_u64();
        self.last = response["lastplayed"].as_u64().filter(|n| *n > 0);
    }
}
fn history(track: &mut Track, endpoint: &str) {
    let data = g13pad_music::request_timeout("track", Duration::from_millis(300))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok());
    track.history(endpoint, data.as_ref().unwrap_or(&Value::Null));
}
fn time(value: Option<f64>) -> String {
    value
        .filter(|v| v.is_finite() && *v >= 0. && *v <= 999_999.)
        .map_or("--:--".into(), |s| crate::meter::clock(s.floor() as u64))
}
fn compact(n: u64) -> String {
    for (size, suffix) in [
        (1_000_000_000_000_000_000, "E"),
        (1_000_000_000_000_000, "Q"),
        (1_000_000_000_000, "T"),
        (1_000_000_000, "B"),
        (1_000_000, "M"),
        (1000, "K"),
    ] {
        if n >= size {
            return format!("{:.1}{suffix}", n as f64 / size as f64);
        }
    }
    n.to_string()
}
fn history_line(track: &Track) -> String {
    let n = track.count.map_or("--".into(), |n| n.to_string());
    let noun = if track.count == Some(1) {
        "play"
    } else {
        "plays"
    };
    let date = track
        .last
        .and_then(g13pad_music::local_date)
        .unwrap_or_else(|| {
            if track.count == Some(0) {
                "never".into()
            } else {
                "--".into()
            }
        });
    let text = format!("{n} {noun}, last {date}");
    if text.len() <= 26 {
        text
    } else {
        format!(
            "{} {noun}, {date}",
            track.count.map_or("--".into(), compact)
        )
    }
}
/// The play count for the clock row: whole where it fits in `room` columns, else short,
/// else nothing.
fn plays(count: Option<u64>, room: i32) -> Option<String> {
    let noun = if count == Some(1) { "PLAY" } else { "PLAYS" };
    let whole = count.map_or("--".into(), |n| n.to_string());
    let short = count.map_or("--".into(), compact);
    [whole, short]
        .into_iter()
        .map(|n| format!("{n} {noun}"))
        .find(|s| s.len() as i32 * 6 - 1 <= room)
}
#[derive(Clone, PartialEq)]
struct Graph {
    values: [Option<f32>; W],
    next: usize,
}
impl Default for Graph {
    fn default() -> Self {
        Self {
            values: [None; W],
            next: 0,
        }
    }
}
impl Graph {
    fn push(&mut self, playing: bool, peak: Option<f32>) {
        if playing {
            self.values[self.next] = peak
                .filter(|p| p.is_finite() && *p >= 0.)
                .map(|p| p.min(1.));
            self.next = (self.next + 1) % W;
        }
    }
    fn paint(&self, bm: &mut Bitmap) {
        for x in 0..W {
            if x % 4 == 0 {
                bm.set(x, 35, true);
            }
            if let Some(p) = self.values[(self.next + x) % W] {
                let db = if p > 0.001 {
                    (20. * p.log10()).max(-60.)
                } else {
                    -60.
                };
                let height = (((db + 60.) / 60.) * 10.).round() as i32;
                bm.fill(x as i32, 42 - height, 1, height + 1, true);
                if p >= 0.999 {
                    bm.set(x, 31, true);
                }
            }
        }
    }
}
fn render(
    track: Result<&Track, Error>,
    graph: &Graph,
    look: Look,
    age: Duration,
    title: &title::Rows,
) -> [u8; BYTES] {
    let mut bm = Bitmap::blank();
    match track {
        Err(e) => {
            crate::meter::text(&mut bm, 0, 2, e.label(), 1);
            crate::meter::text(&mut bm, 0, 12, "WAITING FOR DAEMON", 1);
        }
        Ok(t) => {
            title.paint(&mut bm, age);
            let elapsed = time(t.elapsed);
            let remaining = match t.elapsed.zip(t.duration) {
                Some((p, d)) => format!("-{}", time(Some((d - p).max(0.)))),
                None => time(None),
            };
            let right = (W as i32 - remaining.len() as i32 * 6 + 1).max(0);
            crate::meter::text(&mut bm, 0, 20, &elapsed, 1);
            crate::meter::text(&mut bm, right, 20, &remaining, 1);
            let mut pause = 77;
            if look.one_row {
                crate::meter::text(&mut bm, 0, 11, &history_line(t).to_ascii_uppercase(), 1);
            } else {
                // Centred between clocks of any length, with room kept for the pause sign
                // on its left, so neither pausing nor the clock moves it.
                let left = elapsed.len() as i32 * 6 - 1;
                let half = (80 - (left + 2 + 10)).min(right - 2 - 80);
                if let Some(plays) = plays(t.count, half * 2) {
                    let start = 80 - (plays.len() as i32 * 6 - 1) / 2;
                    crate::meter::text(&mut bm, start, 20, &plays, 1);
                    pause = start - 10;
                }
            }
            if t.paused {
                bm.fill(pause, 21, 2, 5, true);
                bm.fill(pause + 4, 21, 2, 5, true);
            }
            let fill = t
                .elapsed
                .zip(t.duration)
                .map(|(p, d)| ((p / d).clamp(0., 1.) * W as f64).round() as usize);
            bm.line(0, 29, W as i32 - 1, 29);
            if let Some(n) = fill {
                bm.fill(0, 28, n as i32, 1, true);
            }
            graph.paint(&mut bm);
        }
    }
    bm.0.try_into().unwrap()
}
/// The rows the look wants set.
fn request(title: &title::Rows, track: &Track, look: Look) {
    if look.one_row {
        title.request(&[&track.identity()], look);
    } else {
        title.request(&[&track.song, &track.artist], look);
    }
}
fn local(endpoint: &str) -> bool {
    endpoint.starts_with("unix:")
        || endpoint
            .strip_prefix("tcp:")
            .and_then(|s| s.rsplit_once(':'))
            .and_then(|(host, _)| host.parse::<std::net::IpAddr>().ok())
            .is_some_and(|ip| ip.is_loopback())
}
enum Message {
    Display(bool, SyncSender<()>),
    Stop,
}
pub struct Live {
    tx: SyncSender<Message>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Live {
    pub fn start() -> Self {
        let (tx, rx) = mpsc::sync_channel(8);
        let worker = thread::spawn(move || run(rx));
        Self {
            tx,
            worker: Some(worker),
        }
    }
    /// Ack after the old frame has retired; then the next profile owns the LCD.
    pub fn display(&self, on: bool) {
        let (tx, rx) = mpsc::sync_channel(0);
        if self.tx.send(Message::Display(on, tx)).is_ok() {
            let _ = rx.recv();
        }
    }
}
impl Drop for Live {
    fn drop(&mut self) {
        let _ = self.tx.send(Message::Stop);
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
fn run(rx: Receiver<Message>) {
    let endpoint = g13pad_music::daemon_endpoint().unwrap_or_default();
    let peaks = MusicPeaks::start();
    let title = title::Rows::start();
    let mut graph = Graph::default();
    let mut client = None;
    let mut daemon_pid = None;
    let mut track: Result<Track, Error> = Err(Error::Offline);
    let mut song = Vec::new();
    let mut look = Look::load();
    let mut visible = true;
    let start = Instant::now();
    let mut due = start;
    let mut metadata_due = start;
    let mut history_due = start;
    let mut graph_due = start;
    let mut shown = None;
    let mut last_refresh = start;
    let mut write_retry = start;
    loop {
        match rx.recv_timeout(Duration::from_millis(20)) {
            Ok(Message::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Ok(Message::Display(on, ack)) => {
                visible = on;
                shown = None;
                let _ = ack.send(());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        let now = Instant::now();
        if now >= due {
            let result = (|| {
                if client.is_none() {
                    let connected = Client::connect()?;
                    let pid = connected.process_id();
                    if daemon_pid.is_some() && pid.is_some() && daemon_pid != pid {
                        graph = Graph::default();
                    }
                    if pid.is_some() {
                        daemon_pid = pid;
                    }
                    client = Some(connected);
                    metadata_due = now;
                    history_due = now;
                }
                let c = client.as_mut().unwrap();
                let status = c.pairs(mpd_send_status)?;
                let id = value(&status, "songid").and_then(|v| v.parse::<u32>().ok());
                if now >= metadata_due || track.as_ref().ok().map(|t| t.id) != Some(id) {
                    song = c.pairs(mpd_send_current_song)?;
                    metadata_due = now + Duration::from_secs(1);
                }
                let mut next = match Track::metadata(&status, &song) {
                    Ok(next) => next,
                    Err(_) => {
                        let status = c.pairs(mpd_send_status)?;
                        song = c.pairs(mpd_send_current_song)?;
                        Track::metadata(&status, &song)?
                    }
                };
                if let Ok(old) = &track {
                    if old.uri == next.uri {
                        next.count = old.count;
                        next.last = old.last;
                    }
                }
                if now >= history_due || track.as_ref().ok().is_none_or(|t| t.uri != next.uri) {
                    history(&mut next, &endpoint);
                    history_due = Instant::now() + Duration::from_secs(1);
                    look = Look::load(); // an edit shows within the second
                }
                Ok(next)
            })();
            if result.is_err() {
                client = None;
                song.clear();
                // Keep the ring through a brief reconnect; PID changes retire it.
            }
            track = result;
            due = Instant::now()
                + if client.is_some() {
                    Duration::from_millis(200)
                } else {
                    Duration::from_secs(2)
                };
            if let Ok(t) = &track {
                request(&title, t, look);
            }
            peaks.enable_process(
                local(&endpoint) && track.as_ref().is_ok_and(|t| t.playing || t.paused),
                client.as_ref().and_then(Client::process_id),
            );
        }
        let now = Instant::now();
        if now >= graph_due {
            graph.push(track.as_ref().is_ok_and(|t| t.playing), peaks.sample());
            graph_due = now + Duration::from_millis(40);
        }
        if !visible {
            continue;
        }
        if crate::lcd::editor_open() {
            shown = None;
            continue;
        }
        let frame = render(
            track.as_ref().map_err(|e| *e),
            &graph,
            look,
            title.age(),
            &title,
        );
        if (shown != Some(frame) || last_refresh.elapsed() >= Duration::from_secs(2))
            && now >= write_retry
        {
            match crate::daemon::send_lcd(&frame) {
                Ok(()) => {
                    shown = Some(frame);
                    last_refresh = now;
                }
                Err(_) => write_retry = now + Duration::from_secs(1),
            }
        }
    }
}
pub(super) fn preview(file: &str) -> Result<String, String> {
    let mut client = Client::connect().map_err(|e| e.label().to_owned())?;
    let status = client
        .pairs(mpd_send_status)
        .map_err(|e| e.label().to_owned())?;
    let song = client
        .pairs(mpd_send_current_song)
        .map_err(|e| e.label().to_owned())?;
    let mut track = Track::metadata(&status, &song).map_err(|e| e.label().to_owned())?;
    history(&mut track, &g13pad_music::daemon_endpoint()?);
    let title = title::Rows::start();
    let look = Look::load();
    request(&title, &track, look);
    let peaks = MusicPeaks::start();
    peaks.enable_process(
        track.playing && local(&g13pad_music::daemon_endpoint()?),
        client.process_id(),
    );
    let mut graph = Graph::default();
    for _ in 0..25 {
        thread::sleep(Duration::from_millis(40));
        graph.push(track.playing, peaks.sample());
    }
    std::fs::write(
        file,
        render(Ok(&track), &graph, look, Duration::ZERO, &title),
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("wrote MPD playback LCD preview to {file}"))
}
#[cfg(test)]
mod tests {

    type Tags = &'static [(&'static str, &'static str)];
    /// The review sheet's tracks as MPD describes them: name, tags, plays.
    const CASES: [(&str, Tags, Option<u64>); 9] = [
        (
            "tagged",
            &[
                ("file", "a/1.flac"),
                ("Artist", "Donna Burke"),
                ("Title", "Sins of the Father"),
            ],
            Some(23),
        ),
        (
            "no-artist",
            &[("file", "a/1.flac"), ("Title", "Sins of the Father")],
            Some(1),
        ),
        (
            "no-title",
            &[
                ("file", "Donna Burke/02 Sins of the Father.flac"),
                ("Artist", "Donna Burke"),
            ],
            Some(0),
        ),
        ("untagged", &[("file", "rips/tape 4 side B.wav")], Some(0)),
        (
            "stream",
            &[
                ("file", "http://user:pw@radio.example.org:8000/live.ogg?k=1"),
                ("Name", "Example Radio"),
                ("Title", "Nina Simone - Sinnerman"),
            ],
            None,
        ),
        (
            "long",
            &[
                ("file", "a/1.flac"),
                (
                    "Artist",
                    "Godspeed You! Black Emperor with the Silver Mt. Zion Memorial Orchestra",
                ),
                (
                    "Title",
                    "Like Antennas to Heaven: Moya Sings Baby-O, Edgy Swing Set Acid",
                ),
            ],
            Some(1234),
        ),
        (
            "latin",
            &[
                ("file", "a/1.flac"),
                ("Artist", "Sigur Rós & Björk"),
                ("Title", "Ágætis byrjun – “Svefn-g-englar”"),
            ],
            Some(7),
        ),
        (
            "japanese",
            &[
                ("file", "a/1.flac"),
                ("Artist", "流線形 & 一十三十一"),
                ("Title", "エデンの惑星"),
            ],
            Some(23),
        ),
        (
            "missing",
            &[
                ("file", "a/1.flac"),
                ("Artist", "Ptah 𓀀𓁐"),
                ("Title", "Hymn \u{e123} to Ra"),
            ],
            Some(2),
        ),
    ];
    fn case(name: &str) -> Track {
        let (_, tags, count) = CASES.iter().find(|c| c.0 == name).unwrap();
        let own = |(k, v): &(&str, &str)| (k.to_string(), v.to_string());
        let mut song: Vec<_> = tags.iter().map(own).collect();
        song.push(own(&("Id", "3")));
        let mut status = vec![
            own(&("songid", "3")),
            own(&("state", "play")),
            own(&("elapsed", "46")),
        ];
        if name != "stream" {
            status.push(own(&("duration", "184")));
        }
        Track {
            count: *count,
            last: count.filter(|n| *n > 0).map(|_| 1_789_905_600),
            ..Track::metadata(&status, &song).unwrap()
        }
    }
    /// The frame of `t` once its rows have been up for `ms`.
    fn frame(t: &Track, look: Look, ms: u64, graph: &Graph) -> Bitmap {
        let title = title::Rows::start();
        request(&title, t, look);
        title.wait();
        let bytes = render(Ok(t), graph, look, Duration::from_millis(ms), &title);
        Bitmap::from_lpbm(&bytes).unwrap()
    }

    #[test]
    #[ignore = "writes the review sheet's frames to G13MAP_MPD_DUMP (no live audio/MPD)"]
    fn dump_now_playing_frames() {
        let dir = std::env::var("G13MAP_MPD_DUMP").unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        let mut graph = Graph::default();
        for x in 0..160 {
            graph.push(true, Some((((x as f32) * 0.08).sin() * 0.45 + 0.5).powi(4)));
        }
        let save = |name: String, bm: Bitmap| {
            std::fs::write(format!("{dir}/{name}.lpbm"), &bm.0).unwrap();
        };
        for (name, ..) in CASES {
            let t = case(name);
            for ms in [0, 4000, 8000] {
                save(
                    format!("{name}-{ms}"),
                    frame(&t, Look::default(), ms, &graph),
                );
                let old = Look::parse("rows one\ntitle scroll");
                save(format!("one-{name}-{ms}"), frame(&t, old, ms, &graph));
            }
        }
        let t = Track {
            paused: true,
            playing: false,
            ..case("tagged")
        };
        save("paused-0".into(), frame(&t, Look::default(), 0, &graph));
    }

    #[test]
    fn every_track_has_a_song_and_somebody_to_name() {
        for (name, song, artist) in [
            ("tagged", "Sins of the Father", "Donna Burke"),
            ("no-artist", "Sins of the Father", "Unknown artist"),
            ("no-title", "02 Sins of the Father", "Donna Burke"),
            ("untagged", "tape 4 side B", "Unknown artist"),
            ("stream", "Nina Simone - Sinnerman", "Example Radio"),
        ] {
            let t = case(name);
            assert_eq!(
                (t.song.as_str(), t.artist.as_str()),
                (song, artist),
                "{name}"
            );
        }
        let bare = |file: &str, tags: &[(&str, &str)]| {
            let mut song = vec![("file".to_string(), file.to_string())];
            song.extend(tags.iter().map(|(k, v)| (k.to_string(), v.to_string())));
            let t = Track::metadata(&[], &song).unwrap();
            (t.song, t.artist)
        };
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        // A stream before its first title, and one that never says anything: no login shown.
        let url = "http://user:secret@radio.example.org:8000/live.ogg?key=1";
        assert_eq!(
            bare(url, &[("Name", "Example Radio")]),
            pair("Example Radio", "Stream")
        );
        assert_eq!(bare(url, &[]), pair("radio.example.org", "Stream"));
        assert_eq!(bare("http://[::1]:8000/", &[]), pair("[::1]", "Stream"));
        assert_eq!(
            bare("a/b.flac", &[("Title", ""), ("Artist", "")]),
            pair("b", "Unknown artist")
        );
        assert_eq!(bare("", &[]), pair("MPD: STOPPED", ""));
    }

    #[test]
    fn plays_stand_beside_the_clocks_without_touching_them() {
        // Six columns a character, less the last gap: "23 PLAYS" is 47, "1234 PLAYS" 59.
        assert_eq!(plays(Some(0), 60).as_deref(), Some("0 PLAYS"));
        assert_eq!(plays(Some(1), 60).as_deref(), Some("1 PLAY"));
        assert_eq!(plays(None, 60).as_deref(), Some("-- PLAYS"));
        assert_eq!(plays(Some(23), 47).as_deref(), Some("23 PLAYS"));
        assert_eq!(plays(Some(23), 46), None);
        assert_eq!(plays(Some(1234), 59).as_deref(), Some("1234 PLAYS"));
        // Too long whole (13 characters, 77 columns), short enough as 1.2M.
        assert_eq!(plays(Some(1_234_567), 60).as_deref(), Some("1.2M PLAYS"));
    }

    #[test]
    fn two_rows_are_the_song_the_artist_and_the_clocks() {
        let graph = Graph::default();
        let mut t = case("tagged");
        let bm = frame(&t, Look::default(), 0, &graph);
        // Each part drawn by itself where the sheet had it: rows 0, 10 and 20.
        let mut expected = Bitmap::blank();
        let still = Duration::ZERO;
        small::strip("Sins of the Father").draw(&mut expected, 0, Long::Pages, still);
        small::strip("Donna Burke").draw(&mut expected, 10, Long::Pages, still);
        crate::meter::text(&mut expected, 0, 20, "0:46", 1);
        // 47 columns centred on 80 start at 57; "-2:18" is 29 wide and ends at the edge.
        crate::meter::text(&mut expected, 57, 20, "23 PLAYS", 1);
        crate::meter::text(&mut expected, 131, 20, "-2:18", 1);
        let differs = |a: &Bitmap, b: &Bitmap| -> Vec<(usize, usize)> {
            (0..27)
                .flat_map(|y| (0..W).map(move |x| (x, y)))
                .filter(|&(x, y)| a.get(x, y) != b.get(x, y))
                .collect()
        };
        assert_eq!(differs(&bm, &expected), []);
        // Pausing adds the sign ten columns before the plays and moves nothing.
        t.paused = true;
        let sign: Vec<_> = (21..26)
            .flat_map(|y| [47, 48, 51, 52].map(|x| (x, y)))
            .collect();
        assert_eq!(differs(&frame(&t, Look::default(), 0, &graph), &bm), sign);
        // An hour in, "1:23:45" ends at 41 and "-1:23:45" starts at 113. 999 plays (53
        // columns) fit between; 1234 (59) do not, and are left out, not run into a clock.
        t.paused = false;
        t.elapsed = Some(5025.);
        t.duration = Some(10_050.);
        for (count, drawn) in [(999, true), (1234, false)] {
            t.count = Some(count);
            let bm = frame(&t, Look::default(), 0, &graph);
            let mut clocks = Bitmap::blank();
            crate::meter::text(&mut clocks, 0, 20, "1:23:45", 1);
            crate::meter::text(&mut clocks, 113, 20, "-1:23:45", 1);
            let extra = (20..27).any(|y| (0..W).any(|x| bm.get(x, y) != clocks.get(x, y)));
            assert_eq!(extra, drawn, "{count} plays");
        }
    }

    #[test]
    fn each_long_row_turns_its_own_pages() {
        let graph = Graph::default();
        let t = case("long");
        let texts = [
            (
                0,
                [
                    "Like Antennas to Heaven: Moya",
                    "Sings Baby-O, Edgy Swing Set",
                    "Acid",
                ],
            ),
            (
                10,
                [
                    "Godspeed You! Black Emperor",
                    "with the Silver Mt. Zion",
                    "Memorial Orchestra",
                ],
            ),
        ];
        for page in 0..3 {
            let bm = frame(&t, Look::default(), page as u64 * 4000, &graph);
            for (top, pages) in texts {
                let mut expected = Bitmap::blank();
                let strip = small::strip(pages[page]);
                assert!(strip.width <= W, "{}", pages[page]);
                strip.draw(&mut expected, top, Long::Pages, Duration::ZERO);
                for (x, y) in (top..top + 8).flat_map(|y| (0..W).map(move |x| (x, y))) {
                    assert_eq!(
                        bm.get(x, y),
                        expected.get(x, y),
                        "{} at {x},{y}",
                        pages[page]
                    );
                }
            }
        }
    }

    use super::*;
    #[test]
    fn history_grammar_dates_large_counts_and_mismatched_snapshots() {
        let mut t = Track {
            uri: "x".into(),
            count: Some(1),
            ..Default::default()
        };
        assert_eq!(history_line(&t), "1 play, last --");
        t.count = Some(0);
        assert_eq!(history_line(&t), "0 plays, last never");
        t.count = Some(u64::MAX);
        t.last = Some(1_789_900_000);
        assert!(history_line(&t).len() <= 26);
        t.history(
            "unix:a",
            &serde_json::json!({"uri":"y","endpoint":"unix:a","playcount":23,"lastplayed":0}),
        );
        assert_eq!(t.count, None);
        t.history(
            "unix:a",
            &serde_json::json!({"uri":"x","endpoint":"unix:b","playcount":23}),
        );
        assert_eq!(t.count, None);
        t.history(
            "unix:a",
            &serde_json::json!({"uri":"x","endpoint":"unix:a","playcount":23,"lastplayed":0}),
        );
        assert_eq!(t.count, Some(23));
    }
    #[test]
    fn graph_freezes_and_resumes_without_losing_history() {
        let mut g = Graph::default();
        for i in 0..180 {
            g.push(true, Some(i as f32 / 180.));
        }
        let held = g.clone();
        for _ in 0..100 {
            g.push(false, None);
        }
        assert!(g == held);
        g.push(true, Some(0.5));
        assert!(g != held);
        let mut bm = Bitmap::blank();
        g.paint(&mut bm);
        assert!((0..W).any(|x| bm.get(x, 40)));
    }
    #[test]
    fn track_metadata_and_time_have_honest_missing_values() {
        let status = [
            ("songid".into(), "3".into()),
            ("state".into(), "pause".into()),
            ("elapsed".into(), "46.8".into()),
            ("duration".into(), "184".into()),
        ];
        let song = [
            ("Id".into(), "3".into()),
            ("file".into(), "test/a.opus".into()),
            ("Artist".into(), "Artist".into()),
            ("Title".into(), "Title".into()),
        ];
        let t = Track::metadata(&status, &song).unwrap();
        assert_eq!(t.identity(), "Artist - Title");
        assert!(t.paused && !t.playing);
        assert_eq!(time(t.elapsed), "0:46");
        assert_eq!(time(t.elapsed.zip(t.duration).map(|(p, d)| d - p)), "2:17");
        assert_eq!(time(Some(f64::NAN)), "--:--");
        assert_eq!(time(Some(3601.)), "1:00:01");
        assert!(Track::metadata(&status, &[]).is_err());
    }
}

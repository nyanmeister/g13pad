# MPD playback display

In the editor, click the screen, choose **Music (MPD): what is playing** under **Shows**, and Save/Use
the profile. Existing MPD profiles use the same `# mpd on` flag and migrate
without edits. The fixed 160×43 screen follows MPD even when Cantata is closed:

- **The song**, and below it **the artist**, case preserved, each on a row of its own in
  the driver's 5x8 pixel font. A row too long for the panel shows whole words and turns a
  page every four seconds, standing still between; the two rows turn independently of
  each other's length. Without a title tag the song is the file name without its ending;
  without an artist tag the row says Unknown artist. A stream shows its title over the
  station's name, or the station (failing that, the host) over Stream; many stations send
  "artist - song" as the title, which is shown as sent.
- **Elapsed time, plays and negative remaining time**, such as `0:46  23 PLAYS  -2:18`,
  over a progress bar. The pause sign stands left of the plays and moves nothing. Zero
  says `0 PLAYS`; unavailable history says `-- PLAYS`. A count that would touch a clock is
  shortened (`1.2M PLAYS`), and left out if that does not fit either, as with four-digit
  counts beside hour-long clocks. An unknown length says `--:--`.
- **MPD-only audio level history**, sampled at 25 Hz across about 6.4 seconds.
  The amplitude histogram uses the microphone graph's -60 to 0 dBFS scale; it is
  a peak history, not a frequency spectrum. It freezes when paused/stopped.

The collector stays alive after first selecting MPD. Playing music continues
filling the graph while another profile is visible; returning restores it. The
editor temporarily owns LCD writes without stopping collection. Brief connection
failures retain the ring; confirmed Unix peer PID changes clear it. Restarting the
watcher starts a fresh graph. Playback metadata is cleared on disconnect. TCP
connections lack reliable peer process identity, so reconnects retain the ring.

History comes from the independent [g13music SQLite service](mpd-music.md), through
its bounded readonly `track` snapshot, only when URI and MPD endpoint both match.
The default qualifying rule is half the track or four minutes of actual listening,
whichever comes first; pauses and seek jumps do not contribute. Imported MPD
playcount stickers are retained as a baseline. A missing companion does not
prevent playback display, but its counts are unknown. MPD `stats.playtime` is a
separate daemon counter and is not used as a per-track play count.

The audio backend uses libpulse, including PipeWire-Pulse, to monitor exactly one
identified MPD playback stream. Unix socket peer PID is checked against stream or
owner-client properties when available. Ambiguous streams, remote MPD, unsupported
outputs or missing audio service produce gaps; there is no mic/desktop-mix fallback.
Native local PipeWire and Pulse outputs are supported without an MPD configuration
change. No PCM, media paths or audio recordings are stored by the display.

How the rows are set, and the one-row look with the last-played date, are in
[the music screen's config file](mpd-music.md#the-screens-config-file).

The pixel font covers Windows-1252: ASCII, Western European accents and typographic
punctuation. A row with any other character is set whole by `g13map-editor --lcd-row`, a
bounded headless font helper that runs once per changed text, needs no display or GUI
session, and uses an installed font that has the script (tested with WenQuanYi for
Japanese). Dense kanji fill in at ten rows. A character no installed font has is drawn as
`?`, never as an empty box, and named in the watcher's journal
(`LCD title: no installed font has U+E123, shown as ?`). If the helper is missing or
fails, the pixel font sets the row, with `?` for what it lacks. The helper's transient
font atlas exits after rasterization; the watcher keeps only a small packed strip.

```sh
g13map profile mpd music on
g13map mpd preview /tmp/mpd.lpbm
g13music track
g13map mpd status
```

`mpd status` still prints daemon uptime, daemon listening time, library counts and
update age. Daemon listening time resets when MPD restarts. `mpd preview` writes a
960-byte now-playing LCD frame with roughly one second of newly collected audio.

The default endpoint is TCP `127.0.0.1:6600`. `MPD_HOST`/`MPD_PORT` can select a
numeric IPv4/IPv6 address or absolute Unix socket; `localhost` maps to loopback.
Other DNS names are unsupported to bound shutdown delays. libmpdclient handles
`password@address` authentication; no credentials enter profiles or snapshots.
The watcher and companion must inherit the same endpoint (service environments
can differ from your shell). No alternate-server fallback occurs.

Display ownership remains in `src/mpd/playback.rs`; native protocol transport is
in `src/mpd.rs`, the stream monitor in `src/audio/pulse.rs`, the rows and the Unicode
helper handoff in `src/mpd/playback/title.rs`, and the pixel font in `small.rs` beside it. Listening/queue policy and SQLite remain
in `crates/g13pad-music`; the hardware driver has no history or audio policy.
This split allows later extraction of individual integrations.

Validation includes private real MPD/null audio, bounded API snapshots, native
permission/timeout/editor/profile tests, grammar/date/graph unit tests, five
visually reviewed screens including Japanese, and a private MPD playing into a
silent virtual sink alongside a much louder non-MPD stream. Native peak selection
and fake-FIFO pause/profile graph persistence were verified without changing the
real music queue. `tools/check-mpd.sh` and `tools/check-music.sh` cover the automated
native boundaries; opt-in peak and visual tests are ignored in ordinary CI because
they require an audio server or produce review artifacts.

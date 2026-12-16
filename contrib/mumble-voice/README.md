# Mumble voice activity

Verified against Mumble 1.5.939 on Linux. Read-only plugin API 1.0: no PCM,
recordings, account tokens or server changes. Later compatible versions are attempted.

Build/install with Mumble closed:

```sh
./install.sh --enable
```

Requires CMake, nlohmann-json headers, a C++17 compiler and development files for **the same Qt major
as Mumble** (default Qt5). `--qt-major 6` selects Qt6. The plugin lives in
`$XDG_DATA_HOME/Mumble/Mumble/Plugins` (default `~/.local/share/Mumble/Mumble/Plugins`).
Without `--enable`, enable **G13 voice activity** in Mumble's Plugins settings.
`--enable` edits only this plugin's settings (current JSON or legacy INI); close Mumble first
so it cannot overwrite that change when exiting. The current default is
`$XDG_CONFIG_HOME/Mumble/Mumble/mumble_settings.json`.

Custom setups: `--plugin-dir DIR`, `--build-dir DIR`, `--config FILE`,
`--qt-major 5|6`. Mumble's `--config FILE` also changes its plugin search directory
to `Plugins` beside that file; pass that directory to the installer. Installers
test the compiled plugin before replacing it. `--uninstall` removes only this
plugin file; restart Mumble if running. Existing G13 profiles remain intact.

In the G13 editor select **Mumble** under **Voice applications**, or:

```sh
g13map profile mumble PROFILE on
g13map mumble status
```

Backlight: **red** system microphone muted or Mumble self-muted/deafened, **green** unmuted, **blue** actually
transmitting. It follows Mumble's Voice Activity gate, PTT, continuous speech,
whispers and shouts. Other people's speech never lights your transmit indicator.
Mumble's API reports self-mute/deafen; it does not expose server mute/suppression
through these getters. Green means system and Mumble unmuted, not server permission to talk.
Blue follows Mumble's final local talking state after those restrictions.

The LCD has one state label and a 6.4-second microphone level histogram. Current
level is at the upper-right, in dBFS (fixed −60 to 0 range). **MUTED (SYSTEM)**,
**MUTED (MUMBLE)** and **MUTED (BOTH)** distinguish the independent mute signals.
SYSTEM includes the source's mute and an OS mute of Mumble's recording stream.
The watcher identifies the actual PulseAudio/PipeWire-Pulse recording source by
the plugin writer's PID, including source moves while Mumble stays open. It
never substitutes the desktop default. Levels are server-generated input peaks,
before Mumble's filtering and voice gate; they can move while Mumble itself is
muted. They never determine the blue transmission indicator. No PCM is retained.

Changing source/client clears the histogram; collection continues while the G13
editor owns the display. A missing or ambiguous capture stream leaves levels
unknown (`--DB`, gaps) and cannot erase a known Mumble mute. An unmuted client
whose system mic state cannot be read shows **MIC UNAVAILABLE** in amber. Native
ALSA/JACK capture is not observed by this PulseAudio collector; Mumble's own
transmission/mute signal remains available. The system mute flag must be exposed
by the audio server; a physical switch that provides no software mute state
cannot be distinguished from a silent input.

An amber labelled state means disconnected or unavailable, including a disabled
plugin or a crashed client; it does not claim the mic is muted. Generic **Voice**
retains system microphone mute, level history and volume controls. **Discord**
is a separately saved placeholder and explicitly says **NOT CONFIGURED**.

The plugin writes an atomic `mumble-PID.state` snapshot under
`$XDG_RUNTIME_DIR/g13map/voice` on changes and every 500 ms. The G13 reader expires
it after two seconds using the same monotonic boot clock; a graceful shutdown
removes it. `G13MAP_VOICE_DIR` overrides the directory in **both** processes.
Multiple clients: transmitting wins, then a connected client, then the freshest
timestamp. A disconnected second client cannot hide an active first one.
The reader caps enumeration at 128 entries and rejects symlinks, nonregular,
oversized, future, malformed and expired records. No stream falls back to the
system microphone as a proxy for Mumble transmission.

Feed grammar: `mumble 1 MONOTONIC_MS STATE`, where STATE is `disconnected`,
`unavailable`, `muted`, `unmuted` or `transmitting`. Plugin startup while speech is
already in progress can show unmuted until Mumble emits the next talking-state
change: the public API has no getter for current talking state.

Standalone checks:

```sh
cmake -S . -B /tmp/g13pad-mumble-build -DCMAKE_BUILD_TYPE=Release
cmake --build /tmp/g13pad-mumble-build
ctest --test-dir /tmp/g13pad-mumble-build --output-on-failure
```

The actual shared library is loaded against a fake public API table; it tests
local/remote users, connections, passive/speech/whisper/shout/muted-talking,
mute/deafen priority without a talking callback, reconnection and shutdown.
Rust checks cover feed validation, crash expiry, selection and exact RGB values.
The opt-in Rust test `capture_source_mute_levels_moves_and_ambiguity` exercises
actual private null sources, a known −18 dBFS tone, source mute, moves, worker
history reset during editor ownership, missing processes and ambiguous streams.
Use the private Mumble/null-audio fixture with `PULSE_SERVER` under
`unix:/tmp/g13-mumble-...` and `G13_CAPTURE_TEST_PID`; it deliberately refuses the
desktop audio server. The related `peak_stream_keeps_device_queries_responsive`
test runs 40 seconds against that private server.
Full CMake builds can include the optional plugin with `-DG13PAD_BUILD_MUMBLE=ON`.
The main package ships this source/installer even when that option is off.

Vendored `vendor/MumblePlugin.h` is unmodified from
[Mumble v1.5.939](https://github.com/mumble-voip/mumble/blob/v1.5.939/plugins/MumblePlugin.h),
under its included BSD license. The voice plugin and installer are GPL-3.0-or-later.

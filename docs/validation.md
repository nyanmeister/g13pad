# Validation record

## 0.3.17 — the editor lit by the pad; the agent screen follows the session you drive; song and artist rows — 2026-12-24

- Two branches, built and tested together for the first time in this release: the editor's
  theme and the agent and music screens. Nothing broke in the combination. Rust workspace:
  340 passed, 25 ignored; ctest 57/57 with every feature set the package builds;
  `check-agent-hooks.sh` and `check-board-gui.sh` pass; format and ShellCheck clean, Clippy
  with warnings and no errors.
- The Rust library suite and ctest were also run as a machine without this one's fonts,
  configuration or installed g13pad would run them, with DejaVu as the only fonts. That found
  a bug in the music screen: without Roboto Mono, a title that needs the font helper came out
  as question marks from end to end. egui's `has_glyph` answers no for every character of the
  font that supplies its replacement box; the helper now asks the fonts themselves.
- Of the 25 ignored tests, four cover code this release changes and were run, all passing: the
  three mutation fuzzers of the main crate (parsers, animation records, image and text
  rasteriser) and the now-playing frame export. The other 21 read live game memory, a live
  audio server or the Dolphin log, export frames of screens that did not change, or measure
  speed; not run.
- Editor: one look, black, lit by the active profile's backlight through the `glass` table.
  Every view was looked at from 760x700 to 2400x1400 on a private display, with six
  backlights and with the light off. Measured there it costs 0.1 points of one core more
  than 0.3.16 while idle, and nothing in it animates. A new test measures that no view runs
  under the right-hand pane, and fails with the old picture, text and OBS views.
- Agent screen: a recorded Claude Code 2.1.356 session is replayed through the feeder as a
  test. A question stays QUESTION when the permission notice follows it; a subagent's tools
  and a Codex thread that Claude Code opened no longer paint the screen; background shells
  are counted and leave the count when they exit. Failed tools and interrupted turns were
  seen in a live session; the `StopFailure` entry rests on Claude Code's documentation.
  Upgrading does not add the three new hook entries: see
  [the agent screen's guide](agent-display.md#claude-code).
- Music screen: song and artist on rows of their own, plays between the clocks. The previous
  layout is kept behind two lines in the `mpd` config file. Checked with a real watcher over
  a private MPD and by looking at the exported frames.
- Not verified before the package: how the yellow QUESTION and the two music rows read on
  the glass, the editor on a real desktop, on Wayland or at a display scale other than 1,
  and the shell and agent counts over a normal day of sessions.
- Releases 0.3.11 to 0.3.16 have no entry in this file.

## 0.3.10 — panel applet: the profile name alone, and a switch to hide it — 2026-10-27

- Package built from the committed tree (`d33ad37`) under `/tmp/g13-package-0.3.10`
  against the warm `build/rust` cache; ctest 55/55. Installed over 0.3.9 with `pacman -U`
  through sudo-gui; `g13map-watch.service` restarted onto `/usr/bin/g13map` 0.3.10
  (running executable checked through `/proc`); driver, analog and music services kept
  running. `g13map` and `g13map-editor` both answer 0.3.10. The 0.3.9 package is kept
  under `/tmp/g13-package-0.3.9` for rollback. `/usr/share/g13pad/drg-health/` now ships.
- Applet text: beside the mark (LXQt, XFCE) the active profile's name alone, nothing for
  `default`, a cross when the driver is away; `G13` kept where there is no mark (Waybar,
  plain text). `g13map panel name on|off` and the editor's Window rules checkbox write
  `~/.config/g13map/panel`. Checked by a hand-derived ten-row table test, a settings
  round trip, the CLI contract script (`panel name off` empties the LXQt/XFCE text and
  Waybar falls back to `G13`), the editor's test suite, and on this host after the
  install: `g13map panel lxqt` decodes to the active profile's name. The LXQt panel's own
  repaint happens on its 30 s poll; the owner was asked to look.
- Not rerun: the 17 ignored boundary tests of the library suite; nothing in their areas
  changed.

## 0.3.9 — agent screen: context ring, SubagentStart count, focus key — 2026-10-27

- Package built from the committed tree (`bef4efc`) under `/tmp/g13-package-0.3.9` against
  the warm `build/rust` cache; ctest 55/55 (220 s). Installed over 0.3.8 with `pacman -U`
  through sudo-gui; the install hook reloaded udev. `g13map-watch.service` returned from
  the development drop-in to `/usr/bin/g13map` 0.3.9 (running executable checked through
  `/proc`); the driver and analog system services stayed up (their code is unchanged).
  No 0.3.8 package is in the pacman cache (it was installed from `/tmp`), so rollback is a
  rebuild from `3ca4ef6`.
- Context ring: the feed word `context N`, set by `g13map agent feed status` from the
  status line's JSON (`context_window.used_percentage`), drawn as a ring clockwise round
  the pulse with a lit disc rising inside it and the heart dark where covered (option C of
  the 2026-10-27 sheet in `G13 Review/mockup-20261027`, chosen by the owner over ring-only
  and a draining heart). Checked by a hand-derived geometry test that fails on a reversed
  ring (mutant run), by the hook contract script (status sets the word once per change and
  never creates a feed), on the dev watcher with a fed 31 % (owner asked to look), and
  live after the install: the real status line hop replaced the fed figure with the
  session's own 35 % within a minute, with no manual call.
- Agent count: now from `SubagentStart`/`SubagentStop` for Claude Code too (an `Agent`
  call no longer counts until it starts); `g13map agent hooks` prints the new hook and this
  host's settings carry it. Moved to the lower right. The contract script covers the Claude
  path; its own exit-1 from a second kill of the fake TUI is fixed.
- Focus key: `g13map agent focus [next]` over i3 `[id=N] focus` or EWMH
  `_NET_ACTIVE_WINDOW`; selection is unit-tested by hand-derived cases (longest-pending
  human ask first; `next` cycles by window id). Confirmed by the owner on the pad at 02:02: the window opened at once.
- Not in this package: `contrib/drg-health/install.sh` (added the same day for the Wine
  HOME change) is not installed under `/usr/share/g13pad` yet; the CMake list gains it for
  the next package. Not rerun: the 17 ignored boundary tests of the library suite; nothing
  in their areas changed.

## 0.3.8 — agent screen follows the focused Codex terminal; resting pulse — 2026-10-20

- Package built from the committed tree under `/tmp/g13-package-0.3.8` against the warm
  `build/rust` cache; ctest 55/55. Installed over 0.3.7 with `pacman -U`; the install hook
  reloaded udev and retagged the pad. `g13map-watch.service` returned from the development
  drop-in to `/usr/bin/g13map` 0.3.8 (running executable checked through `/proc`); the
  driver, analog and music services were left running (their code is unchanged in 0.3.8)
  and report 0.3.8 only from their files until their next start.
- Cause of the focus complaint: Codex hooks run in the shared app-server, whose `WINDOWID`
  was a terminal closed days earlier, so Codex feeds were keyed to a dead window. The feeder
  now keys a session to the `codex` TUI whose cwd matches the hook's cwd. Checked by the
  hook contract script with a real process named `codex`, by a private-runtime call that
  resolved the real TUI's window, and on the pad by the owner: it switches agents on focus.
- Pulse: 60 a minute as a lub-dub, each contraction seven 20 ms frames (the owner asked for
  a longer hold after a five-frame first cut); `agent::render` tests cover the shape.
- Not rerun for this release: the 17 ignored boundary tests of the library suite (live RAM,
  Dolphin log, audio server, fuzzers); nothing in their areas changed.

## 0.3.7 — EVERSPACE ship display and configurable installer — 2026-10-18

- Separate Ship feed/display: hull/shields and a circular energy gauge with an
  inverse bolt. Selected hourglass mockup reproduced pixel for pixel in the final
  sample. `FIX +N%`, shield recharge-start countdown, and combined energy percent
  with conditional drain/recovery time. Lowercase seconds; steady critical red,
  no heartbeat/blink. Inspected no-shield, ready, depleted, wide and long values.
- Original native EVERSPACE 1.3.5.36555, Steam build4246486. Initial live hull/energy
  matched the HUD; no-shield ship correctly distinguished from a depleted shield.
  Normal Steam parent wrapper produced current hull/energy/repair/time readings
  with zero effective/permitted capabilities; watcher switched automatically to
  the game profile. The installed observer used about6.7MiB RSS and0.2% cumulative
  CPU in a short live sample; this is an observation, not a performance guarantee.
  The owner confirmed the combined drain/recovery readout behaves correctly in
  live play. Shielded play and spending repair supplies remain outside this evidence.
- Workspace library checks: root240 +core3 +music1 passed, **19 ignored**; native
  reader8 passed. Ship7 passed, its explicitly ignored frame exporter separately
  run and inspected. The actual private-FIFO worker held critical red across a
  full two-second blink cycle, then restored the resting colour. Unrelated ignored
  live emulator/audio/fuzz tests were not run. Clippy clean with the pre-existing
  `large_enum_variant` allowance; formatting and ShellCheck clean.
- Fresh structured randomized feed/ratio/ELF cases supplement hand-counted native
  values. Private copied-source mutations changing cooldown max to min, dropping
  duplicate-field rejection and removing bolt inversion failed their matching
  tests. Production source was never mutated. Full-suite sandbox loopback failures
  were rerun with host loopback access and passed.
- Actual installer executed under private default Steam HOME and custom paths
  with spaces, profile/config/feed overrides, unrelated binding/rule preservation,
  repeated-install backups and rejected prerequisites. Generated wrapper executed
  literal metacharacter arguments and preserved child exit23, wrote its custom
  feed, and answered `--version`/`--help`. That last check caught and fixed a wrapper
  option-forwarding bug. Recipient setup requires no desktop manager, root or mod.
- Reader, CLI and editor report0.3.7; reader installed per-user and development
  watcher refreshed on the development host. At initial integration validation,
  the system package remained0.3.5, before the separate0.3.7 release installation.
- Analog input follow-up: user confirmed the **G13 Analog** Steam template works
  in EVERSPACE. Previously the healthy adapter produced full-range X/Y but Steam
  loaded Empty Bindings and logged `xinput: false`. After enabling Steam Input
  and applying G13 Analog, Steam saved that device-specific layout and logged
  `xinput: true`, reloading it on focus. No driver/service change. The user also
  confirmed clearing duplicate Hover-Y leaves the intended thrust/strafe movement.
- Mixed mouse/analog follow-up: native input tracing captured repeated gamepad
  mode transitions during recentering. The optional one-byte native-game patch
  disables automatic entry into that mode, separately from read-only telemetry.
  With Touchpad OFF, the user confirmed analog movement, off-center mouse aiming,
  menus, desktop pointer and return to flight all work. The patched trace stayed
  in mouse mode. Touchpad ON had initially helped but then caused cursor loss;
  centered-crosshair and gamepad aiming-axis unbindings alone did not help.
  `mixed-input.sh` apply/restore round-tripped a private original copy byte for
  byte, including repeated operations and custom paths with spaces. Unknown game
  hashes and damaged backups were rejected without altering the game copy.
  Default Steam/XDG paths also passed. A deliberately wrong-offset private script
  failed staged-hash verification before replacement. The live in-use test caught
  a `fuser -- FILE` incompatibility; corrected to an absolute-path invocation and
  verified rejection of the running game, then exact round-trip of an inactive
  copy. ShellCheck, Bash syntax and dependency-free `--version` passed.
  No unrelated Rust suite was rerun for
  this standalone script/docs change. Exact scope and rollback are in the
  [integration setup](../contrib/everspace-health/README.md#mouse-aiming-with-the-analog-stick).

## 0.3.6 — ULTRAKILL combat accuracy, style pace and deaths — 2026-10-18

- Selected from real-renderer mockups: accuracy, average style points per minute
  and deaths, with small health, rank and level time. The implemented frame is
  checked against that composition. Combat is a separate display/feed; attribution
  belongs to the game observer, which shares one fired-attack root across pellets,
  ricochets and explosions. Coin throws are neutral; enemy damage credits a root
  once. Level changes reset counters; checkpoint retries retain accuracy/deaths.
- Live Steam build 22957324 under Proton loaded plugin 0.2.0 and 108 attack/carrier
  hooks without accuracy errors. The owner confirmed misses lower accuracy,
  successful coin ricochets work, and core-eject explosions and explosive
  railcannon register hits. Rocket launcher and combined core+rail nuke attribution
  are covered by fixtures, not confirmed in-game. Delayed gas propagation through
  multiple world voxels and every unusual weapon technique remain unverified.
- Ledger checks use hand-counted cases and fresh randomized causal merges. The
  real-Harmony fixture exercises spawned/delayed carriers, pellet deduplication,
  neutral utility actions, a two-root nuke, exception preservation and scene reset.
  It uses substitute Unity objects; it caught a delayed-coin regression when an
  apparently empty scheduling callback was omitted from hook selection.
- The configurable installer was exercised under a private default Steam HOME and
  custom paths with spaces, preserving unrelated config, literal Windows paths
  and profile bindings. Repeated installs and missing prerequisites were checked.
  The real loader exposed backup DLL discovery inside hidden plugin directories;
  backups now live beside that directory. A recursive scan regression rejects the
  old backup location. Duplicate-hit, spawn-attribution, parser-coherence and backup
  mutations all fail their corresponding checks.
- Default workspace library results: root 233 passed, 18 ignored; core 3 passed;
  music 1 passed. The ignored renderer mock was separately run and passed; remaining
  ignored live RAM/log/audio/export/fuzzer boundaries were not run. Five combat
  checks include randomized valid records and an actual private FIFO frame worker.
  Formatting, ShellCheck, CLI installer/profile and native agent-hook checks passed.
  Clippy passed with the existing unrelated `large_enum_variant` allowance.
- CLI and editor report 0.3.6. Live development watcher and plugin are installed;
  the system package remains 0.3.5. No package, public release or VM update claimed.

## 0.3.1–0.3.5 — coding-agent display and native Codex hooks — 2026-10-17

- The watcher reads a small per-terminal feed, selected by the focused X11 window
  or the latest live agent terminal. Claude Code and native Codex adapters retain
  only activity/state, timestamps and agent counts, not prompts or tool arguments.
  The screen uses the shared drawing kit and an independent 20 ms frame clock.
- Physical G13 checks confirmed activity scrolling with one-second end holds,
  steady yellow REMOTE CHECK, faster yellow PERMISSIONS, green READY, red DENIED
  with three blinks, and the HH:MM:SS.CC stopwatch. QUESTION was confirmed on the
  pad with a two-second blink cycle: working profile colour during the turn,
  green when the turn ends with an asynchronous question still pending.
  COMPACTING was also observed during a real compaction.
- Boundary checks caught and corrected a frame loop using the event-wait clock
  instead of the frame clock, and a profile transition holding the LCD lock while
  stopping its frame thread. Native events now preserve the turn start through
  permissions and compaction; concurrent hook updates serialize counts and writes.
- The isolated CLI check exercises silent hook output, concurrent starts,
  permission timing, terminal denial, synchronous/asynchronous question lifetimes,
  unknown events and session cleanup. Question-routing and timing tests were
  checked against deliberately broken or previous implementations and failed.
- The 0.3.5 Arch package passed all 53 CTests. Its distinct workspace library
  results were 232 passed, 17 ignored; the analog suite passed 7 with 1 ignored.
  Ignored tests cover live game RAM/logs, audio-server access, frame exports and
  mutation fuzzers; no agent test was ignored. Installed executable versions and
  the native hook CLI boundary were checked, then the working watcher was returned
  from the development override to the installed package.
- Limits: native Codex event coverage was checked with CLI 0.163.0. The adapter
  cannot detect a classifier rejection that the harness never reports; DENIED
  requires an explicit event. Native agent counts use lifecycle starts/stops;
  Claude counts use its tool events. An upgrade exposed an adapter/device-start
  race requiring a service start after the source appeared; that broader reconnect
  race is recorded as unresolved, rather than claimed fixed by this display work.

## 0.3.0 — release actions and hold on a program key; the adapter follows the cable; g13map doctor — 2026-10-14

- Asked 2026-10-14 (the morning's stray processes): the milestone is "better handling and
  a genuinely new feature". **Release actions.** The driver's pipe-out action takes a
  second space-separated group written on release (`bind G5 >RUN:G5; RELEASE:G5;`);
  `>RUN:G5;` alone stays press-only, so every existing profile, the M-key routes and the
  audio and music tokens are untouched. The `# run` line takes an optional mode word before
  the program: `pressed` (default, never written), `released`, `both` (the script reads
  `G13MAP_EDGE`, set on every start) and `hold` (started on press as the transient unit
  `g13map-hold-KEY`, stopped with SIGTERM on release; a second press while it runs is
  refused). The editor's Program pane gets a **When** row with hover detail, picked from a
  mockup sheet of four directions (private maintenance notes, mockup-20261014: C, one script told which
  edge, with D's hold as a fourth radio); the CLI takes the same word.
- **The adapter follows the cable.** Found at 04:16: `xboxdrv` at a full core with eight
  hours of CPU, fd 8 on `/dev/input/event10 (deleted)`: the pad had dropped off USB at
  21:25 the night before, g13d rebuilt its uinput device, udev repointed the symlink, and
  xboxdrv's glib callback never gives up on a dead fd (ppoll/read/ENODEV, ~9,400 loops a
  second). The source node is now tagged `systemd`, `g13-analog.service` binds to
  `dev-input-g13\x2danalog\x2dsource.device`, and the watcher's reconnect restore starts
  the adapter again when the profile wants it. `packaging/g13pad.install` re-runs the rule
  on an already plugged pad after the upgrade. Decided with the owner: Linux only, the
  systemd dependency accepted; the fold-into-g13d route stays in the controller note.
- **`g13map doctor`**: driver, pipe, source node, device unit, adapter staleness (started
  before the current symlink), profile notes, stick state, watcher, display: one line each
  with the fix beside it, exit 1 when something needs fixing. On the host before the
  upgrade it named the untagged node; the adapter line read the right pid only after a
  bug was fixed on the spot: `systemctl show` prints properties in its own order, not the
  order asked for, so `--value` alone had put the timestamp where the pid belonged.
- Checks: 194 passed, 17 ignored (`cargo test --lib`; the ignored are the live-hardware,
  audio-server and fuzzer boundaries, none of which this release touches). New: the grammar
  both ways, both bind shapes and that the halves must name the same key, the token per
  edge, `G13MAP_EDGE` in a started script's output, a held script appending `started` and
  `stopped` from its TERM trap (the test fails with SIGKILL in place of SIGTERM; tried), the
  driver proof `check_pipe_out_release` (hand-derived bytes), the doctor's staleness and
  property picking. `cargo test --lib --all-features` fails one unrelated test
  (`obs::tests::committed_asset_is_current`): the `noita` feature's dependency turns on
  serde_json's `preserve_order`, so the asset's key order differs; not this release's.
- Package 0.3.0-1: 53/53. On Arch-Virtual with the pad passed through (installed 05:12,
  driver and watcher restarted): the source node carries `TAGS=:power-switch:systemd:`,
  `dev-input-g13\x2danalog\x2dsource.device` is plugged, the adapter shows the two
  `BindsTo=`, `g13map doctor` reports every line ok. The owner on the VM's pad, profile
  `hold-test` (`G5 hold held.sh`, `G6 both edge.sh`, `G7 released edge.sh`): G5 held
  2.3 s wrote `started G5 press` and, from its TERM trap, `stopped G5`, the watcher logging
  `hold G5: ... (a unit of the session)` and `hold G5: stopped g13map-hold-G5`, no
  `g13map-hold-*` unit left; G6 wrote `press` then `release` 210 ms apart; G7 wrote only
  `release`. Evidence: the private maintenance notes (release-0.3.0-20261014, vm/).
- The cable, on the VM. A physical replug at 05:14 (the pad passed through from the
  server): `g13-analog.service` "Deactivated successfully" (no restart counter, no
  xboxdrv left), the device unit plugged again, the watcher restored the profile. On the
  VM the driver itself dies on the unplug (`Input/Output Error`) and is restarted, so that
  replug also went through the old `PartOf=` path; the new binding was then proven on its
  own at 05:15: with g13d alive (pid unchanged), `udevadm trigger --action=remove` on the
  source node alone stopped the adapter cleanly and left no xboxdrv, `--action=add`
  brought `dev-input-g13\x2danalog\x2dsource.device` back, and `g13map apply` started
  the adapter on the new node. That is the host's 2026-10-13 incident, with the pad
  staying on the driver, now ending in a clean stop (vm/replug-20261014.txt there).
- Host, the owner's desktop: 0.3.0-1 installed 05:17 with `g13.service` restarted (0.2.99's
  install had left the 0.2.99 g13d running since the 13th). With the pad still on the VM,
  `doctor` reported the missing pipe and node and the profile wanting a stick the adapter
  was not giving; the wording for "no pad" is a 0.3.1 item. The pad returned at 05:18:
  the new rule tagged the node on arrival (`TAGS=:power-switch:systemd:`), the device
  unit plugged, the adapter bound and started on the current node, the watcher restored
  `default`, `doctor` all ok (host/pad-return-and-doctor-20261014-0518.txt there).

## 0.2.99 — Noita, read from memory — 2026-10-13

- Asked 2026-10-13: a Noita integration, with the condition (mid-survey) that
  achievements keep unlocking. Any enabled mod disables them, so this is the project's
  first *Proton* memory reader: `g13map-noita %command%` in Steam wraps the game (its
  parent may read it under Yama's default scope with no capability) and reads
  `noita.exe` with necauqua's `noita-engine-reader` (MIT, a pinned git dependency,
  `lookup` feature off). The feed gets health (`hp * 25`), the lifetime death tally, the
  held wand's mana and recharge frames, and a new generic word, `deck AT NEXT ICON...`: up
  to six 16x16 icons as 64 hex digits each, four drawn in the top-middle slot (the view
  slides to keep the frame in sight), NEXT of them from AT framed as the next cast. The icons are the game's own spell sprites out of
  `data.wak`; the deck pointer is reconstructed from the shot counter by the gun script's
  draw rules, read from the same archive. Note: `docs/notes/noita.md`.
- Check: `cargo test` 190 passed, 17 ignored (one new: the mock-frame dump); the feeder's
  own 4 (the hand rule on real spell ids with the draw counts stated by hand; the pointer
  advancing per shot, wrapping at the end, resetting on recharge and on a wand change;
  the Lua parser on the script's real shape with a commented-out draw ignored; the
  one-bit threshold on four hand-placed pixels). The parser: a hand-built icon's rows,
  ten rejections (short, long, non-hex, the framed run past the end, AT past the end, no
  icons, NEXT not a number, seven icons, a ttl after the deck, no health) and the edge
  that fits (AT 1 + NEXT 1 of 2). The renderer is pinned pixel-for-pixel to the mock the owner
  picked, which was drawn by separate code before the renderer existed; changing the icon
  pitch from 18 to 17 made it fail. The frame walking (AT 2 of 4, AT 3 of 4) and the
  sliding view (AT 4 of 6) are checked at hand-worked x positions. On the glass the owner
  saw the first form's frame stay put on a two-bolt wand ("the square doesn't move
  forward"): the strip was rotated so the next card was always first; now the order is
  fixed and the frame moves. With diagnostics on (`G13MAP_NOITA_DEBUG=1`) the pointer
  then still read 0 through eleven shots: the reset test used `m_reload_frames_left`, a
  constant; it compares the recharge's end frame with the frame counter now.
  With that, the two-bolt wand's pointer alternated 0/1 with the shots and the owner
  confirmed on the glass: "Frame steps forward as expected, nice!" `cargo clippy --all-targets --features noita`: the
  pre-existing warning only.
- Live: the feeder observed the owner's running game (health 60/125 and falling, a
  swapped wand's mana 90/90 and 102/102, recharge 28 and 6 frames, the deck with one and
  two bolts) and the pad showed it through the warm watcher; "Looking good so far!" on the
  glass. Levitation seconds were verified against the HUD bar in the probe stage (30
  samples, mean error 0.019) but are not on the screen yet. Six transient wand reads
  failed with a null pointer over four minutes; the health line stands without the wand
  words for that tick.

## 0.2.98 — a program on a key — 2026-10-13

- Asked 2026-10-13: "Shell script on button press ... launch my web-browser from the pad,
  or a terminal emulator with a command that'll run inside it." A key can now start any
  program: `g13map profile run NAME KEY PROGRAM [ARGS...]`, or the key's **Program** tab in
  the editor (a line as at a shell prompt, or **Browse…**; the scripts found in
  `~/.config/g13map/scripts/` and `/usr/share/g13pad/scripts/` offered by name). Two lines
  in the profile: `bind KEY >RUN:KEY;` for the daemon, `# run KEY PROGRAM [ARGS...]` for
  the watcher, which reads the key's name off the driver's output pipe on press, looks it
  up in the active profile and starts the program through `systemd-run --user` (its own
  unit: it outlives a watcher restart and logs under its own name; a child with a reaper
  thread when there is no manager), with `G13MAP_KEY` and `G13MAP_PROFILE` set. The token
  carries the key, never the command (the pipe is group-writable). A bare name resolves
  from the two folders, then `PATH`; the program must exist and be executable when set.
  Press only. Design and the release half's shape: `docs/notes/run-bindings.md`.
- Check: `cargo test` 187 passed, 16 ignored (the boundary tests; none covers this). New
  tests: tokens and bindings; words; resolution order with the user's `sh` shadowing
  PATH's, a non-executable file and a missing path refused with the reason; a started
  script writing `$G13MAP_KEY $G13MAP_PROFILE $1` to `$2` (expected `G5 gaming hello`;
  broken once by renaming the variable, the test failed on ` gaming hello`); the CLI's
  two-line save and the drops on `bind` and `unbind`; the profile's round trip and the
  hand-counted notes for a bind without its line (1), a line without its bind (1), no
  program (1), a control character (2). `cargo clippy --all-targets`: the pre-existing
  warning only; `cargo fmt` applied to the tree (Opus's 0.2.97 files included).
  Editor: the **Program** pane opened on a run-bound key in an isolated editor on the
  private display, screenshot looked at. The installed-package press on the pad is in the
  private maintenance notes (run-bindings-20261013).
- Follow-up, same day: the public CI run for this release failed in
  `overlay_excludes_animation_and_restores_latest_request` ("unexpected LCD write" at the
  first quiet check), a test untouched since 0.2.85 that had passed five runs that day.
  Not reproduced here: eleven runs pinned to one busy core, three of them the whole suite
  with two test threads, all passed; the unchanged commit passed CI again on rerun.
  Breaking the overlay's hold on purpose gives exactly the CI signature in 0.05 s, which
  is what a 220 ms overlay window running out before the frame is sent would look like on
  a slow runner; the margin before expiry was 70 ms. Disposition: the window in the test
  is now 1000 ms (the quiet check and the sleep add up past it as before), the hold is
  still caught when broken. Hypothesis, not a proven cause; recorded so the next failure
  of this test is read against it.
## 0.2.97 — three words any feeder may send: deaths, count, foe — 2026-10-13

- Written by Claude (Opus 4.8) in a parallel session for a Ship of Harkinian reader;
  committed by Claude (Fable 5.1). The feed grammar gains `deaths N` (a tally at the right
  of the lower band, with the feeder's `time` stacked beneath it as H:MM), `count LABEL
  VALUE[/MAX]` (up to four labelled readouts from the left, a thin gauge under those with
  a max; a label is at most ten characters of letters, digits, `-`, `_` and `.`, and
  underscores show as spaces) and `foe LABEL CUR/MAX` (the lock-on override: the enemy's
  name and a wide HP bar with the numbers inverted inside it take the panel; the heart and
  the trace give way, the player's readout, bottom bar and backlight stay). The ECG trace
  yields the lower band while any of the three is present. No game is named in
  `src/meter`; the vocabulary was decided with the owner on 2026-10-13: a named word must
  recur across games and want one presentation, everything else rides `count`.
- Check: `cargo test` 181 passed, 16 ignored (the boundary tests: live RAM, the Dolphin
  log, the audio server, the fuzzers; none touches this change, which is a grammar and a
  renderer). The parser test uses hand-derived values (65% health, 3 deaths, SKULL 45/100,
  POE 7, and the rejections `SKULL x` and `SKULL 45/0`); the lower band has a frame test.
  `cargo clippy --all-targets`: the one pre-existing warning (the `Outcome` size
  difference). The reader itself (`g13map-soh`) is not in this tree yet; a prototype was
  validated against the live game and lives in the maintenance notes (soh-health-20261013).

## 0.2.96 — the four scenes leave the tree; the demo change ships — 2026-10-13

- Asked 2026-10-13: "I don't quite feel these ready to be in the repo, but the demo change
  is worth updating for." The 0.2.93 and 0.2.95 scenes (Tux and Puffy, the neon city,
  Xenia, the lava lamp) are removed from `src/art.rs` and the README's list; their source
  stays in the private maintenance notes (scenes-20261013: the patch against 0.2.92, the
  0.2.95 `art.rs`, the exported `.anim` files and the contact sheets) to come back when
  they are ready. The 0.2.94 change stays: `g13map-anim anim NAME DIR` and the
  `demo scene NAME` fallback to a kept `NAME.anim`, which is exactly how the withdrawn
  scenes are still played on the installed binary.
- Check: the scene list and the art tests are the 0.2.92 set plus nothing; the removal is
  the inverse of the saved patch, and the kept-picture format is untouched, so the
  exported files play as before.

## 0.2.95 — Tux sits — 2026-10-13

- Against the reference picture (2026-10-13: the first Tux was "too Atari-like"), Tux now
  sits as he does: an outline body nearly the floe's full height, a bright belly, eyes
  filled bright under heavy lids with 3x3 pupils that glance at Puffy while he is near
  and go wide (lids up, pupils centred) when he puffs, a filled beak wedge pointing to
  the side, and feet splayed forward in a checker fill whose dark cells erase the body
  outline beneath, so they read as a third tone against the belly. The waddle is gone;
  he blinks, taps a foot and throws his flippers up. Puffy was judged about right and
  stays.
- Check: Tux cropped and enlarged 14x from exported frames; the first pass's feet halo
  had carved the belly into a T and the pupils at the top of a lidded eye read as an M,
  both visible only at that scale. One sample frame (100) coincided with a blink inside
  the surprise and was mistaken for a drawing bug until a neighbour was looked at.

## 0.2.94 — a scene to a file, so the installed demo plays it — 2026-10-13

- Asked 2026-10-13, after 0.2.93: `g13map demo` was meant to show new animations without
  recompiling, and a scene drawn in code reached the pad only through a package build.
  `g13map-anim anim NAME DIR` now writes `DIR/NAME.anim` in the kept-picture format,
  which `g13map demo FILE` has played since 0.2.1x; a development build of `g13map-anim`
  is the only thing that needs the scene. `g13map demo scene NAME` also falls back to a
  kept `NAME.anim` when the scene is not built in, so `g13map-anim keep` from a newer
  build serves the installed binary by name.
- Check: the four 0.2.93 scenes exported from the 0.2.94 build and `xenia.anim` played
  through the installed `/usr/bin/g13map` 0.2.92 on a private FIFO
  (`tools/fakedaemon.pl`, the check-demo.sh environment): the frames the fake daemon
  received were the file's frames, in order, at the file's cadence. The pad was not
  touched; another session had the driver.

## 0.2.93 — four more scenes: Tux and Puffy, a neon city, Xenia, a lava lamp — 2026-10-13

- Asked 2026-10-13 for monochrome animations the driver work could demo: Tux with Puffy,
  a cyberpunk city with cars and no people, Xenia typing at a terminal seen from behind,
  and anything else. Four scenes in `src/art.rs`, each a pure function of the frame with
  every inner period dividing its loop: `tux-and-puffy` (250 frames at 80 ms: Puffy swims
  in, puffs up at Tux, leaves; snow lands only on the ice), `neon-city` (240 at 40 ms:
  three parallax layers at 1/4, 1/2 and 1 px a frame with repeats of 60, 120 and 240 px,
  a dotted far skyline, flickering signs in a 3x5 face, one with a dying letter chosen by
  the frame's hash so the loop still closes), `xenia` (240 at 100 ms: command lines typed
  a column a frame, output at once, a clear at the end so frame 0 is the empty prompt),
  `lava-lamp` (240 at 50 ms: five metaballs shaded by a 4x4 ordered dither fixed to the
  panel, so only moving edges change).
- Check: every frame of every scene looked at as a scaled contact sheet from
  `g13map-anim pbm` before keeping anything (Puffy's first draft was a mesh; the city's
  mid layer first hid the far one; Xenia's first chair read as a table). The existing
  scene test holds all four to the 256 KiB kept-picture budget, which forced the Tux and
  Xenia loops from 400 and 480 frames down to 250 and 240 at longer delays rather than
  raising the budget. Nothing was sent to the pad: the driver was in another session's
  hands.

## 0.2.92 — fifty frames a second — 2026-10-13

Asked 2026-10-13 ("Nice animation! Can it be made 60 FPS reasonably?"; agreed on 50,
"since its max is 100"): the meter's tick is 20 ms and the trace scrolls one column
per frame, the same 50 columns a second as before but five times as smooth. The feed
poll stays at 100 ms (`meter::POLL`), telemetry apart from presentation. Every duration
is still seconds in the tuning file; tick-counted animations (the gear turn, the tread,
the scan, the research marquee, the waiting sweep and its bar mark) count in
`TICKS_PER_100MS` units, and the alarm flash lasts five ticks (a tenth of a second)
rather than one frame.

- Oracle: the 1016 frames frozen before 0.2.91, which were ten a second, against the
  exports at the new cadence saving every fifth tick: `diff -rq` identical, all 1016.
  Two findings on the way, both fixed before the comparison passed: the demo writer
  counted its script in frames and had to sample every fifth tick like the others; and
  the gear angle at whole tenths differed from the old frames by one float ulp
  (`phase*TAU/240` versus `i*TAU/48`), enough to flip crack pixels in three cracked-gear
  frames, so the angle is computed as whole tenths exactly as before plus fine steps.
- Tests with tick counts were re-derived by hand from seconds (swell 0.25 s = 12.5 →
  13 ticks; hold 1.5 s = 75; default hold 3 s = 150; the first beat at full health on
  tick 22 as column 21 enters; one gear turn = 240) and the suite passes: 180, 15
  ignored. Clippy as CI runs it: only the pre-existing `feed.rs` warning.
- Not measured before packaging: the watcher's CPU at 50 frames a second and the look
  on the glass. Both are checked on the VM with the pad after installation and recorded
  in the review folder and the journal.

## 0.2.91 — the heartbeat, the hold and the pie as parts — 2026-10-13

Asked 2026-10-13, after a mock of a generic element palette was withdrawn (the owner:
an integration should reveal what the game does not show; the F-Zero screen is right
as it is): make the shared parts of a screen reusable without changing a pixel.
`src/meter/parts.rs` now holds `Heartbeat` (the ECG ring, beat clock, swell and
beat-now), `Hold` (the dark seconds) and `Pie` (F-Zero's dial geometry); `Meter`
owns one of each, and `alive` is a composer with two per-game hooks,
`extras_by_the_sprite` and `extras_on_the_panel`, in the previous drawing order.

- Oracle: every frame export (`G13MAP_METER_DUMP`, `_FZERO_`, `_RA_`, `_ADVENTURE_`,
  `_TRAVEL_`, `_MPD_`) from 6aecad5 was frozen first; the same exports after the change
  compared byte-identical with `diff -rq`: 1016 files, 4.1 MB. Rerun for F-Zero alone
  after the pie became a `Pie` struct: identical again.
- Full `--lib`: 180 passed, 15 ignored (the live ones; no Dolphin or audio server
  involved). Clippy as CI runs it: one warning, pre-existing since 0.2.87
  (`feed.rs` `Outcome::Live` is 1088 bytes beside `Off`); not touched here.
- Not exercised: a live heartbeat on the glass before packaging; the VM check with the
  pad follows installation and is recorded in the review folder.

## 0.2.90 — attempt newer game versions; runbooks out of AGENTS.md — 2026-10-13

Asked 2026-10-13: integrations are read-only, so a reader attempts newer game versions
and never refuses them; "verified against" is a record, not a gate. First application:
`src/ra/fzero.rs` bound to disc id `GFZE01` *and* revision 0 and rejected revision 1 by
header alone. It now binds to the six-byte id and lets the existing pointer, bounds and
physics validation decide; a moved layout shows the dashed empty gauge, as before for
unsupported physics. The project AGENTS.md (534 lines) became 74 lines of nudges; every
runbook section moved verbatim to `docs/notes/` (16 files, 601 lines with headers), each
game note stamped with the version it was verified against and the attempt-newer rule.

- `cargo test --offline --lib ra::`: 30 passed, 5 ignored (the two sample exporters, the
  live F-Zero RAM read, the live Dolphin log, the frame dump). Full `--lib`: 180 passed,
  15 ignored. The ignored live-RAM test was not run: no Dolphin session was available.
- The flipped test was watched failing: with the eight-byte gate put back, the
  `GFZE01\0\x01` case failed at the new `is_some()`; with the fix restored it passed.
  Trap on the way: after copying the fixed file back, cargo reused the previous test
  binary (same failure line) until the source was touched. Check the gate on disk and
  force the rebuild before reading a result.
- `cargo fmt --check` clean on the changed file.
- Not exercised: a real newer F-Zero GX revision (none to hand). The claim this release
  makes is only that the header no longer refuses one; whether revision 1's layout
  decodes is for the first person who has the disc, who will see either the gauge or
  the dashes.

## 0.2.74 — automatic RetroArch memory readers — 2026-10-10

The shared `g13map ra launch` owns private command pipes and selects a registered
memory recipe from detected game identity. The former BN2 launch command is an
alias. Unknown games and unloads leave the pipe idle; switches and same-ID reloads
discard in-flight samples. Direct uncompressed BN2 files have a bounded layout
recognizer so collection can begin before RA login completes. Every RAM cycle
retains its ROM/layout validation. No RetroArch patch or plugin is required.
The launch-time pipe requirement and temporary config-saving behavior are documented
in the source and [user guide](retroachievements.md).

- The workspace suite passed: 141 root tests, seven Factorio observer tests,
  seven analog tests and two core tests; 12 root tests and one analog test were
  ignored. Strict workspace/all-targets Clippy, the lean feature check and
  formatting passed.
- New fixtures exercise real owned child pipes: unknown games emit no requests,
  BN2 detection activates its reader, unload stops it, and returning to BN2
  reactivates it even after unavailable-memory replies. Epoch fixtures reject
  samples spanning a switch or same-ID reload. File recognition checks both
  supported variants, wrong signatures/sizes, directories and nonblocking FIFO
  rejection.
- An isolated stock RetroArch/mGBA run with the supported No MP Hard Mode v1.1
  file automatically activated BN2 collection through the shared launcher.
  A copied fresh-save state produced the expected Style diagnostic and a preview
  byte-identical to the previous version. No RA credentials were copied; this
  checks actual collection and decoding, with RA identity transitions covered by
  fixtures rather than a newly authenticated hardware session.
- On the development machine, the normal RetroArch desktop entry now routes
  through the shared launcher using a per-user desktop override. The system
  executable and desktop file are unchanged. Existing G13 and BN2 shortcuts stay
  compatible; unwrapped processes retain native-log achievement support.

## 0.2.73 — Health Mode architecture refactor — 2026-10-10

The development watcher runs the refactor, which separates reader
transports, game adapters, shared state and presentation clocks. This validation
applies to the development build; it does not describe a new installed package.

The owner reported successful physical G13 checks for all five reader modes:

| Reader | Confirmed games and behavior |
| --- | --- |
| `retroarch` | Works, including switching to another game and back. |
| `dolphin` | Success. |
| `cs2` | Success. |
| `log` | Doom through Zandronum. |
| `feed` | Factorio, ULTRAKILL, Terraria and all three Dwarf Fortress modes (Fortress, Adventure and Travel). |

The workspace suite passed: 138 root tests, seven Factorio observer tests, seven
analog tests and two core tests; 12 root tests and one analog test remained ignored. Strict
workspace/all-targets Clippy, the lean feature check and formatting passed. An
isolated mGBA capture using the supported Battle Network 2 No MP Hard Mode v1.1
ROM produced a preview byte-identical to 0.2.72.

These hardware reports confirm the reader paths and the explicitly reported
transitions. They do not individually establish every suggested edge case,
other feed collectors, or a measured 100 FPS display rate. Hidden Battle Network
2 Style data still uses its dedicated launcher; unwrapped RetroArch memory
support remains deferred. See [the developer architecture guide](health-architecture.md)
for the timing limits and reader boundaries.

## 0.2.55 — seasonal fortress backlight — 2026-10-09

The DFHack collector reads and validates `df.global.cur_season`. Fortress feeds
can carry spring/summer/autumn/winter; older feeds without a season remain
readable with their previous urgency colours. Normal seasonal RGB values are
spring (255, 0, 120), summer (33, 234, 0), fall (249, 28, 0), and winter
(0, 188, 163). Existing health issues do not hide them. A new urgent-event flash uses the configured alarm colour
for 300 ms, then restores the season; the six-second cooldown still applies.

- Seven fortress regressions passed, including all four colours through parsed
  feed records, invalid/duplicate seasons, round trips, exact 300 ms restoration,
  persistent-problem baselines, season changes, and alert cooldown behavior.
  Offline Lua checks, syntax, formatting, and strict release workspace/all-targets
  Clippy passed.
- An isolated watcher/driver pipe capture sent all four exact requested RGB
  commands while the synthetic fortress had an existing infection. Native DF
  53.16 / DFHack53.16-r2 read-only checks confirmed the live season is winter and
  the collector emits it. No calendar, weather, game state, or focus was changed.
- The final package from `b5ba8d4` passed all 46 checks in 173.57 seconds,
  including the full Rust suite and existing game adapters and driver proofs.
- Installed `g13pad 0.2.55-1`; actual executable versions and installed/running
  hashes match the tested package. Both services are active, the development
  override is removed, the pad is connected, and the live collector matches the
  packaged script and publishes winter. The owner confirmed season colour with
  a brief alert override as the desired behavior.

## 0.2.54 — grouped fortress display, hospitals and moods — 2026-10-09

The fortress overview uses a 9x9 dwarf icon, grouped care/infection, unique
impaired-person counts with walking/hand breakdowns, clothing/rags, and `8°C`
temperature notation. The detail line rotates health, hospital shortages,
strange-mood requirements, and freezing observations. A versioned phase counter
holds the final visible portion of each marquee before the next message.

- Six fortress regressions passed, covering v1 compatibility and bounded v2
  fields, deduplicated limb-count constraints, actual degree/icon glyph pixels,
  Unicode width, stable overview, end hold and same-text phase restart, event
  cooldowns, and preservation of edited installation files. Offline Lua checks
  passed hospital target/empty/request handling, mood quantities and completion,
  detail timing, and urgent-event baseline/persistence/improvement.
- The final package from `7a6d860` passed all 46 checks, including the full Rust
  suite, Lua collector details, driver proofs, and existing game adapters.
  Formatting passed; strict release workspace/all-targets Clippy passed before
  the final timing-only adjustment. An isolated watcher/driver capture confirmed
  both alternating messages hold their initial frames for one second and their
  final frames for at least one second before advancing.
- DF 53.16 / DFHack 53.16-r2 read-only checks matched the live 116-person
  fortress and hospital supply counters. Temporary native job/item/reference
  allocations, never linked into the world, passed zero-based collection-index,
  BAR/CLOTH unit, silk/specific-metal/bone, complete-material, and unclaimed
  workshop checks. There was no active mood in the live fortress; this establishes
  native structure handling rather than a naturally occurring live mood.
- The owner approved the pixel mockup and confirmed the compact temperature
  on the physical G13, then requested a pause at the end of each detail phase.
  No game save, unit, inventory, job, hospital target, weather, or temperature
  was changed by the collector or fixtures.
- In the live 116-person fortress, 100 read-only snapshots took 627 ms
  (6.27 ms each); routine collection runs once every two seconds.
- Installed `g13pad 0.2.54-1` on the physical desktop. Both executable versions
  and installed/running driver/watcher hashes match the tested package; the
  development watcher override was removed. The live collector matches the
  installed script, remains active, and publishes the native 116-person feed.

Hospital stock goals and fortress-wide healthcare requests do not establish
patient assignment, staffing, water access, or the cause of a blocked treatment.
Mood details show requirements not yet collected, not a guarantee about stocks
or path availability. Later DFHack versions are attempted with API errors
producing waiting data.

## 0.2.53 — DFHack fortress overview — 2026-10-09

DFHack supplies a read-only fixed overview of citizens/residents needing care,
infection and limb impairment, worn/tattered clothing, and sampled outdoor
weather/temperature. A separate bounded `fort 1` feed renders counts and a
scrolling detail line, with no player HP or heartbeat. New/worsening urgent cases
and freezing transitions can flash the full LCD for 300 ms at least six seconds apart.

- All 45 CMake/package checks passed against the final committed source, including
  the Lua severity comparison and stale alert-counter guard. Live synthetic-record
  checks passed for worsening, persistence, and improvement. Rust formatting and
  strict full-workspace, all-target Clippy passed. Five fortress regression tests cover bounded/expired
  records, preservation of edited installation files and symlinks, death-hold
  replacement, urgency colours, stable overview/marquee bounds, and flash timing.
- Copied DF 53.16 / DFHack 53.16-r2 fortresses passed actual healthcare request,
  impaired limb, infected wound and clothing wear/deduplication checks. Cached
  scans measured approximately 2.4 ms for 66 citizens and 1.8 ms for 46 residents/citizens
  on the test machine. Sampling is bounded; this is not a large-fort benchmark.
- Private game tests passed pause heartbeat, actual world unload to title and
  loading another save without restarting the feeder, simulation-off settings,
  cold/freezing/ice observations, injected API failure/wait/recovery, idempotent
  start, and stop preserving a newer game's feed. Rendering via a fake daemon
  produced three 100 ms full-panel frames for a new infection and retained the
  cooldown across leaving/re-entering the profile. Pixel previews were inspected.
- Normal Steam launch automatically loaded the separate startup file and
  selected the `dwarfort` profile. The owner confirmed the physical reader catches;
  the live 116-person snapshot matched the read-only DFHack inspection. The test
  copy's globally named process initially blocked DFHack's launcher; after its
  verified exit, the owner confirmed normal launch works. Production save data
  was not changed by fixtures or diagnostics.
- The complete 0.2.53 package was installed on the development desktop. Actual
  installed versions and running driver/watcher hashes matched the tested package;
  both services were active and the pad connected. The temporary development
  watcher override was removed. The live DFHack collector matched the packaged
  script and continued publishing the same fortress after the service restarts.

These checks establish native Linux and the tested DFHack API. Later versions are
attempted, with API errors producing waiting data. Outdoor tile sampling is a
current observation, not a forecast or a guarantee about a particular water body.
Care requests do not establish soap, crutch, bucket, or hospital supply shortages.

## 0.2.52 — Factorio restarts, vehicles and research — 2026-10-09

Factorio mod synchronization can exec the game with the same process ID. The
observer now detects retirement of the old memory address space and reopens the
game, including after telemetry was disabled for invalid readings. Persistent
junk in the same address space still stops telemetry. Vehicle health becomes the
primary gauge, with character HP secondary and suit shields/battery remaining
personal. Riding uses three turning gears with cracks at orange health or below;
long research names marquee while their percentage stays fixed.

- All 44 package checks passed, including the reader's same-PID exec regression.
  Rust formatting and strict Clippy passed. Regenerated dependency notices match
  the committed inventory; only workspace release versions changed in Cargo.lock.
- A private native Factorio 2.1.21 scenario passed actual mod-disable and
  "Sync mods and load" restarts. The vehicle fixture matched the game's health
  values for damaged cars, a tank passenger, a rare car, a legendary spider in
  normal and remote view, and a locomotive, plus returning on foot and death.
- Rendering checks cover stable vehicle vitals, no heartbeat or false character
  death hold while riding, long-uptime animation, orange-band boundaries and
  repairs, visible cracks throughout rotation, and clipped research names with
  fixed progress. Native pixel previews were inspected.
- The owner confirmed normal Steam mod-sync recovery, switching to a different
  save with different mods, and the vehicle gauge on the physical G13. The gear
  motion was approved; wider cracks were selected after the first version was
  too subtle on the LCD. The 300 ms base-attack flash retains six-second spacing.
- The complete 0.2.52 package was installed on the development desktop. Actual
  installed versions and running driver/watcher hashes were checked; the pad was
  connected. The temporary development watcher override was removed. The live
  game kept its 0.2.50 observer, whose reader logic is unchanged; its next normal
  launch uses the packaged 0.2.52 observer.

These checks cover the native Linux x86-64 reader and the tested game version.
They do not establish Windows/Proton, ARM64 or future native-build compatibility.
New native builds are attempted with validated readings; production saves, mods
and executables were not modified by the tests.

## Development desktop 0.2.9 comparison and upgrade — 2026-10-02

At the owner's request compared installed 0.2.3 against the verified 0.2.9 package,
then updated the main machine. Private Xvfb/i3, copied actual profiles/LCD files and
simulated FIFOs kept all comparison input off the live desktop. Both editors rendered
the saved default profile/LCD/Norman labels correctly; sorted Norman layout JSON was
identical. The new outline has the full palm shape and sloping thumb controls.

Actual old CLI/editor executable: 11,728,352 bytes. New CLI 739,504 plus editor 9,197,104;
together 15.28% smaller. Whole package installed size: 13.51 to 11.77 MiB (pacman reports
a 1.74 MiB saving). Thirty disconnected polls with the same config copy had peak RSS
min/median/max 5,156/5,288/5,448 versus 3,248/3,332/3,472 KiB. Single editor RSS samples
111,772 versus 110,836 KiB do not establish a substantial GUI memory improvement.
Both editors used software rendering at their respective default sizes, not the same
window dimensions. Timing remained below 0.01-second precision.

Root authentication used the machine's sudo-gui helper before service interruption.
Fresh root/user backups and the exact previous 0.2.3 package were retained. All five
installed versions report 0.2.9; installed binaries match the tested package, and running
driver/watcher hashes match installed files. Saved profiles/LCD/preferences, measured
calibration, startup bindings, runtime mapping, panel configuration and unit enablement
were preserved. Actual installed CLI contracts/headless rendering, copied-profile editor
comparison, board sizes/hits and native LXQt icon/text actions passed on private displays.
The live panel displayed the new grey device icon/G13 cross; captured read-only.

No G13 USB/source/FIFOs are currently present on the desktop: the pad remains routed to the
server VM. Driver/watcher are active, waiting; analog is inactive until the source
returns. The old adapter had remained active after removal and was intentionally stopped
as part of the upgrade. The watcher logs repeated expected missing-FIFO LCD retries,
without a restart/crash in these checks. Runtime ownership/modes are g13:g13, 0750/0660.
No hardware routing change, live key/pointer test, physical main-machine press/gameplay,
reboot/login or long soak was performed. Guest 0.2.9 hardware validation above remains
separate evidence. Root auth dialogs were the only deliberate live desktop interaction.

Results, old/new screenshots, detailed failure paths, immediate rollback and the current
checkpoint are in the private maintenance notes (desktop upgrade, 2026-10-02)
and `RESUME.txt`. The earlier 0.2.3 regression reference is now archived there.

## 0.2.9 — lean CLI, configuration and panel parity, 2026-10-02

The CLI/watcher builds without the optional editor dependency graph. `g13map edit`
execs the adjacent editor; text generation and occasional LCD error rendering delegate
to its headless modes. Help/version and saved-profile commands work without hardware
or a display. Configuration commands save files; explicit apply/use changes the device.
Applying a saved profile now clears absent fixed controls even after an offline unbind,
without reconstructing a synthetic previous profile. Invalid profiles are refused
before narrow edits. Raw key sequences and KEY_RESERVED unbind are covered.

Like-for-like source release builds reduced the combined CLI from 11,730,680 to 747,464
bytes, with a separate 9,303,016-byte editor. Together these are 14.33% smaller; the
entire GUI is not 747 KB. The final Arch package uses different packaging/strip flags:
CLI 739,504, editor 9,197,104, helper 402,008, driver 231,392, converter 14,416 bytes.
Thirty disconnected LXQt status subprocesses had median peak RSS 5,200 → 3,332 KiB.
Wall times were below the timer's 0.01-second resolution, so no latency claim is made.

A fresh editor-free production build (driver/converter/CLI/helper, tests off, two jobs,
offline with an already populated registry) took 21.82 seconds, peak RSS 369,612 KiB,
and a 22,360,137-byte Rust target cache. Full GUI builds still need GUI libraries;
one release-profile rebuild took about 4m10 and was not a controlled cold comparison.
Existing mixed caches were retained. The earlier multi-GB observation described build
artifacts, not tracked source. These results support component separation; they do not
compare an equivalent full C implementation.

Source and the Git-free package passed all 14 CTest checks. Editor-free CMake passed
12/12. All 73 Rust checks, including four seeded mutation checks, passed before the
small raw-sequence/unbind follow-up; the final package exercises that follow-up's
ordinary regressions. Formatting, strict full/headless Clippy and shell lint passed.
The command/state/PBM libFuzzer targets each completed 100,000 inputs with ASan, UBSan
and LeakSanitizer enabled, outside the sandbox's unsupported ptrace environment.
These fuzzers are separate development executables, excluded from installation.
Finite inputs cannot certify absence of leaks or exercise real USB timing.

An original device icon and a retraced outline were reviewed iteratively. Private
Xvfb checks exercised normal/minimum board sizes, G2 and sloping thumb-button hits,
Norman physical bindings, German punctuation/dead keys, international capture and
live layout/group changes. Representative Cyrillic/Hebrew/dead-key screenshots were
reviewed for missing glyphs. Native LXQt and installed XFCE genmon checks passed icon
and text clicks plus connected/disconnected rendering on isolated sessions. The live
VM's existing applet displayed the new connected icon/profile without sending desktop
input. Waybar JSON/escaping and plain-text output were contract-tested; native Waybar,
GNOME and KDE applets were not tested or supplied as new tray plugins.

Package functional source is `55cd8d3`; SHA256 is
`dfda0fe9fe91e35645c578aa77df13532f509bc3b02f8de76eaae08daeceefe7`.
Installed only in Arch-Virtual: all five versions report 0.2.9, installed hashes match
the package, and running driver/watcher/xboxdrv hashes match installed files. Real
CLI apply, M-key left/right/keyboard transitions and driver restart passed. All eight
saved user files, both /etc files and the runtime mapping hash were preserved. Services
were active with NRestarts=0; source pointer floated and G13 keyboard stayed attached.
No new physical press, gameplay, login/reboot or long soak is claimed. the desktop's actual
installed CLI remains 0.2.3. The old jstest viewer exited during restarts; it was left
closed to avoid focusing a new window over the user's active VM applications.

The isolated XFCE fixture needed the guest's `xorg-server-xvfb` test package. No live
input, desktop configuration, host USB policy or the desktop installation was changed.
Prior guest 0.2.8 package/configuration backups and measured evidence, failure paths,
screenshots and selective rollback are documented in
the private maintenance notes (`lean-20261002`).

## 0.2.7 — build separation and VM deployment, 2026-10-02

The Rust workspace separates the application, standard-library mapping core and
standard-library analog helper. Normal dev/test profiles retain project line tables
and omit dependency debug information; `full-debug` is opt-in. CMake has independent
editor/adapter targets and options, selectable profiles and configurable Rust jobs.
The Arch recipe tests in the release profile to reuse compiled dependencies.

Measured offline, with two jobs and fresh caches: adapter development build 80.20s to
0.59s; editor test executable 232,499,048 to 45,279,096 bytes; comparable helper-build/
all-tests cache snapshot 1,391,738,880 to 807,989,248 bytes. Full GUI builds still need
GUI dependencies. Cargo's first workspace resolution also needs registry metadata for
the editor on a new machine; selecting the helper avoids compiling those crates.
Existing caches were retained, and later workflows add artifacts beyond the snapshot.
Full-workflow timing comparisons had concurrent work and are illustrative. See
the private maintenance notes (`simplification-20261001`).

The Git-free 0.2.7-1 package passed all 12 checks, strict workspace Clippy, formatting,
core/helper full-debug tests and isolated GUI regression checks. Explicit ignored
mutation tests also passed (56 application, eight adapter, two core tests). Package
SHA256 is `37a98b1f7d7c12e16df869199bba4478e95fe2987b395501f7c5432f3dd6b51d`, built
from functional commit `b6dbe05`; `a9ab9a6` adds only first-build index documentation.

That package was installed in Arch-Virtual, where the real pad is passed through from
the VM host. All four installed executables report 0.2.7, and running driver/watcher hashes
match installed files. The analog helper execs xboxdrv; that running binary matches its
installed file too. Watcher startup with the driver absent recovered automatically;
five subsequent driver restarts restored analog service and the saved profile, with
source pointer floating and keyboard attached. Temporary profile tests exercised
left/L3, right/R3 with swapped/inverted axes, and keyboard mode; runtime xboxdrv
arguments matched the selected mappings. The original saved analog profile was restored.

The installed editor rendered the saved profile, key labels and LCD preview; the
existing XFCE applet reported the connected profile and retained editor actions. These
checks preserved the guest pointer and restored focus. All ten saved configuration/
profile/LCD hashes and the runtime analog mapping remained unchanged.

The owner performed a fresh physical sweep and click. Non-initialization jstest events
showed both source and adapter axes reaching -32767/+32767; adapter X/Y returned to0.
Source button5/BTN_EXTRA press/release matched adapter button9/L3 (release differed by
1ms). Small source movement during clicking remained within the existing deadzone.
The source had 69 X and 67 Y changes; adapter had 38 X and 29 Y changes, with many
intermediate values. A 150-second health capture kept the driver, adapter and watcher
PIDs stable, all NRestarts0, and sampled RSS approximately7.2/9.2/6.0MiB respectively.
Transient missing-FIFO LCD diagnostics during startup/absence recovered; no unexpected
crash, panic or service failure was observed in these checks.

This is bounded VM/hardware validation, not a long-duration soak, new login, SDL/game
test, full-keyboard test or cross-distribution result. the desktop's installed0.2.3 remains
the owner's regression reference. The guest's dedicated 0.2.7 jstest viewer remains
open; rediscover joystick numbers by name after reconnects. Retained0.2.6-1 package,
configuration backup, logs, screenshots and rollback are documented in
the private maintenance notes (`deploy-20261002`).

## 0.2.6 — XFCE panel output

`g13map panel xfce` emits Generic Monitor tags for the same status/profile information
as the existing LXQt output, with themed connected/disconnected G icons and editor actions
on both icon and text. Profile names are escaped as Pango markup; the executable path is
quoted for GLib's command-line parser. Genmon extracts action tags literally, so commands
are not XML entity-encoded. An executable path containing angle brackets or line breaks
cannot be represented by this protocol and is rejected. No-argument LXQt output retains
its original format. Status polls perform local profile/FIFO reads without service calls,
GUI startup, or device writes. No new dependency or persistent process was added.

All ten release CTest checks, strict Rust formatting and Clippy pass. Rendering regressions
cover connected/disconnected/default/non-ASCII profiles, profile text containing markup
tags, and executable paths with spaces, ampersands and quotes. The actual built executable
reports 0.2.6 and produces both panel formats; a single XFCE status invocation completed
below the timer's 0.01-second precision with about 5.2 MB maximum resident memory.
The target VM has XFCE 4.20.8 and genmon 4.3.0 already installed. Its property names and
millisecond interval were checked against the official matching plugin source rather than
obsolete rc-file examples. Interactive panel verification is recorded separately below.

The Git-free 0.2.6-1 package, built from `a1b4e5a`, passed all ten package checks and was
installed only in Arch-Virtual. All four installed executables report 0.2.6; running driver
and watcher hashes match installed files. Generic Monitor plugin 7 was inserted before
the systray on the existing 24-pixel panel, preserving other plugins. It runs
`/usr/bin/g13map panel xfce` every 30000 milliseconds with label hidden and single-row
layout enabled. Writing the plugin array externally required a guest panel restart to
load the native wrapper; genmon 4.2+ settings use xfconf rather than rc files.

Guest screenshots confirmed cyan `13·analog`, then grey with a cross while the driver was
stopped, then cyan after recovery. Both icon and text clicks opened the actual editor.
The two test editors were closed and guest pointer/focus restored. All ten saved G13
configuration/profile/LCD hashes remained unchanged; driver, analog adapter and watcher
are active with adapter NRestarts=0 and source pointer floating. the desktop's desktop and
installed 0.2.3 were untouched. That applet phase tested no physical press or graphical login.
Evidence, screenshots, package checksums and selective panel/package rollback are in
the private maintenance notes (`dev-20261001`).

A subsequent user-assisted physical test on 2026-10-01 used the guest's existing joyutils
1.8.1-4 `jstest` viewer and simultaneous read-only source/adapter captures. With the left
stick/L3 map, both axes reached -32767 and +32767 at the joystick interface and produced
many intermediate values. Adapter axes 0/1 returned to zero. Source button 5 (BTN_EXTRA)
press/release arrived as adapter button 9 (BtnThumbL/L3) at matching event timestamps.
The user noted that clicking the stick tends to move it slightly; the source captured
small movements around the click while adapter axes stayed at zero with deadzone 6000.
No calibration or bindings were changed. This confirms physical analog motion and L3
through the driver/adapter/joydev path, not every pad key, SDL/game mapping, prolonged
jitter behavior or another fresh login. Logs, measured ranges and repeatable procedure:
the private maintenance notes (`dev-20261001`).

## 0.2.5 — stick zone commands during input dispatch

A bound `!stickzone add` command could invalidate the zone vector while a joystick report
was being dispatched. The new regression reproduced a heap-use-after-free under ASan on
0.2.4. Version 0.2.5 retains zone objects and the current iteration list while actions run,
copying the list only when it is changed during dispatch. Deleted zones release their held
action and are skipped; newly added zones join the next report. A stick-mode change stops
the remaining zone dispatch, preventing keys from being pressed after the mode's release.

The regression covers list growth, deleting the current/earlier/later zone, dispatch to
surviving zones, held-key deletion, new-zone activation and a command switching to absolute
mode. All ten release CTest checks and all seven ASan/UBSan checks pass; strict Rust
formatting and Clippy pass. The expanded state fuzzer, including add/delete/mode-change
actions, completed 102,090 inputs (seed 1305, maximum input length 1024) without a sanitizer
error or stranded-key invariant failure. USB transfers and input writes are mocked in
these checks. Local LeakSanitizer cannot run under the terminal sandbox's tracing
restriction, so the local instrumented run disabled leak checking. These results do not
establish a physical stick press or installed-driver behavior for this version.

The committed driver also passed all seven ASan/UBSan/LSan checks in Arch-Virtual with
leak checking enabled. The Git-free Arch package passed all ten CTest checks. An upgrade
in the VM exposed a separate existing watcher-unit race: its FIFO path condition skipped
a restart issued before g13d recreated the FIFO. Package revision 2 removes that gate;
the watcher already follows reconnects, and Restart=on-failure retries initial sends when
M-key modes are enabled. The physical test pad remains passed through to the server VM;
The development desktop's installed 0.2.3 is unchanged.

The driver-phase VM checks used the clean 0.2.5-2 package built from `27279e6`. With M-key modes and
window rules off and the analog profile active, the driver was stopped and its output FIFO
confirmed absent. The watcher started first and remained active; starting the driver then
automatically restored the analog profile and floated the source pointer. Five subsequent
driver restarts kept driver, adapter and watcher active, the G13 keyboard attached, and
the source pointer floating, with adapter NRestarts=0 each time. No manual profile apply
or pointer detach was used during those checks. All ten saved calibration/startup/profile/LCD
file hashes were preserved. Actual installed versions report 0.2.5, and running driver and
watcher hashes match their installed files. Prior 0.2.4 package and configuration backups
are retained. This tests service startup/recovery with real USB hardware; no new physical
stick or key press, new graphical-login boundary, or M-key-enabled cold start is claimed.

## 0.2.3 — login-time session discovery, libevdev key table — 2026-10-01

The first reboot on the packaged units showed both user units starting before the desktop
had exported DISPLAY, XAUTHORITY or I3SOCK to the user manager (LXQt/i3 never activate
graphical-session.target): the watcher could not find i3 (a failure logged every 5 s, window
rules dead, confirmed by the user) and the login pointer detach returned success with nothing
done (the source pointer was attached again). 0.2.3 lets the watcher find its session late and
floats the pointer at login; the driver names keys from libevdev for every enabled code, the
old subset having rejected KEY_VOLUMEUP/DOWN from a saved profile. Release and Git-free
package: 10/10 CTest, rustfmt, strict Clippy. An isolated run with no DISPLAY, no I3SOCK, no
user bus and stand-in FIFOs connected to the live i3 by its runtime-directory socket and
applied the focused window's rule. Installed on the development desktop after the fresh login; the
temporary bridge was removed by the guarded finish-login (runtime files back to 0750/0660, no
ACLs). On the driver restart the adapter unit failed once (`prepare` ran before the new FIFO
existed) and recovered on its restart two seconds later; the helper should wait for the FIFO.
The login path itself (watcher started by systemd at a real login) is verified only by the
isolated run until the next reboot.


## Reconnect pointer correction — 2026-10-01

The user confirmed that unplugging/reconnecting restored the LCD animation and analog
stick. The root service restarted and the watcher restored the default profile and
adapter. Inspection also found the newly created G13 source pointer attached to X11's
desktop pointer. The watcher had restored the profile without repeating pointer isolation.

Version 0.2.2 repeats the existing targeted `pointer:G13` detachment when a new driver FIFO
appears. It retries briefly if X11 has not discovered the pointer yet, and retains the
helper's refusal to detach ambiguous devices. It does not alter the G13 keyboard attachment.
The local release and Git-free Arch package passed all ten CTest checks; strict Rust
formatting and Clippy passed. All four installed executables report 0.2.2. With the corrected
watcher running, a deliberate SIGKILL of the root driver's main process recovered the driver
and analog adapter in seven seconds. The runtime controller mapping remained unchanged,
the running driver matched the installed executable, and the watcher automatically floated
the recreated G13 pointer while its keyboard stayed attached. No manual apply or detach was
performed during recovery. A subsequent physical reconnect again logged automatic pointer
detachment and profile restoration, with both services active afterward. The user has not
reported a separate stationary-mouse observation after the fix; X11 attachment state was
independently checked. The user deferred fresh login to the next session, so that boundary
remains unverified and the temporary session bridge stays in place.

## Development desktop migration — 2026-10-01

Version 0.2.1 changes the original-code license to GPL-3.0-or-later and updates the CS2
documentation. The installed driver, editor, converter and analog helper all report
0.2.1. The running driver and watcher were checked against their installed executables.
Both the local release and Git-free Arch package passed all ten CTest checks; package
versions, desktop metadata, sudoers and isolated service validation passed.

User-assisted hardware checks confirmed right-stick/R3, restoration of default
left-stick/L3, normal LCD appearance, and a temporary error followed by the animation.
A synchronized FIFO trace matched the rendered error payload, then showed a 4.999-second
pause before normal frame writes resumed. The user's disabled error preference was restored.
An earlier trace ended before the stimulus and cannot establish overlay delivery.

The migration preserved profiles, startup bindings and measured calibration, and replaced
the old local service overrides with packaged units. The old package's uninstall script
would delete the service account, so replacement and rollback skipped its scriptlets.
Two preflight mistakes (missing libinput CLI, unnecessary module loading after a kernel
update) exercised rollback; the previous package/services/profile were restored each time.
The corrected helper checks tools and an already-loaded uinput device before interruption.

The existing login lacks the new group in its running processes. Its temporary bridge
grants only the original two adapter service commands and access to the owned runtime
files. the site-specific migration script's `finish-login` step checks both the user manager and i3 process
groups before removing it. The live check helper and migration helper are specific to
the development desktop; they are not a general installer. Reconnect and service recovery were
subsequently checked as recorded above; actual fresh-login and cross-distribution behavior
remain unverified.

## Version 0.2.0 feature and keyboard-layout review

The current source adds per-profile controller output/click/swap/inversion, temporary
LCD error priority/restoration, and active X11 layout/group labels. The 0.1.0 archive
and package hashes below are historical and do not identify this feature release.

- Release build and all ten CTest checks passed; the Rust suite includes mapping
  save/revert/default/profile-switch behavior, invalid mapping destinations, bounded
  Unicode errors and independent-process overlay suppression/deduplication/restoration.
- Strict all-target Clippy, formatting and ShellCheck passed. The seven isolated C++
  checks passed ASan/UBSan/LeakSanitizer outside the ptrace sandbox. The driver action
  proof additionally checks all eight keyboard stick directions and release on centering.
- Explicit Rust mutation runs covered 100,000 profile/parser/FIFO cases with new mapping
  metadata, 100,000 animation cases, 5,000 image and 1,000 text/error-rendering cases.
  Adapter checks covered 100,000 mutations, 10,000 valid configurations and 20,000
  invalid extensions. All passed; these are finite runs rather than exhaustive fuzzing.
- A private Xvfb checked US, Norman, Dvorak, Colemak, French, German, Russian, Greek and
  Hebrew; punctuation, dead keys, Unicode, two effective groups, 90 repeated replacements
  and display absence passed. An independent fixture uses C XKB headers to select and
  verify groups, providing an oracle for the Rust FFI's state structure.
- The same editor stayed open across German/Russian/Greek/Hebrew replacements and group
  changes. Norman's displayed E selection and physical D capture both saved `KEY_D`.
  Screenshot review verified label refresh and Hebrew font fallback; saved bindings
  remained unchanged by layout replacement. No input reached the real desktop.
  Additional physical captures under German (ü and dead acute), Russian, Greek and
  Hebrew saved the expected Linux codes, including `KEY_LEFTBRACE` and `KEY_EQUAL`.
- Staging checked all four 0.2.0 executable versions, sudoers mode/syntax, desktop metadata
  and updated units in a private root fixture. A fresh build under `/opt/G13 Pad` also
  passed quoted service paths and all four staged versions. A Git-free 0.2.0 archive
  built as a local Arch package using its own fresh Cargo cache and passed all ten checks.
  Regenerated dependency notices were identical; Cargo.lock changed only the local version.

The tests exposed and corrected raw-code/Unicode picker filtering and missing Hebrew
glyphs. Native Wayland layout tracking, IME composition and physical hardware transitions
for the new helper remain unconfirmed by this feature validation.

Subsequent user-assisted Steam tests verified **G13 Analog** in the template picker,
its device-specific selection and reload on CS2 focus, and continuous source/Steam axes.
CS2 movement then worked after explicit movement-axis bindings; a local server with
movement quantization disabled preserved partial-to-full speed. The user chose the
digital profile afterward. Deep Rock movement and click were confirmed using its
existing Gamepad layout. See [Steam Input](steam-input.md) for the tested boundaries
and launch-recipe limits. These results used the older installed analog integration;
they do not establish physical behavior of the new helper or a package migration.

## Historical 0.1.0 consolidation checks

The implementation archive is commit `465fb02d17f4d6b89d6ddd36c1472934e2857f63`,
version 0.1.0. Checks ran on Arch Linux x86_64 (the development desktop), using cached,
locked Rust dependencies. This record concerns the consolidated package;
the existing installed editor and patched driver were retained.

## Completed checks

- Release build and all ten CTest checks passed. Rust reported 38 editor tests
  and three adapter tests passing, with three existing fuzz entrypoints ignored.
  C++ proofs cover actions, thread shutdown, manager cleanup and FIFO ownership.
- Clang AddressSanitizer, UndefinedBehaviorSanitizer and LeakSanitizer passed
  all seven driver/utility checks, including the actual driver and converter.
- Strict all-target Clippy, formatting and ShellCheck passed.
- A private Xvfb/i3 session checked text controls, persistence, Escape,
  image background and CLI behavior, without using the real desktop's input.
- DESTDIR staging checked all four executable versions, sudoers permissions
  and syntax, desktop metadata, dynamic libraries, service files, sysusers,
  udev rules and libinput quirks. Service checks used a private root fixture;
  no units were activated or accounts created.
- A Git-free source archive built all components and staged them with an
  installation prefix containing a space (`/opt/G13 Pad`). Its seven C++ checks,
  four staged version outputs and desktop metadata passed. Quoted service paths
  were verified using a private root fixture.
- The local Arch package build passed all ten checks after moving generated
  caches to a filesystem with room. The unpacked package's four version outputs,
  configuration backup entries, sudoers file and desktop entry were checked.
  Its source archive has SHA-256
  `9c7d7b362fe39028a6c76b4d1552a019e86b0d19e820192ad206b02db645646c`;
  the package has SHA-256
  `3d8fa783cab6a2414f3634f8ca2508d70408a89c375a9e036e566a5748493c46`.
  makepkg warned about a source-directory reference retained in the Rust binary;
  reproducible binary output was not established.

## Build lessons

Give each source checkout its own Cargo target directory. Reusing a target
directory across independent copies of the same local package produced an
incorrectly fresh editor binary in this investigation. Clearing that package's
artifacts in the new checkout's own cache fixed it. Checking actual `--version`
output caught the discrepancy; successful compilation alone was insufficient.

Rust release and test profiles can occupy several gigabytes. During package
validation the main filesystem filled and the compiler stopped with an
incomplete LLVM error log. Generated caches were moved to the separate `/tmp`
filesystem, preserving their configured paths with symlinks, before retrying.
The incomplete log does not establish the exact compiler failure cause.
For another machine, choose a build filesystem with sufficient capacity and
pass `-DG13PAD_CARGO_TARGET_DIR=/path/to/private/cache` if necessary. Files in
`/tmp` are disposable; remove stale build-cache symlinks after a reboot.

## Historical 0.1.0 limits

These describe the initial consolidation check; the later migration and hardware checks
at the top of this record supersede its installation and reconnect status.

This is host validation, not a clean Arch chroot or cross-distribution result.
Mocks and private GUI tests do not establish physical reconnect, fresh-login,
gameplay or LCD behavior for the new package. The working installation's earlier
hardware confirmations belong to its historical runbooks. Public hosting and
installation of this package were outside this consolidation step.

## Follow-up lint and fuzz review — 2026-09-30

The consolidated working source passed Rust formatting and strict all-target Clippy,
ShellCheck for current build/tools/package scripts, Perl fixture syntax, and strict
C++ warnings for the converter and its harness. Clang static analysis checked the
converter and driver device, manager, hotplug and LCD boundaries.

Static analysis found stale `errno` use when an opened FIFO failed its identity check.
The FIFO was refused, but its reported error could come from an unrelated successful
operation. A new injected identity-mismatch regression failed before the fix; the
corrected code reports `EACCES`, preserves actual syscall errors, closes the descriptor
and retains the original FIFO. Both injected identity and syscall failures now pass.

All ten release CTest checks passed after this correction. All seven C++ checks also
passed AddressSanitizer, UndefinedBehaviorSanitizer and LeakSanitizer.
The report-thread and manager lifecycle proofs passed ThreadSanitizer as well.
Mutation checks explicitly included the normally ignored entrypoints:

- Rust: 100,000 profile/mode/focus/LCD/text-option/FIFO-framing mutations;
  100,000 animation record/timing cases; 5,000 image-rendering and 1,000 text cases.
- Adapter: 100,000 numeric configuration mutations, 10,000 generated valid
  configurations and 20,000 duplicate/unknown-setting extensions that must fail.
- Clang libFuzzer: 100,000 driver command cases, 100,000 key/stick/profile state
  sequences and 100,000 raw PBM cases, with ASan/UBSan/LeakSanitizer enabled.
  State sequences assert that release/mode exit leaves no emitted key held;
  the converter checks output pixels and padding against independent decoding.

No fuzz crash, sanitizer error or leak was reported in these runs. All 41 editor and
four adapter test entrypoints passed with no ignored tests in the explicit fuzz run.
The optional CMake fuzz targets and invocation examples are in CONTRIBUTING.md.
Runtime FIFO checks use private files, USB/input are mocked, and converter I/O stays
in memory; the live installation was not replaced or exercised by these tests.

These finite seeded runs cover the listed boundaries; they are not a proof of freedom
from defects. The earlier package/source archive hashes above describe the initial
consolidation, before this FIFO diagnostic fix and added fuzz targets.
## 0.2.8 — shared profile transitions and VM USB reconnect

CLI startup, editor apply/revert/switch and watcher switching use one application plan.
The plan retains the desired profile, prior live profile and driver baseline separately;
it adds explicit unbinds only while constructing commands. Adapter transitions finish
before TOP ownership is decided, M-key routes override profile actions last, and active
profile commits and LCD playback remain with their callers. Login preserves profile LEDs
until the watcher selects a sum; the editor uses sum zero and the watcher its current sum.
FIFO commands are not a transaction and the executor does not promise rollback of a
partially sent profile. The adapter's existing mapping/service rollback remains intact.

Regression fixtures cover startup routing/stick preference, unsaved-editor revert,
baseline and previous-profile unbinds, TOP ownership, watcher switches and failure before
committing the active profile. Optional host USB policy fixtures cover stale/current/
absent attachments, a stopped VM, wrong device, failed detach and invalid kernel name.
On 2026-10-02 the host rule passed a user-assisted physical replug: live USB address
4:4 became 4:5 and the rule detached/reattached the G13 automatically. Guest 0.2.7
driver, adapter and watcher recovered; the watcher restored the saved analog profile
and floated the source pointer. Saved configuration hashes stayed unchanged.
This establishes reconnect policy on the running VM; absent-pad VM startup was not
exercised by restarting the guest. Installed 0.2.8 integration is recorded separately.

The committed 0.2.8 source/package passed all 12 CMake/package checks, 66 ordinary Rust
tests plus four explicit seeded checks, formatting and strict all-target workspace Clippy.
A private Xvfb fixture verified Norman selection/capture/save, German punctuation/dead
keys, Cyrillic/Greek/Hebrew captures and live layout/group changes; representative rendered
glyphs were visually reviewed. No real desktop input was generated.

Arch-Virtual installed 0.2.8-1 from functional commit `1c84576`. All four installed versions
were checked. The real VM fixture exercised CLI apply and watcher M1 → right/R3 with
swapped/inverted axes, MR → left/L3, M2 → keyboard, MR → left and one driver restart.
The watcher restored its profile, reopened the output FIFO, and kept the source pointer
floating with keyboard attached. Original analog profile, all ten saved/runtime hashes,
and calibration were restored. Running driver/watcher hashes match the package; the
adapter executes the installed xboxdrv. The XFCE applet returned the original profile.
`tools/check-vm-application.sh` documents/repeats the bounded integration fixture.
No new physical all-key/gameplay test, cold VM boot or extended soak is claimed.

## 0.2.30 — neutral controller axes at startup and mode changes

The plain G13 input device now advertises centered axes before creation. Switching
from analog output to keyboard or calibration modes centers both axes immediately,
with a synchronization event; entering analog mode publishes the latest sampled
position without waiting for another USB report. Keyboard direction bindings remain
independent of the neutral controller axes.

Native regression checks cover initialization before device discovery, all inactive
modes, key emission, and restoring the sampled position. Driver action and manager
checks also passed with address, undefined-behavior and leak sanitizers.

## 0.2.31 — Source engine health feed

`contrib/source-health/g15.cpp` is the Logitech LCD module the Source 2013 client loads
with `-g15`; it writes the health meter's feed from the page `g15.res`. Built as
`g15-x86_64.so` and, with a 32-bit toolchain, `g15-i386.so`, without libstdc++ and with
no glibc symbol newer than 2.4 (`source-health-symbols` tests), and driven through the
engine's interface by `tools/check-g15.cpp` (`source-health-load` tests: menu, team menu,
alive, hurt, shield, death, respawn, shutdown). `g13map health source DIR [remove]`
installs it by the engine's ELF class into `bin/` or `bin/linux64/bin/` and the page into
every mod folder's `custom/g13pad/`; the Rust tests cover both layouts and removal.

On the real games (2026-10-08, the probe that became this module): Counter-Strike:
Source 64-bit in the sniper container and Half-Life 2 32-bit loaded it, logged
`Logitech LCD Keyboard initialized`, and fed health live through damage, death and
respawn. Armour was not reachable on either.

## 0.2.32 — Source feeder split into singleplayer and multiplayer modules

`g15-mp-*` is the feeder alone; `g15-sp-*` adds `armour.cpp`, which reaches the client's
`VClient017` interface through the client library's `CreateInterface` and patches the
`DispatchUserMessage` vtable slot to read `Battery` user messages for the shield bar
(the client player entity carries no armour in this branch). `tools/fake-client.cpp`
stands in for a client library in ctest: the `source-health-load-sp-*` tests prove the
slot is patched, messages are passed on, a 16-bit value is read at the cursor (bit 0
and bit 3), other message types are ignored, a page-supplied shield wins and a map
change forgets the hook's value. `g13map health source DIR [sp|mp]` picks the module
by the mods' `gameinfo.txt` `type` keys (all `singleplayer_only` → sp, else mp) unless
told; the Rust tests cover both and the override.

## Check history by version, 0.2.4 to 0.2.16

Moved from the README on 2026-10-08; the text is as it stood there.

The physical test pad is connected to a server and passed through to its Arch-Virtual VM,
isolating driver faults, generated input and GUI tests from the working desktop.
Optional [host-side USB reconnect rules](docs/vm-usb.md) refresh a stale live attachment
after a physical replug; these files are not installed by the desktop package.
Version 0.2.4 was hardware-verified there, including fresh graphical login and five driver
restarts with analog active. The VM now runs 0.2.9-1, retaining the stick-zone command crash
and watcher FIFO startup fixes, with a native XFCE Generic Monitor applet. Icon and text
clicks opened the editor; driver stop/recovery changed its grey/cyan status correctly.
A user-assisted jstest capture on 0.2.6 confirmed both physical stick axes across their
full joystick-interface range, return to adapter centre, and L3 press/release.
After the 0.2.7 workspace/build changes, VM checks repeated missing-driver startup,
five driver restarts, left/right/keyboard mapping transitions and an installed-editor
check. A new physical jstest capture confirmed both axes and L3, with unchanged saved
configuration and no automatic service restarts during a 150-second health check.
Version 0.2.8 unifies CLI, editor and watcher profile transitions without constructing
synthetic saved profiles for unbinds. Installed VM checks verified CLI apply, M-key-driven
left/right/keyboard transitions, driver restart recovery and restoration of the saved
profile/runtime mapping. Host USB reconnect automation passed a physical replug while
the guest still ran 0.2.7; its driver, adapter and watcher recovered automatically.
Version 0.2.10 adds built-in looping LCD animations drawn in code (0.2.11: tesseracts; 0.2.12: pixel-scrolling digital rain, calmer skyline windows; 0.2.13: digital rain as endless ribbons, no reset; 0.2.14: aquarium fish take breaks, a pufferfish stays; 0.2.15: waves gull rests, fish jump; 0.2.16: scenes never overwrite kept text, keep is all-or-nothing) (**Animations…** in the
editor, `g13map-anim` in a terminal) behind the `art` feature, with a test that every loop
closes. Kept pictures and profiles are unchanged; a scene is kept like any other picture.

Version 0.2.9 separates the CLI/watcher from the editor and adds saved-profile configuration
commands, a device icon, a retraced board, and Waybar/plain-text panel output. The packaged
CLI is 739,504 bytes; the optional editor is 9,197,104 bytes. Installed VM profile/mode and
restart checks passed again. Native LXQt/XFCE icon and text clicks, connected/disconnected
rendering, and editor controls were checked on private displays. Three driver/converter
fuzz targets completed 100,000 inputs each with ASan, UBSan and leak checks enabled.
Waybar JSON and plain text were format-tested; native Waybar and GNOME/KDE integrations
were not exercised. Full editor builds still compile GUI dependencies.
Missing-driver startup and five further restarts passed on 0.2.5-2.
The development desktop was updated from 0.2.3 to 0.2.9 after comparing its actual saved profiles
on a private display. Saved files, calibration, runtime mapping and panel settings were
preserved; installed CLI/editor/native LXQt checks passed. The pad remains routed to the
VM, so the desktop's driver/watcher wait for it and its analog adapter is stopped. No physical
0.2.9 check on the desktop is claimed. Its temporary migration access bridge was removed after
login credentials were verified. Earlier user-assisted
checks confirmed right-stick/R3 and restored left-stick/L3 mapping, LCD error restoration,
and recovery after physical reconnect. Automated mocks do not establish physical gameplay
or cross-distribution results.

## 0.2.36 — window rules on any X11 window manager — 2026-10-08

Window rules (profiles by focused window) had one source, i3's IPC socket. A second source
reads the EWMH root-window properties (`_NET_ACTIVE_WINDOW`, `_NET_CLIENT_LIST`,
`_NET_WM_DESKTOP`, `_NET_DESKTOP_NAMES`, `_NET_SUPPORTING_WM_CHECK`) over a connection
made by hand from the user manager's `DISPLAY` and `XAUTHORITY`, so the watcher started by
systemd at login follows XFCE, KDE, GNOME on X11, MATE, Openbox and the rest. i3 (and
sway, whose `SWAYSOCK` is now a candidate) keep the IPC path; the watcher logs which it
found (`window focus: Xfwm4 on display :0`). `g13map focus windows` lists the manager's
windows with classes from a terminal. The CLI grew from 921,088 to 1,052,968 bytes (x11rb,
already in the lock through the editor's windowing).

Checks, 2026-10-08 (`tools/check-focus-x11.sh`: private Xvfb, two xterms of different
class, stand-in daemon pipes, `focus windows` then a `watch` switching eyes/default/eyes):

- Development desktop: openbox on `:98`, pass. The live i3 session's `focus windows`
  (the i3 path) lists its windows unchanged.
- The XFCE VM (0.2.9 installed, the development binary beside it): xfwm4 on `:98`, pass;
  `focus windows` from an SSH session with no `DISPLAY`/`XAUTHORITY` listed the live
  session's windows; the real `g13map-watch.service` run through a systemd drop-in with a
  rule for the window focused at the time logged `window focus: Xfwm4 on display :0` and
  tried the switch (the pad is not attached to the VM, so the daemon pipe refused it).
  Drop-in and rule removed afterwards.

Found on the way: a display manager's `~/.Xauthority` holds several entries for `:0`
(an Internet pair beside the local one on the VM); taking the first gave "Invalid
MIT-MAGIC-COOKIE-1 key", so the local entry for this host is tried first and the others
after it. On a headless display openbox ignores a `_NET_ACTIVE_WINDOW` request
(`xdotool windowactivate`) but honours `XSetInputFocus` (`windowfocus`); the check uses
the latter. Not checked: KWin, Mutter, Marco and the others beyond their EWMH compliance;
Wayland compositors other than sway are not followed.

Other window managers, the same VM, the same check, 2026-10-08 evening (each on a
private Xvfb `:98`; the manager's own name as the watcher logged it):

| manager | result | logged as |
|---|---|---|
| xfwm4 (XFCE) | pass | Xfwm4 |
| KWin (Plasma, `kwin_x11` from kwin-x11) | pass, under `dbus-run-session` | KWin |
| Marco (MATE; needs mate-settings-daemon's schemas) | pass | Metacity (Marco) |
| Openbox, Fluxbox, IceWM | pass | Openbox, Fluxbox, IceWM 4.1.0 |
| awesome, bspwm, herbstluftwm | pass | awesome, bspwm, herbstluftwm |
| i3 | pass through the i3 path (the socket is found on the display) | i3 |
| Mutter 51 (GNOME) | not an X11 window manager any more (`--x11` is gone) | — |

The check moves focus by both routes, a `_NET_ACTIVE_WINDOW` request and then
`XSetInputFocus`: i3 and bspwm honour the first and ignore the second, openbox and
fluxbox on a headless display the reverse. It also waits until the plain xterm is the
focused window before starting the watcher, since the window mapped last takes focus on
some managers and not others. GNOME is Wayland-only upstream, so GNOME users are the
largest group still without window rules.

## 0.2.37 — window rules on Wayland — 2026-10-08

A third focus source (`src/wfocus.rs`) speaks `wlr-foreign-toplevel-management` over
wayland-client (in the lock through the editor): every toplevel's app id, title and
activated state, the app id standing in for the X11 class (an Xwayland window's app id is
its WM_CLASS class). The socket is `$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY` from the process or
the user manager, else the newest `wayland-N` there. Order of sources: i3/sway IPC,
Wayland, X11. The CLI: 1,039,856 → 1,201,672 bytes.

`tools/check-focus-wayland.sh` (a headless compositor in a private runtime directory, foot
windows of two app ids, the stand-in daemon pipes; focus moves by opening and closing
windows, which every compositor agrees on) on the test VM, 2026-10-08 evening:

| compositor | result |
|---|---|
| labwc, wayfire, sway (through the protocol; the IPC path is not found from outside) | pass |
| river-classic 0.3 (river 0.4 is a framework needing a window-manager client) | pass |
| niri, nested inside a headless sway (no headless backend of its own) | pass |
| Hyprland | not run: crashes without a GPU, headless or nested; implements the protocol upstream |
| KWin (`kwin_wayland --virtual --xwayland`) | no toplevel protocol for ordinary clients; its Xwayland root carries `_NET_SUPPORTING_WM_CHECK` and `_NET_ACTIVE_WINDOW`, and `focus windows` over X11 listed the X11 client |
| Mutter 51 (`mutter --headless --wayland`) | the same, with Mutter's Xwayland authority file (`$XDG_RUNTIME_DIR/.mutter-Xwaylandauth.*`, which a GNOME session exports as XAUTHORITY) |

So KDE Plasma and GNOME on Wayland follow their X11 clients only: Steam and Proton games
among them, native windows not. A login session on a Wayland compositor was not exercised;
the environment path (`WAYLAND_DISPLAY` in the user manager, else the runtime directory
scan) is the same one the X11 source uses for `DISPLAY`.

### 0.2.43 — lit pixels as the same light, brighter — 2026-10-08

With the preview beside the glass the owner saw that lit pixels are a brighter version of
the backlight colour, not a tint toward white (a clear LCD pixel passes more of the same
light). The `lit` blend became `glow`: the background's linear light times a factor (2 by
default, a slider in the course), drifting toward white only where a channel has no
headroom left (full blue at 2x reads 188 188 255; a profile blue such as 91 86 131 keeps
its hue order). The plugin applies the same formula. Tests pin the three cases; the
offscreen parity check of 0.2.42 was repeated for the new numbers (recorded below).

### 0.2.42 — the glass matched by eye — 2026-10-08

The glass table grew from an exact-match list into a model: matched pairs, a `lit`
setting, and a `fit` (the linear-light monitor colour of each LED alone, least squares
from the pairs; an LED value is linear light, the LEDs add, the result is encoded for the
monitor). A listed colour is shown as matched, any other through the fit, and without a
fit as it is, so an old two-line file reads as before. `g13map glass` is the course that
fills it: the three LEDs alone, all three, then every colour the profiles and the meter
use, each set on the pad while the window shows the LCD through the working model.

- Unit tests (7 in glass.rs): a made-up pad (a 3x3 mix) is recovered from seven generated
  pairs to within 0.02 per weight, and four colours it never listed come out within 2 of
  its own values; two pairs, or three blues, give no fit; the identity fit maps LED 128 to
  188 (linear light, not a byte copy); the file round-trips. One wrong assumption caught
  by the suite: the first draft of that identity test expected byte identity.
- The course on Xvfb :99, against a scratch config (copies of the profiles and the meter
  file) and a stand-in pipe reader that rewrites the keys file on `rgb` (so the "pad shows
  X instead" warning clears as the real driver's state file would): 12 steps. Dragging the
  picker on red, green and blue recorded three matches and solved a fit; step 4 (white)
  came up predicted (202 190 218 from those three arbitrary matches, "misses one by at
  most 0"), Confirm recorded it; step 5 (profile browsing, 0 77 127) came up predicted;
  Save wrote the file with the pairs, `lit 0.55` and the nine-number `fit`;
  `g13map glass fit` re-solved the same numbers; SIGTERM closed the window the ordinary
  way and the pipe received the backlight found at start (`rgb 19 0 127`). Before the
  handler, a kill skipped `on_exit` and left the pad on the last step's colour.
- The LCD window (`g13map obs --lcd 2`) on :99 with that file: the background pixel read
  91 86 131, the hand-computed prediction for 19 0 127 through the saved fit; appending a
  pair for 19 0 127 turned it 255 255 0 within a second, removing the line turned it back.
- The OBS source: the C side parses `lit` and `fit` and applies the same formula; its
  check against a real OBS render is recorded after the install below (a headless run
  before it loaded the installed 0.2.41 plugin first and the new one registered as a
  duplicate, so that render proved nothing about the new code).
- Not exercised here: the course against the real pad, which is the owner's eyes by design.

### 0.2.41 — the OBS source plugin — 2026-10-08

Asked for the pad as a source like the other overlays, not a window on a visible
workspace. `obs/g13pad-obs.c` is a libobs module registering **G13 pad (g13pad)**: it
loads the same sheet and layout (jansson), polls the driver's two state files every
10 ms, draws one sprite per element with the image-source blend (premultiplied, sRGB
framebuffer) and the LCD as a dynamic texture through the glass table. Properties:
the pad or the LCD alone (with its pixel size), a sheet folder.

- Built against Arch's obs-studio 32.2.2 headers (`OBS::libobs`) and jansson 2.15;
  `obs-plugin-symbols` (an exported `obs_module_load`) passes.
- OBS 32.2.2 itself on Xvfb :99 (llvmpipe) with a scratch config tree (`HOME`,
  `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` all pointed there), the plugin
  in the user plugin folder, and a scene collection holding one `g13pad` source: the
  log shows the module load and the sheet (37 elements, 576x816); the preview drew the
  pad over black with the keys idle, the stick centred and the LCD box showing the
  live health-meter trace in its red band, read from the real driver with the pad
  attached.
- **Mistake on the way:** the first headless run set `HOME` only; the session's
  `XDG_CONFIG_HOME` pointed at the real config, so that OBS loaded and saved the live
  profile and scene collection. The collection was restored from `Untitled.json.bak`
  (the only difference was a group's collapsed flag); `user.ini`, `global.ini`, the
  profile's `basic.ini` and two plugin config files were rewritten and could not be
  compared. Killed with `-9` so it never saved again.

### 0.2.40 — the editor's OBS panel — 2026-10-08

Asked for the OBS options in the editor. **OBS…** in the top bar opens a panel: the pad
overlay and the LCD window as Open/Stop toggles (found by their command lines under
`/proc`, so windows started elsewhere count too), the scale sliders, the chroma-key
background, "Write sheet for repainting" and the glass table's path. Started windows
outlive the editor; while it lives it reaps them (the first build left a zombie after
Stop, which `pgrep` still counted).

- On Xvfb :99 against `tools/fakedaemon.pl` with a scratch config: OBS… opened the
  panel; Open started `g13map-obs --scale 1` (the window appeared, titled "G13
  overlay"); Stop ended it and a second later no process remained; "Write sheet for
  repainting" wrote `g13.png` and `g13.json` into the scratch config's `obs/` and
  said so in the panel.
- Limit: a window started by the panel, with the editor then closed and reopened, is
  shown as running and stoppable by its command line; not exercised.

### 0.2.39 — the OBS overlay and the driver's state files — 2026-10-08

Asked for an OBS asset of the pad in the style of the input-overlay plugin's presets.
The plugin cannot drive one (its gamepad path stops at 21 mapped buttons, its keyboard
path sees bindings), so the driver now writes `g13-0_keys` and `g13-0_lcd` beside its
pipes and `g13map obs` draws the pad in its own transparent window from them.

- `keystate-proof`: the state text from raw reports (bit order, firmware bits left
  out, the stick's bytes, the backlight) passes; the driver suite passes (`manager-proof`,
  `fifo-proof`, `driver-version`). Rust: 88 lib tests pass, including that the
  committed `assets/obs/` equals the generator and every control has a sprite; clippy
  and `cargo fmt --check` clean.
- On a private display (Xvfb :99) with stand-in state files: the window opened at
  576x816, depth 32; a raw `xwd` dump reads `00000000` at a corner and `2c2c2cff` on
  the body (alpha carried). Rewriting the keys file lit G1, G7, G22, M2, L3, BD, LEFT
  and the stick click cyan within a frame, moved the cap to (255, 30), and turned the
  LCD box from blue to the glass table's orange; `--lcd 3` opened the 480x129 LCD window.
- On the test VM (XFCE, the pad attached) with the new `g13d` through a
  `g13.service` drop-in: `/run/g13d/g13-0_keys` held `stick 128 128`, `backlight 0 80
  160`, `keys` and `g13-0_lcd` the 960-byte logo at once after the restart; the
  overlay on the live display drew the logo in that blue. Then on the desktop with the pad
  back and 0.2.39 installed: every key lit on the window as pressed, the backlight
  button included, the stick cap followed the stick and its click, and the LCD box
  showed the glass (his words: "Every key that can be pressed lights up, including the
  LED key, very impressive! The little LCD looks nice, too."). The state file recorded
  139 changes in a minute: all 22 G-keys, M1–M3, MR, L1–L4, BD, LIGHT, LEFT, TOP, a
  chord (M1 MR), 45 stick positions.
- Not exercised: OBS itself capturing the window (the capture composites alpha as
  any depth-32 window); i3 unmaps windows on hidden workspaces, so the overlay has to
  stay on a visible one.

### 0.2.38 — sway's native windows through the i3 IPC — 2026-10-08

A live sway login on the test VM (lightdm autologin, the pad attached): the watcher
found the session from the user manager's `SWAYSOCK` and took the i3 path, but listed
nothing and switched nothing. sway's native Wayland windows have no X11 window id and no
`window_properties`; they carry `app_id`. The tree walk and the focus event now accept
either, the app id standing in for the class (as the Wayland source does). After the
fix, `g13map focus windows` from an SSH session with no display variables listed the
foot windows, and the real `g13map-watch.service` switched `keys`/`default` with each
`swaymsg [app_id=...] focus`, the pad's backlight following.

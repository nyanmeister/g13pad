# Health meter

The watcher (`g13map-watch.service`) can turn the LCD and the backlight into a health
meter for the game in front of you: a monitor trace that beats faster as health falls, a
bar with notches at the band edges, a readout, a hatched shield bar and a ring around the
heart while there is any shield or armour (a ring per hundred of it, up to three, and a thicker bar past 100, as
with Doom's blue armour), and the backlight by band. The default ladder, every edge and
colour of which is a line in the tuning file (below):

| health | backlight |
|---|---|
| over 100 | blue (an overshield) |
| 76–100 | green |
| 51–75 | yellow |
| 26–50 | orange |
| 1–25 | red; every beat flashes the panel |
| 0 | off and a flatline for three seconds (always, whatever the feed says next), then the search for a pulse (below) under red while it stays 0 |

While a game is connected but has no health to report (a lobby, the menu, a spectator
seat) the panel shows a monitor sweep searching for a pulse and the backlight keeps the
profile's colour.

## Choosing it per profile

Click the screen in the editor and choose the game's entry under **Shows**: **Game
health (mod or script)**, **Counter-Strike 2 health** or **Doom health (console log)**
(or use `g13map profile health deeprock feed`). Window rules put it on the game's
windows; the profile's own picture stays kept and shows again when the choice goes
back to **Picture**. **Computer load**, in the same list, is an alternative display of
CPU, memory and I/O stalls. A profile shows one thing at a time; see
[System pressure](system-pressure.md).

The selector also includes RetroArch achievements, Dolphin achievements and
[mpv playback](mpv-playback.md). Existing saved profiles keep their selection;
the CLI and `# health`/`# mpv` metadata remain compatible.

Game integrations use these reader names in the CLI:

- `feed`: something else writes the feed (a game mod, a script, `g13map health`).
  Without a feed the panel waits, searching for a pulse.
- `cs2`: the watcher runs the Counter-Strike 2 Game State listener itself while the
  profile is active (port `cs2_port` in the tuning file, 3000 by default), so nothing
  has to be started by hand; the game's cfg must still be in place.
- `log`: the watcher follows a game's console log (`log_file` in the tuning file).

Two profiles with the same reader hand the meter across a switch without a restart; a
profile with another picture ends it. `g13map health demo` only shows while the active
profile has the meter.

## The feed

Dwarf Fortress with DFHack uses a [fixed fortress overview](../contrib/df-health/README.md):
citizens needing care, infections, impaired limbs, worn/tattered clothing, weather,
surface temperature, and a scrolling alert/detail line. Install with
`g13map health dfhack DIR` and use health mode `feed` for the game's profile.
Its versioned `fort 2` feed renders the grouped overview directly; older `fort 1`
records remain readable. The scrolling detail line includes hospital supply
shortages and strange-mood workshop/material requirements. The backlight follows
the in-game season, with a brief alarm-colour override during urgent-event flashes.

The same collector automatically switches to an Adventure display for the controlled
character: named conditions, exertion, blood, limb function, and affected ally/pet
counts. Its colours follow categorical urgency; blood is labelled separately from
HP. Travel shows live food, water and sleep needs plus party membership, with local
health explicitly unavailable. Returning to the local map restores the injury view.
See the [Adventure and travel details](../contrib/df-health/README.md#adventure-mode).

The [Terraria handler](../contrib/terraria-health/README.md) provides a client-only
tModLoader mod and a separate observer for native Linux and Proton vanilla Terraria.
It supplies `mana CURRENT/MAX`, `defense VALUE`, and
`breath CURRENT/MAX` alongside health. Mana has a separate MP gauge and numerical
readout; defense is labeled DEF, and AIR appears when breath is below its maximum.
These fields use the game's current effective maxima, including equipment and buffs.

Any program can feed the meter by writing one line to
`$XDG_RUNTIME_DIR/g13map-g13-0.health` (the suffix follows the daemon's pipe name) or to
`~/.local/state/g13map/health` (`$XDG_STATE_HOME`); the newest file wins. A game inside
Steam's container has a private `/run/user` and shares only the home directory, so a
mod in there uses the second.

Unparseable files are ignored. A newer `off` or expired line suppresses older health
in the other file. At equal modification times, off/expiry wins over live data;
between live lines, the runtime file wins. Removing one file lets the other decide.

```
wait                               connected, no health yet
HEALTH[/MAX] [shield S[/MAX]] [helmet on|off]
                                   health (over 100% is an overshield), the shield, and
                                   whether the head is covered (the shield bar is solid)
... regen HTARGET ATARGET          health and armor regen targets. Each is a percentage,
                                   VALUE/MAX, or `-` to omit that marker. Above the
                                   current fill, health gets a checkerboard up to the
                                   target and armor gets a dotted tick at the target.
... ttl SECONDS                    the line expires unless rewritten in time
... deaths N                       a death tally, at the right of the lower band (a
                                   `time` stacks beneath it as H:MM)
... count LABEL VALUE[/MAX]        a labelled readout, up to four from the left; a thin
                                   gauge under it when MAX is given; LABEL is at most ten
                                   of letters, digits, `-_.`, underscores shown as spaces
... foe LABEL CUR/MAX              a targeted enemy: its name and a wide HP bar take the
                                   panel while present (the heart and trace give way)
... deck AT NEXT ICON [ICON ...]   a strip of the feeder's own 16x16 icons (a wand's
                                   spells, a weapon rack) at the top centre in the
                                   feeder's order, up to four shown of six sent (the
                                   view slides to keep the frame in sight); NEXT icons
                                   from AT (0-based) framed together as what comes
                                   next, so the frame walks as the deck is played.
                                   Each ICON is 64 hex digits, 16 rows of two bytes,
                                   high bit leftmost. Last on the line.
```

`g13map health ...` writes the file with the same words, so a shell script can feed it:
`g13map health 87 shield 50`, `g13map health wait`, `g13map health off` (removes both
files). Write the file atomically (beside, then rename) if you write it yourself.
Give a feeder that could die with the game a `ttl`, so its meter dies with it;
a feeder that only speaks on changes needs no `ttl`. The watcher reads the feed ten
times a second and renders the meter
itself. Health visuals draw 50 frames a second (since 0.2.92); LCD presentation can
run independently at up to 100 FPS for local event animations. See the
[developer timing contract](health-architecture.md).

`g13map health demo` runs through every state in about forty seconds, for a look at the
meter without a game.

## Noita

A read-only memory reader, not a mod, because any enabled mod turns the game's
achievements off. Use `g13map-noita %command%` in Steam (the feeder must be the game's
parent to read it) and Health mode `feed` on the game's profile (window class
`steam_app_881100`). It sends health, the held wand's mana and recharge frames, the
lifetime death count, and the wand's deck as a `deck` strip of the game's own spell
icons with the next cast framed. Tested with the Jan 25 2025 build; other builds are
attempted through the reader's discovery pass. `docs/notes/noita.md` has the rest.

## Counter-Strike 2

CS2 posts its game state to a local HTTP listener (Game State Integration). Put the
configuration where the game reads it, then run the listener while you play:

```sh
g13map health cs2-config > "$HOME/.local/share/Steam/steamapps/common/Counter-Strike Global Offensive/game/csgo/cfg/gamestate_integration_g13map.cfg"
g13map health cs2        # listens on 127.0.0.1:3000 (give both a port to change it)
```

The game sends `player.state.health`, `armor` and `helmet` (a solid shield bar). In the menu or a lobby there is no
state, and the meter shows full health with no armour. Dead, `player` is whoever you
spectate: the meter drops to zero (three dark seconds) and then waits until the next
round. Every line the listener writes carries a 30-second `ttl`; the game
posts a heartbeat every 5 s, so a closed game is a meter gone within half a minute.

## Deep Rock Galactic

`contrib/drg-health/G13Health` is a UE4SS Lua mod that reads the dwarf's `HealthComponent`
five times a second and writes `~/.local/state/g13map/health` through Proton's `Z:` drive
(the container shares the home directory, not `/run/user`): health over the
dwarf's normal maximum (`MaxHealth` with any beer divided out, so perks count as 100%
and a Red Rock Blaster's extra shows as blue), the shield as DRG's "armor", 0 when down, `wait`
without a local dwarf; 15 s `ttl`, rewritten every 5 s. Its README has the install:
`contrib/drg-health/install.sh` copies the mod and writes the game-side feed path beside
it, since Wine no longer shows the game its host home directory (GE-Proton 11-9 and later).

## Doom (Zandronum, GZDoom)

`contrib/doom-health` is an ACS script that prints `G13HEALTH health spawnhealth armor`
to the console on every change; with the engine's console sent to a logfile
(`+logfile PATH`, `+sv_logfilenametimestamp false`) a profile in health mode `log` makes the
watcher follow that file (`log_file` in the tuning file) into the meter: a
soulsphere's 200 reads as an overshield, armour is the shield, 0 when dead. Its README
has the build and the launcher options.

## Source engine games (Half-Life 2, Counter-Strike: Source, ...)

The Source 2013 client has a Logitech LCD feature of its own: with `-g15` in the launch
options it loads `bin/g15.so` and renders `resource/g15.res` into it four times a second.
`contrib/source-health` is that module, feeding `~/.local/state/g13map/health` with the
player's health, `wait` without a live player and `0` at a death.
`g13map health source DIR` puts the module (of the client's architecture) and the page
into the game's folder; then add `-g15` in Steam and give the game's profile health mode
`feed`. Two modules: multiplayer games (VAC-secured) get the plain feeder and health
only; singleplayer games (Half-Life 2 and its episodes) get one that also hooks the
client's `Battery` user message for the shield bar, since armour is on no page token.
The installer picks by the game's `gameinfo.txt`; its README has the details.

## GoldSource handler (Half-Life and native mods)

The GoldSource handler in `contrib/goldsrc-health` observes the native client's
health and suit-armour HUD
messages, writes the usual feed and keeps it alive once a second. Launch Steam's
Half-Life with `g13map-goldsrc %command%` and use a profile in mode `feed` for
`hl_linux`. The wrapper adds `-insecure` for singleplayer or trusted co-op; it changes
callbacks inside the client and is unsuitable for secured servers. It handles both
the Steam client's export table and individual function exports; Windows/Proton
clients need a different loader. Its README has the install and verification limits.

## ULTRAKILL

A Unity game, so the feeder is a BepInEx plugin: `contrib/ultrakill-health` writes V1's
health with its hard-damage cap, the style rank and meter, the level timer, the dashes
and the rail charge, each as its own word (below), and `sprite v1` in the profile's
tuning lines puts V1 in the corner. Its README has the install (BepInEx in the game
folder, a `WINEDLLOVERRIDES` launch option for Proton, the DLL in `BepInEx/plugins/`).
The same plugin can also feed the separate **Combat accuracy and style pace**
display: accuracy, average style points per minute and deaths, with small health,
rank and time. Use `g13map profile combat NAME on`, or the configurable installer
in [ultrakill-health](../contrib/ultrakill-health/README.md). The original Health
view remains selectable. Coin throws are neutral; pellets and ricochet/splash
damage credit each contributing fired attack at most once.

## EVERSPACE

Original EVERSPACE's native Linux client has a separate **Ship hull, shields and
energy** display: hull and shield gauges, a circular energy gauge with an inverse
lightning bolt, and steady hull-band backlight without a heartbeat or critical
blink. `FIX +12%` means carried nanobots can currently repair another 12 percentage
points of hull. An hourglass with `8s` means eight game seconds until shield
recharge can begin, including the longer shutdown after depletion. `READY` means
that delay has ended; it does not mean the shield is full. A ship without shields
shows `NO SHIELD`.

`78% -6s` combines energy with estimated endurance at the current net consumption;
`78% +6s` means estimated time to full at the current recovery rate. Estimates
follow the game's clock, include regeneration delay, and disappear when unavailable
or fully charged. Longer timers use rounded-up minutes when necessary. See the
[installer and setup](../contrib/everspace-health/README.md), then select
`g13map profile ship NAME on`. EVERSPACE 2 and Windows/Proton are not supported by
this native reader.

## Factorio

The [native observer](../contrib/factorio-health/README.md) uses a read-only external
Rust reader with a launch wrapper; it requires no Factorio mod or console commands.
The tested build is Linux x86-64 experimental 2.1.21 (87673). Other native builds
are attempted automatically, using ELF symbols and validated readings; persistent
junk disables telemetry for that address space. Mod-sync restarts reopen the reader,
including a restart that keeps the same PID. Use `g13map-factorio %command%` in Steam
and Health mode `feed`.
It supplies health, equipment shields, suit battery charge, current research, and
base-attack alerts. BAT has a small gauge; the research line becomes ATTACK while
alerts are active. A 300 ms full-LCD flash repeats at most once every six seconds.
While riding, vehicle health takes the main gauge and character HP stays beside
it. Three interlocked gears turn without a heartbeat; cracks appear on entering
the orange band and remain at lower health (50% and below with default bands).
Repairs above that band clear the cracks. Select `vehicle tread|gear|scan` in the
profile's meter tuning file to change the animation; `gear` is the default.
Long research names marquee after a
short pause, with their percentage fixed.
Use profile tuning `flash trace` to distinguish personal low-health beats.

## Other games

A feeder is anything that learns the health and writes the line. Beyond health and
shield it may add, each optional and drawn only when present:

```
cap C          health the bar is capped at (hard damage): hatched from there to full
rank R         a style rank, D C B A S SS SSS U, big at the top centre
style S        that rank's own meter, percent, under the letters
time SECONDS   a level timer under the readout, m:ss or h:mm:ss
dash D         dashes left, 0–3, as pips under the sprite
rail R         a weapon charge, percent, as a small gauge beside the pips
battery B      suit battery charge, percent, with a BAT gauge
research R     research progress, percent; technology NAME is its bounded ASCII label
attack N       active base-attack alerts; whole-panel flash, six-second cooldown
``` A feeder that rewrites
its file in place is fine: the watcher keeps the meter through half a second of empty
reads. Zandronum and GZDoom can log an ACS script's `Log()`
output to a console logfile, which a few lines of shell can follow into `g13map health`.

## Tuning without a rebuild

The meter's look lives in `~/.config/g13map/meter`, written with its defaults the first
time the watcher runs and re-read within two seconds of a change while the meter is
on: the backlight ladder, one `band NAME FROM R G B` line per band, lowest first (the band
at 0 is death, the lowest above it the alarm; add `band purple 201 160 0 255` for a game
whose health runs past 200, drop or move the others as you like), `hold` (seconds of dark flatline after a drop to zero), `calm` and `racing` (seconds
from beat to beat at full health and on the last point; 2.0 and 0.8 by default, and a
beat is never shorter than 0.8 s, the width of one complex on the glass), `swell` (seconds
the heart stays big on each beat, 0.4 by default), `flash panel|trace|off` for the alarm
band's flash on each beat, where the heart (`heart X Y`, its top-left corner) and the
readout (`readout RIGHT TOP`) sit on the 160 by 43 panel, and `sprite heart|v1` for what
beats in the corner. A profile's own lines go in `~/.config/g13map/meter.d/PROFILE`, read
after the file so they win: a look per game. Edit, save, look at the glass.

For changes to the code itself, `tools/dev-watch.sh` runs `g13map-watch.service` from a
warm `cargo build --release` of the checkout through a systemd drop-in (about half a
minute after the first build) and `tools/dev-watch.sh off` puts the installed package
back; the package cycle is for what stays.

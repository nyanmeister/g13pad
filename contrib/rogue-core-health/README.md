# Deep Rock Galactic: Rogue Core feeder

`G13Health` is a UE4SS Lua mod that feeds the G13 health meter with the local
Reclaimer's health and armor. It reads game state and writes a host feed file.

## Install

With UE4SS 4.0 (or a late 3.0.1 beta) already in `RogueCore/Binaries/Win64/ue4ss/`, close the game and run:

```sh
./install.sh
```

The installer checks the standard Steam locations under HOME and libraries
listed by Steam for app 2605790. It copies `G13Health` into `ue4ss/Mods/`, backs
up any previous copy beside `Mods`, and writes `feed.txt` with the Proton-visible
path, normally `Z:\home\you\.local\state\g13map\health`. It uses an `enabled.txt`
marker when neither `mods.txt` nor `mods.json` names the mod.
Use `--game-dir`, `--mods-dir`, `--feed` or `--drive` for other layouts.
`./install.sh --help` lists the options, and `./check.sh` tests the installer
and feeder using temporary directories and Lua 5.4.

Set the game's g13pad profile to the Health display in `feed` mode with
`g13map profile health NAME feed`. The mod loads on the next game launch.
Look for `[G13Health] loaded; feed ... (feed.txt)` in `UE4SS.log`.

The feed goes in the shared home directory because Steam's container has a
private `/run/user`. Wine can hide `HOME` and `XDG_*` from the game, so the
installer records the path in `feed.txt`. Path precedence is `config.feed` in
the script, `G13MAP_FEED` from the environment, `feed.txt`, `XDG_STATE_HOME`,
`HOME`, `WINE_HOST_HOME`, then `WINEHOMEDIR`. A Steam launch option such as
`G13MAP_FEED='Z:\...' %command%` can override the sidecar.

## Feed records

```text
HEALTH/BASE shield ARMOR/MAXARMOR ttl 15
wait ttl 15
```

`BASE` is the current `MaxHealth`, including run upgrades. Set `base_max_health`
in the script to override the 100% point. The numerator is `GetHealth()`, or zero
when down. The meter draws any health over 100% in blue. The mod reads
`TemporaryHealth` when available for diagnostics. Whether `GetHealth()` already
includes that pool is pending live validation.

`shield` is the feed keyword for the game's armor, displayed as an unlabeled
hatched bar. The mod polls every 200 ms, sends `wait` without a local pawn, and
refreshes the line at least every five seconds while polling. The line expires
after 15 seconds.

See the [health meter guide](../../docs/health-meter.md) and the
[Rogue Core runbook](../../docs/notes/rogue-core-ue4ss.md).

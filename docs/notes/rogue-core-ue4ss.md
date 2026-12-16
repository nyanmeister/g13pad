# Deep Rock Galactic: Rogue Core UE4SS

**Verified against** Deep Rock Galactic: Rogue Core, Unreal Engine 5.6 Shipping,
and UE4SS v4.0.0 on 2026-11-28. The live probe verified attachment with
`EngineVersionOverride` empty, native pawn discovery, and the component reads
below. The feeder ran in a mission on 2026-12-16 and its lines, regen targets
included, reached the host feed file. They have not been watched on a wounded Reclaimer:
the engine's `ApplyDamage` changes nothing there. It reads game state and attempts newer versions with the same guarded reads.

## Game and native API

- Steam app ID `2605790`, install directory `Deep Rock Galactic RogueCore`,
  executable `RogueCore/Binaries/Win64/RogueCore-Win64-Shipping.exe`. The mod
  goes in `RogueCore/Binaries/Win64/ue4ss/Mods/G13Health`.
- `/Script/RogueCore.PlayerCharacter` is the native pawn class. Instances can
  be Blueprint subclasses such as `BP_SlicerCharacter_C`. The feeder uses
  `NotifyOnNewObject` for construction events and `FindAllOf("PlayerCharacter")`
  for the initial and fallback scans. It selects the pawn with
  `IsLocallyControlled()` and reads it on the game thread.
- `pawn.HealthComponent` is `/Script/RogueCore.PlayerHealthComponent`
  (`UPlayerHealthComponent`), derived from `UHealthComponent`. The live probe
  read `GetHealth() = 170`, `MaxHealth = 170`, `GetArmor() = 48`,
  `GetMaxArmor() = 48`, and `IsDead() = false`.
- The CXX dump also lists `TemporaryHealth`, `MaxTemporaryHealth`,
  `ArmorDamage`, `MaxArmorBase`, and `GetBaseMaxHealth()`.

Evidence is in `G13 Review/rogue-core-20261128/` in the review collection.
`rogue-core-health-classes.hpp` contains the class definitions,
`probe-UE4SS.log.txt` records the live reads, and `ue4ss-attach-head.txt`
records attachment and engine detection.

## Health, armor, and feed path

The current `MaxHealth` is the 100% point. A run upgrade that raises it
raises the base for that Reclaimer. `base_max_health` can override the base.
The first cut reports `GetHealth()` as the numerator, so any returned health
above the base already shows as blue. The reader probes `TemporaryHealth`
under `pcall` and regular health remains available if that field is missing.
For live validation, compare `GetHealth()` and `TemporaryHealth` when temporary
health is gained or lost. If it is a separate pool, add it at the TODO in
`readHealth()` after confirming the relationship.

`GetArmor()` and `GetMaxArmor()` supply armor. The protocol keyword `shield`
carries the pair to the G13's unlabeled hatched bar. A living local pawn with
the sampled values produces `170.0/170.0 shield 48.0/48.0 ttl 15`. The mod sends
zero health when down and `wait ttl 15` when it cannot read a local pawn.
When both targets and their maxima are available, the feeder adds `regen HRT/MaxHealth ATGT/MaxArmor` using guarded reads of `HealthRegenTarget` and `GetTargetArmor()`.

The [installer](../../contrib/rogue-core-health/README.md) records the shared
host state path (normally `~/.local/state/g13map/health`) as a Wine path in
`feed.txt`. Steam isolates `/run/user`, and some Wine builds hide `HOME` and
`XDG_*`, so use the sidecar for an explicit path. The feeder uses the same
lookup order as the [Deep Rock Galactic feeder](deep-rock-galactic-ue4ss.md),
including the `G13MAP_FEED` override and the Wine host-home fallbacks.
The [feed contract](feed-contract.md) describes how the watcher consumes it.

## Offline checks

Run from the repository root:

```sh
contrib/rogue-core-health/check.sh
shellcheck contrib/rogue-core-health/install.sh contrib/rogue-core-health/check.sh
luac5.4 -p contrib/rogue-core-health/G13Health/Scripts/main.lua
```

All three commands passed on 2026-11-28. The installer check uses a private
HOME and fake Steam trees. It invokes `install.sh` with defaults, repeats it
with `--game-dir` to check backup and list preservation, and exercises
`--mods-dir`, `--feed` with spaces, and `--drive Y:`. It verifies app manifest
discovery in an additional library, enablement, and rejection of bad arguments.
The Lua 5.4 stubs check path precedence, local pawn selection and fallback
scans, exact feed records, absence of the temporary field, death, and the
base override. Two disposable copies of `check.sh` and the feeder rejected
deliberate changes that wrote forward slashes or added temporary health to
`GetHealth()`.

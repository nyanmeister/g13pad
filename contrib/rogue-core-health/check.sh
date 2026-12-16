#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Checks the installer and feed records with private Steam fixtures and Lua stubs.
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
case ${1:-} in
  --version) echo 'rogue-core-g13-check 0.1.0'; exit 0;;
  --help) echo 'Usage: check.sh (no arguments; all writes private; requires Lua 5.4)'; exit 0;;
esac
lua=$(command -v lua5.4 || command -v lua) || { echo 'Lua 5.4 is required' >&2; exit 1; }
scratch=$(mktemp -d /tmp/g13-rogue-core-check.XXXXXX)
trap 'rm -rf -- "$scratch"' 0
host_path="\\tmp\\${scratch##*/}"
home="$scratch/default home"
steamapps="$home/.local/share/Steam/steamapps"
win64="$steamapps/common/Deep Rock Galactic RogueCore/RogueCore/Binaries/Win64"
mods="$win64/ue4ss/Mods"
mod="$mods/G13Health"
main="$mod/Scripts/main.lua"
mkdir -p "$mods"
: > "$win64/RogueCore-Win64-Shipping.exe"
printf 'ExampleMod : 1\n' > "$mods/mods.txt"
export HOME="$home"
unset XDG_STATE_HOME G13MAP_HEALTH_FILE G13MAP_FEED WINE_HOST_HOME WINEHOMEDIR

# Default Steam discovery, state directory, and enablement.
"$here/install.sh" > "$scratch/out1"
cmp "$here/G13Health/Scripts/main.lua" "$main"
printf '%s\n' "Z:$host_path\\default home\\.local\\state\\g13map\\health" > "$scratch/expected-feed"
diff -u "$scratch/expected-feed" "$mod/feed.txt"
test -f "$mod/enabled.txt"
test "$(cat "$mods/mods.txt")" = 'ExampleMod : 1'
test -d "$home/.local/state/g13map"
test ! -e "$win64/ue4ss/G13Health.backups"

# Reinstall by explicit game directory. Preserve the list and the old enable marker.
printf 'ExampleMod : 1\nG13Health : 1\n' > "$scratch/mods.txt"
cp "$scratch/mods.txt" "$mods/mods.txt"
printf 'existing marker\n' > "$mod/enabled.txt"
cp "$mod/feed.txt" "$scratch/original-feed"
game="$steamapps/common/Deep Rock Galactic RogueCore"
"$here/install.sh" --game-dir "$game" > "$scratch/out2"
test "$(cat "$mod/enabled.txt")" = 'existing marker'
cmp "$scratch/mods.txt" "$mods/mods.txt"
set -- "$win64/ue4ss/G13Health.backups"/*
test "$#" -eq 1
cmp "$scratch/original-feed" "$1/feed.txt"
cmp "$here/G13Health/Scripts/main.lua" "$1/Scripts/main.lua"
grep -Fq 'mods.txt or mods.json (unchanged)' "$scratch/out2"
for leftover in "$mods"/G13Health.new.* "$mods"/G13Health.old.*; do
  test ! -e "$leftover" || { echo "FAIL: staging left behind: $leftover"; exit 1; }
done

# A Steam library with app 2605790 is discoverable outside the default game tree.
library="$scratch/extra Steam library"
discover_home="$scratch/discovery home"
discover_steamapps="$discover_home/.local/share/Steam/steamapps"
library_win64="$library/steamapps/common/Deep Rock Galactic RogueCore/RogueCore/Binaries/Win64"
mkdir -p "$discover_steamapps" "$library_win64/ue4ss/Mods"
: > "$library_win64/RogueCore-Win64-Shipping.exe"
printf '"libraryfolders"\n{\n  "0"\n  {\n    "path" "%s"\n  }\n}\n' "$library" > "$discover_steamapps/libraryfolders.vdf"
if HOME="$discover_home" "$here/install.sh" > "$scratch/reject" 2>&1; then
  echo 'FAIL: discovered an additional library without the Rogue Core manifest'
  exit 1
fi
printf '"AppState"\n{\n  "appid" "2605790"\n  "installdir" "Deep Rock Galactic RogueCore"\n}\n' > "$library/steamapps/appmanifest_2605790.acf"
HOME="$discover_home" "$here/install.sh" > "$scratch/out-library"
cmp "$here/G13Health/Scripts/main.lua" "$library_win64/ue4ss/Mods/G13Health/Scripts/main.lua"

# Non-default mods directory, feed and drive. A mod listed in mods.json uses that list.
custom="$scratch/custom mods"
mkdir -p "$custom"
printf '[{"mod_name": "G13Health", "mod_enabled": true}]\n' > "$scratch/mods.json"
cp "$scratch/mods.json" "$custom/mods.json"
"$here/install.sh" --mods-dir "$custom" --feed "$scratch/custom state/health feed" --drive Y: > "$scratch/out3"
test "$(cat "$custom/G13Health/feed.txt")" = "Y:$host_path\\custom state\\health feed"
test ! -e "$custom/G13Health/enabled.txt"
test -d "$scratch/custom state"
cmp "$scratch/mods.json" "$custom/mods.json"

# Exit status distinguishes bad options from a missing game or Mods directory.
reject() {
  expected=$1
  shift
  status=0
  "$here/install.sh" "$@" > "$scratch/reject" 2>&1 || status=$?
  if [ "$status" -ne "$expected" ]; then
    printf 'FAIL: installer exit %d, expected %d for %s\n' "$status" "$expected" "$*"
    cat "$scratch/reject"
    exit 1
  fi
}
reject 2 --missing-option
reject 2 --feed relative/path
reject 2 --feed "$scratch/first
second"
reject 2 --drive ZZ
reject 2 --game-dir
reject 1 --mods-dir "$scratch/absent"
test ! -e "$scratch/absent"
HOME="$scratch/nowhere" reject 1
echo 'PASS: default and additional Steam libraries, explicit game/mods/feed/drive, enablement, backups, and installer rejections'

# Stub the UE4SS globals, resolve the feed path, and drive the actual poll callback.
cat > "$scratch/harness.lua" <<'EOF'
local script, expectFeed, expectSource, scenario = arg[1], arg[2], arg[3], arg[4]
local lines, loops = {}, {}
local eventClass, notePawn, scanClass, pawnInScan
local component = {
	MaxHealth = 170,
	GetHealth = function() return 125 end,
	GetArmor = function() return 19 end,
	GetMaxArmor = function() return 48 end,
	IsDead = function() return false end,
	IsValid = function() return true end,
	TemporaryHealth = 40,
}
local remotePawn = {
	IsValid = function() return true end,
	IsLocallyControlled = function() return false end,
	HealthComponent = component,
}
local pawn = {
	IsValid = function() return true end,
	IsLocallyControlled = function() return true end,
	HealthComponent = component,
}
print = function(s) lines[#lines + 1] = s end
NotifyOnNewObject = function(class, f) eventClass, notePawn = class, f end
FindAllOf = function(class)
	scanClass = class
	return {remotePawn, pawnInScan}
end
-- LoopAsync and ExecuteAsync are left out: they run off the game thread and crash the game.
LoopInGameThreadWithDelay = function(_, f) loops[#loops + 1] = f end
ExecuteInGameThreadWithDelay = function(_, f) f() end
dofile(script)
local loaded
for _, l in ipairs(lines) do
	loaded = l:match("^%[G13Health%] loaded; feed (.-), poll") or loaded
end
local want = string.format("%s (%s)", expectFeed, expectSource)
assert(loaded == want, string.format("feed resolved to %q, expected %q", tostring(loaded), want))

local function tickExpect(wantLine)
	loops[1]()
	local f = assert(io.open(expectFeed, "r"))
	local got = f:read("a")
	f:close()
	assert(got == wantLine .. "\n", string.format("feed wrote %q, expected %q", got, wantLine))
end

if scenario == "write" then
	assert(#loops == 1, "one poll loop")
	assert(eventClass == "/Script/RogueCore.PlayerCharacter", "Rogue Core pawn event class")
	assert(scanClass == "PlayerCharacter", "initial pawn scan class")
	tickExpect("wait ttl 15")
	notePawn(pawn)
	tickExpect("125.0/170.0 shield 19.0/48.0 ttl 15")
	component.MaxHealth = 210
	component.GetHealth = function() return 222 end
	component.GetMaxArmor = function() return 60 end
	tickExpect("222.0/210.0 shield 19.0/60.0 ttl 15")
	component.TemporaryHealth = nil
	setmetatable(component, { __index = function(_, key) error("missing field " .. key) end })
	component.GetHealth = function() return 175 end
	tickExpect("175.0/210.0 shield 19.0/60.0 ttl 15")
	component.IsDead = function() return true end
	tickExpect("0.0/210.0 shield 19.0/60.0 ttl 15")
	pawn.IsValid = function() return false end
	tickExpect("wait ttl 15")
	pawnInScan = setmetatable({IsValid = function() return true end}, {__index = pawn})
	component.IsDead = function() return false end
	for _ = 1, 73 do loops[1]() end
	tickExpect("175.0/210.0 shield 19.0/60.0 ttl 15")
	assert(scanClass == "PlayerCharacter", "fallback pawn scan class")
elseif scenario == "base override" then
	notePawn(pawn)
	tickExpect("125.0/140.0 shield 19.0/48.0 ttl 15")
end
EOF

# A host path in feed.txt lets the Lua stub write real records in the scratch tree.
printf '%s\n' "$scratch/host feed" > "$mod/feed.txt"
"$lua" "$scratch/harness.lua" "$main" "$scratch/host feed" feed.txt write
sed 's/base_max_health = nil/base_max_health = 140/' "$main" > "$mod/Scripts/override.lua"
"$lua" "$scratch/harness.lua" "$mod/Scripts/override.lua" "$scratch/host feed" feed.txt 'base override'
printf '%s\r\n' "$scratch/host feed" > "$mod/feed.txt"
"$lua" "$scratch/harness.lua" "$main" "$scratch/host feed" feed.txt
G13MAP_FEED="$scratch/env feed" "$lua" "$scratch/harness.lua" "$main" "$scratch/env feed" G13MAP_FEED
rm "$mod/feed.txt"
XDG_STATE_HOME="$scratch/xdg" "$lua" "$scratch/harness.lua" "$main" "Z:$host_path\\xdg\\g13map\\health" XDG_STATE_HOME
"$lua" "$scratch/harness.lua" "$main" "Z:$host_path\\default home\\.local\\state\\g13map\\health" HOME
env -u HOME WINE_HOST_HOME='/srv/other home' WINEHOMEDIR='\??\Z:\srv\other home' "$lua" "$scratch/harness.lua" "$main" 'Z:\srv\other home\.local\state\g13map\health' WINE_HOST_HOME
env -u HOME WINEHOMEDIR='\??\Z:\srv\nt home' "$lua" "$scratch/harness.lua" "$main" 'Z:\srv\nt home\.local\state\g13map\health' WINEHOMEDIR
env -u HOME WINEHOMEDIR='\??\unix\srv\unix home' "$lua" "$scratch/harness.lua" "$main" 'Z:\srv\unix home\.local\state\g13map\health' WINEHOMEDIR
missing='no feed.txt beside the mod and no host home in the environment: run contrib/rogue-core-health/install.sh, or set config.feed'
env -u HOME WINEHOMEDIR='C:\users\steamuser' "$lua" "$scratch/harness.lua" "$main" nil "$missing"
env -u HOME "$lua" "$scratch/harness.lua" "$main" nil "$missing"
echo 'PASS: Lua path precedence, pawn discovery, health and armor records, temporary health fallback, death, and base override'

#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Installs G13Health into Rogue Core and writes the Proton-visible feed path to
# feed.txt. Wine can hide HOME and XDG_* from the game, so resolve it on the host.
set -eu
version=0.1.0
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
game='' mods='' drive=Z:
installdir='Deep Rock Galactic RogueCore'
bin=RogueCore/Binaries/Win64
shipping=$bin/RogueCore-Win64-Shipping.exe
feed=${G13MAP_HEALTH_FILE:-${XDG_STATE_HOME:-$HOME/.local/state}/g13map/health}
usage() {
  cat <<'EOF'
Usage: install.sh [OPTIONS]
  --game-dir DIR   Rogue Core folder (default: discover Steam app 2605790)
  --mods-dir DIR   UE4SS Mods folder (default: GAME/RogueCore/Binaries/Win64/ue4ss/Mods)
  --feed FILE      host path of the health feed (default: XDG_STATE_HOME/g13map/health)
  --drive LETTER:  Wine drive that maps the host root (default: Z:)
  --version        print installer version
  --help           show this help
Requires UE4SS already installed in the game (its Mods folder must exist). Copies the
G13Health mod there, keeps a backup of a previous copy, writes feed.txt with the
game-visible feed path and, when neither mods.txt nor mods.json names the mod, enables
it with an enabled.txt in its folder. Close the game first.
EOF
}
find_game() {
  for steamapps in "$HOME/.local/share/Steam/steamapps" "$HOME/.steam/steam/steamapps"; do
    candidate=$steamapps/common/$installdir
    if [ -f "$candidate/$shipping" ]; then
      printf '%s\n' "$candidate"
      return
    fi
    [ -r "$steamapps/libraryfolders.vdf" ] || continue
    libraries=$(sed -n 's/^[[:space:]]*"path"[[:space:]]*"\(.*\)"[[:space:]]*$/\1/p' \
      "$steamapps/libraryfolders.vdf")
    while IFS= read -r library; do
      case $library in /*) ;; *) continue;; esac
      candidate=$library/steamapps/common/$installdir
      if [ -f "$library/steamapps/appmanifest_2605790.acf" ] && [ -f "$candidate/$shipping" ]; then
        printf '%s\n' "$candidate"
        return
      fi
    done <<EOF
$libraries
EOF
  done
  return 1
}
while [ "$#" -gt 0 ]; do
  case $1 in
    --version) echo "rogue-core-g13-install $version"; exit 0;;
    --help) usage; exit 0;;
    --game-dir|--mods-dir|--feed|--drive)
      [ "$#" -ge 2 ] || { echo "Missing value for $1" >&2; exit 2; }
      case $1 in
        --game-dir) game=$2;; --mods-dir) mods=$2;; --feed) feed=$2;; --drive) drive=$2;;
      esac
      shift 2;;
    *) echo "Unknown option: $1" >&2; exit 2;;
  esac
done
cr=$(printf '\r')
case $feed in
  *"$cr"*|*'
'*) echo 'The feed must be one absolute host path' >&2; exit 2;;
  /*) ;;
  *) echo 'The feed must be one absolute host path' >&2; exit 2;;
esac
case $drive in
  [ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz]:) ;;
  *) echo 'The drive is a letter and a colon, like Z:' >&2; exit 2;;
esac
if [ -z "$mods" ]; then
  if [ -z "$game" ]; then game=$(find_game) || game=''; fi
  [ -n "$game" ] && [ -f "$game/$shipping" ] || { echo 'Rogue Core (Steam app 2605790) missing. Use --game-dir.' >&2; exit 1; }
  mods=$game/$bin/ue4ss/Mods
fi
[ -d "$mods" ] || { echo "UE4SS Mods folder missing ($mods). Install UE4SS first or use --mods-dir." >&2; exit 1; }
[ -f "$here/G13Health/Scripts/main.lua" ] || { echo "Mod source missing beside this script ($here/G13Health)" >&2; exit 1; }
mods=$(realpath -- "$mods")
feed=$(realpath -m -- "$feed")
target=$mods/G13Health
if [ -d "$target" ]; then
  # Keep backups outside Mods, where UE4SS treats every folder as a candidate.
  backup="$(dirname -- "$mods")/G13Health.backups/$(date -u +%Y%m%dT%H%M%SZ)-$$"
  mkdir -p -- "$backup"
  cp -a -- "$target/." "$backup/"
  echo "Backup: $backup"
fi
staging=$(mktemp -d -- "$mods/G13Health.new.XXXXXX")
trap 'rm -rf -- "$staging"' 0
cp -a -- "$here/G13Health/." "$staging/"
# Wine presents the host root as a drive followed by the path with backslashes.
wine_feed=$(printf '%s' "$feed" | tr '/' '\134')
printf '%s%s\n' "$drive" "$wine_feed" > "$staging/feed.txt"
if [ -f "$target/enabled.txt" ]; then
  cp -p -- "$target/enabled.txt" "$staging/enabled.txt"
fi
listed=false
if [ -f "$mods/mods.txt" ] && grep -Eq '^[[:space:]]*G13Health[[:space:]]*:' "$mods/mods.txt"; then listed=true; fi
if [ -f "$mods/mods.json" ] && grep -Fq '"G13Health"' "$mods/mods.json"; then listed=true; fi
if ! $listed && [ ! -f "$staging/enabled.txt" ]; then : > "$staging/enabled.txt"; fi
mkdir -p -- "$(dirname -- "$feed")"
if [ -d "$target" ]; then
  old=$(mktemp -d -- "$mods/G13Health.old.XXXXXX")
  mv -- "$target" "$old/G13Health"
  mv -- "$staging" "$target" || { mv -- "$old/G13Health" "$target"; rmdir -- "$old"; exit 1; }
  rm -rf -- "$old"
else
  mv -- "$staging" "$target"
fi
trap - 0
echo "Installed: $target"
echo "Feed (game side): $(cat "$target/feed.txt")"
if $listed; then echo "Enabled by: $mods/mods.txt or mods.json (unchanged)"; else echo "Enabled by: $target/enabled.txt"; fi
echo 'Loads on the next game launch. UE4SS.log then shows "[G13Health] loaded; feed Z:... (feed.txt)".'

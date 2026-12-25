#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Builds this checkout's editor and opens it on the current display with a private copy of
# the user's profiles and a stand-in for the driver: nothing reaches the pad or the real
# profiles.
set -eu
if [ "${1:-}" = --version ]; then printf '%s\n' 'g13pad-preview-editor 1'; exit 0; fi
repo=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo"
target=${CARGO_TARGET_DIR:-"$repo/target"}
mkdir -p "$(readlink -m "$target")"
cargo build --release --bin g13map-editor
box=$(mktemp -d /tmp/g13pad-preview.XXXXXX)
reader=''
cleanup() {
  [ -z "$reader" ] || { kill "$reader" 2>/dev/null || true; wait "$reader" 2>/dev/null || true; }
  rm -rf "$box"
}
trap cleanup EXIT
trap 'exit 130' INT TERM
mkdir -m 700 "$box/runtime" "$box/state"
real=${G13MAP_CONFIG:-${XDG_CONFIG_HOME:-$HOME/.config}/g13map}
if [ -d "$real" ]; then cp -R "$real" "$box/config"; else mkdir "$box/config"; fi
mkfifo "$box/pipe" "$box/out"
perl tools/fakedaemon.pl "$box/pipe" "$box/log" &
reader=$!
while [ ! -e "$box/log" ]; do kill -0 "$reader"; sleep 0.1; done
display=${WAYLAND_DISPLAY:-}
case $display in ''|/*) ;; *) display=${XDG_RUNTIME_DIR:-}/$display ;; esac
[ -z "$display" ] || export WAYLAND_DISPLAY="$display"
export G13MAP_CONFIG="$box/config" G13MAP_PIPE="$box/pipe" G13MAP_OUT_PIPE="$box/out" \
  G13MAP_UNIT=0 G13MAP_ANALOG=1 G13MAP_ANALOG_MAP="$box/analog.map" \
  G13MAP_VOICE_DIR="$box/runtime/voice" XDG_RUNTIME_DIR="$box/runtime" \
  XDG_STATE_HOME="$box/state" I3SOCK="$box/absent.sock"
"$target/release/g13map-editor"

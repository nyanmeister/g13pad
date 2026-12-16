#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# Exercise the installed-package boundary: the binary alone is not the Zero-K integration.
set -eu

scratch=
cleanup() {
  if [ -n "$scratch" ]; then
    rm -rf -- "$scratch"
  fi
}
trap cleanup EXIT HUP INT TERM

if [ "${1:-}" = --root ]; then
  [ "$#" -eq 2 ] || { echo "usage: $0 --root ROOT | BUILD_DIR" >&2; exit 2; }
  root=$2
else
  [ "$#" -eq 1 ] || { echo "usage: $0 --root ROOT | BUILD_DIR" >&2; exit 2; }
  scratch=$(mktemp -d /tmp/g13-zero-k-install.XXXXXX)
  root=$scratch
  DESTDIR=$root cmake --install "$1" --prefix /usr >/dev/null
fi

installer=$root/usr/share/g13pad/zero-k/install.sh
widget=$root/usr/share/g13pad/zero-k/g13pad_alerts.lua
doc=$root/usr/share/doc/g13pad/zero-k.md

[ -x "$installer" ] || { echo "missing executable Zero-K installer: $installer" >&2; exit 1; }
[ -r "$widget" ] || { echo "missing Zero-K widget: $widget" >&2; exit 1; }
[ -r "$doc" ] || { echo "missing Zero-K documentation: $doc" >&2; exit 1; }
sh -n "$installer"
if command -v luac >/dev/null 2>&1; then
  luac -p "$widget"
fi

echo "Zero-K package assets: ok"

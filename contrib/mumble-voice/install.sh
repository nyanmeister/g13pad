#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
set -eu
version=0.1.0
source_dir=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
plugin_dir=${XDG_DATA_HOME:-$HOME/.local/share}/Mumble/Mumble/Plugins
build_dir=${TMPDIR:-/tmp}/g13pad-mumble-build
qt_major=5
uninstall=0
enable=0
config_file=${XDG_CONFIG_HOME:-$HOME/.config}/Mumble/Mumble/mumble_settings.json
while [ "$#" -gt 0 ]; do
  case "$1" in
    --version) echo "g13pad-mumble-installer $version"; exit 0 ;;
    --help) echo "Usage: install.sh [--plugin-dir DIR] [--build-dir DIR] [--qt-major 5|6] [--enable] [--config FILE] [--uninstall]"; exit 0 ;;
    --enable) enable=1; shift ;;
    --plugin-dir|--build-dir|--qt-major|--config)
      [ "$#" -ge 2 ] || { echo "Missing value for $1" >&2; exit 1; }
      case "$1" in
        --plugin-dir) plugin_dir=$2 ;;
        --build-dir) build_dir=$2 ;;
        --qt-major) qt_major=$2 ;;
        --config) config_file=$2 ;;
      esac
      shift 2 ;;
    --uninstall) uninstall=1; shift ;;
    *) echo "Unknown option: $1" >&2; exit 1 ;;
  esac
done
[ -n "$plugin_dir" ] && [ -n "$build_dir" ] || { echo 'Directories must not be empty' >&2; exit 1; }
if [ "$uninstall" = 1 ]; then
  rm -f -- "$plugin_dir/g13pad-mumble.so"
  echo "Removed g13pad-mumble.so from $plugin_dir. Restart Mumble if it is running."
  exit 0
fi
case "$qt_major" in 5|6) ;; *) echo '--qt-major must be 5 or 6' >&2; exit 1 ;; esac
cmake -S "$source_dir" -B "$build_dir" -DCMAKE_BUILD_TYPE=Release -DG13PAD_MUMBLE_QT_MAJOR="$qt_major"
cmake --build "$build_dir" --parallel 2
ctest --test-dir "$build_dir" --output-on-failure
mkdir -p -- "$plugin_dir"
# Rename over the library: never truncate a file mapped by an existing Mumble process.
staged=$(mktemp "$plugin_dir/.g13pad-mumble.XXXXXX")
trap 'rm -f -- "$staged"' EXIT HUP INT TERM
install -m 755 "$build_dir/g13pad-mumble.so" "$staged"
mv -f -- "$staged" "$plugin_dir/g13pad-mumble.so"
echo "Installed $plugin_dir/g13pad-mumble.so"
if [ "$enable" = 1 ]; then
  "$build_dir/g13pad-mumble-configure" "$config_file" "$plugin_dir/g13pad-mumble.so"
fi
echo 'In Mumble: Configure > Settings > Plugins, enable G13 voice activity. Restart Mumble if needed.'

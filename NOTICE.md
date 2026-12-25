# g13pad notices

Original g13pad code and modifications, including the editor and integration tools,
are licensed under **GNU GPL version 3 or later** (`GPL-3.0-or-later`). See LICENSE.
Copyright 2026 g13pad contributors. There is no warranty.

The combined driver contains upstream public-domain source and MIT-licensed helpers.
Their original notices remain in `driver/helper.cpp`, `driver/helper.hpp`, and
`driver/UPSTREAM-README.md`. Do not remove them when redistributing the combined project.
See [provenance](docs/provenance.md) for the exact source baseline and modifications.

`LICENSES/rust/` contains the locked Linux crates' notices and license expressions.
Crates with alternative licenses retain their alternatives; g13pad's original code is
GPLv3-or-later regardless of those alternatives. Included egui font data retain their own font
licenses, including the Ubuntu Font License and SIL Open Font License. System-selected
fonts are not included in this repository. NOTICE does not relicense those font files.

`assets/fonts/Roboto-Regular-subset.ttf` and `Roboto-Medium-subset.ttf`, the editor's
typeface, are Roboto 3.016 (copyright 2011 The Roboto Project Authors,
https://github.com/googlefonts/roboto-classic) reduced to Latin, Greek and Cyrillic and
without hinting, under the SIL Open Font License 1.1 in `LICENSES/OFL-1.1-Roboto.txt`.

libusb and log4cpp are dynamically linked system dependencies under LGPL terms;
libevdev is a system dependency under MIT. xboxdrv is a separate optional executable
under GPLv3-or-later and is not bundled. Distribution of binary packages must retain the
applicable dependency notices and provide the corresponding source required by their
licenses as well as this project's GPLv3 source. See the Free Software Foundation's
[compatibility explanation](https://www.gnu.org/licenses/license-compatibility.en.html).

The neutral LCD logo is original rendered text, not the upstream branded bitmap.
Upstream product photographs and sample bind files are omitted. Logitech
and Xbox names identify hardware/protocol compatibility; this project is independent.

`contrib/mumble-voice/vendor/MumblePlugin.h` is the unmodified Mumble v1.5.939
public plugin API header, copyright The Mumble Developers, under the BSD license
in that directory's `LICENSE`. The optional plugin links the target Mumble's Qt
Core and uses nlohmann-json headers for lossless settings edits. Those system
dependencies are not bundled. The plugin is original GPLv3-or-later code.

The fortress LCD's 9x9 dwarf sprite is a monochrome adaptation of Bachsau's
[Dwarf Fortress Icon](https://commons.wikimedia.org/wiki/File:Dwarf_Fortress_Icon.svg),
dedicated to the public domain under
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). The icon is included
for population identification; it does not imply endorsement by the game's authors.

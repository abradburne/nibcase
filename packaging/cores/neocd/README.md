# Neo Geo CD through NeoCD

The core is a separate package, `libretro-neocd`, built from this directory's PKGBUILD at a
pinned commit. **The library is non-commercial**: NeoCD's own code is LGPL-3.0, but the Z80 it
is built with (Juergen Buchmueller's, in `src/3rdparty/z80/`) is "freeware for non-commercial
purposes", so the core is never part of any commercial distribution. Both texts are installed
with the core (`LICENSE.md`, `LICENSE.z80`).

Installing it with `nibcase-neocd` registers its options with DSlot for Neo Geo CD discs in
`Roms/NEOCD`: `.chd`, or `.cue` with its tracks (`.bin`, or `.iso` with `.wav`, `.flac`, `.ogg`
or `.mp3` audio). Never zipped.

The BIOS is your own console's, in a `neocd` folder in `BIOS/` at the root of either card
(`BIOS/neocd/`), as libretro lays it out. The core knows a BIOS by its contents, whatever its
name: the CDZ's (`neocd_z.rom`, or `neocd.bin` as MAME names it), the front loader's
(`neocd_f.rom`, `front-sp1.bin`) or the top loader's (`neocd_t.rom`, `top-sp1.bin`), and the
SMKDAN versions of each (`neocd_sz.rom`, `neocd_sf.rom`, `neocd_st.rom`). One of those names
loose in `BIOS/` is found too. With several, the core's BIOS Select option chooses. nibcase
won't start a game without one, and never writes to your folder: the core gets a folder of
nibcase's (`~/.local/share/nibcase/NEOCD/neocd/`) with links to your files, and keeps its own
copy of the console's memory card there. No firmware is distributed.

The Universe BIOS isn't asked for: RetroAchievements refuses a game played with it.

The console's loads were long. The core's Skip CD Loading is on as it comes; its CD Speed
Hack is off, and nibcase leaves both as they are (RetroAchievements allows either).

At this commit the core also has a built-in replacement BIOS ("incomplete", it says), which it
uses when it finds no BIOS file. nibcase asks for a real one all the same.

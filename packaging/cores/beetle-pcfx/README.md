# PC-FX through Beetle PC-FX

The core is a separate package, `libretro-beetle-pcfx`, built from this directory's PKGBUILD at a
pinned commit (GPL-2.0; the library is `mednafen_pcfx_libretro.so`). Installing it with
`nibcase-beetle-pcfx` registers its options with DSlot for PC-FX discs in `Roms/PCFX`: `.chd`,
`.cue` with its tracks, or an `.m3u` listing a game's discs. Never zipped.

PC-FX games need your own BIOS image, `pcfx.rom` (v1.00, 1,048,576 bytes, md5
`08e36edbea28a017f79f8d4f7ff9b6d7`), in `BIOS/` at the root of either card; nibcase won't start a
game without it. No firmware is distributed.

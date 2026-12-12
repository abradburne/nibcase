# PC-FX through Beetle PC-FX

The core is a separate package, `libretro-beetle-pcfx`, built from this directory's PKGBUILD at a
pinned commit (GPL-2.0; the library is `mednafen_pcfx_libretro.so`). Installing it with
`nibcase-beetle-pcfx` registers its options with DSlot for PC-FX discs in `Roms/PCFX`: `.chd`,
`.cue` with its tracks, or an `.m3u` listing a game's discs. Never zipped.

PC-FX games need your own BIOS image, `pcfx.rom` (v1.00, 1,048,576 bytes, md5
`08e36edbea28a017f79f8d4f7ff9b6d7`), in `BIOS/` at the root of either card; nibcase won't start a
game without it. No firmware is distributed.

**The patch** (`0001-states-keep-the-sound-buffers.patch`): the core's save state held the sound
chips and not what their sound passes through on its way out, nor the level each channel last
drew, nor the few cycles its clock stands at between frames. After a load the sound was not the
saved game's, and a frame could come out a sample or two longer or shorter. A state now also
holds, for each side, the sound buffer's sums, the resampler's place in it and the samples it
has still to use (about 66 KB a state, with room to spare), the CD audio's steps that reach past
the frame, each PSG and ADPCM channel's last level, and the clock's count. They are new names
in sections the state already had, so a state made before the patch still loads (its sound as
before) and one made with it loads in the unpatched core. The resampler's part is taken only by
a core at the same Sound Quality option as the one that saved; at another the game loads and the
sound settles as it did before. Checked with a program that holds three PSG channels sounding
(`tools/pcfx-sound.py`, standing where the BIOS would); the ADPCM and CD audio parts are by
reading alone, and no game was run.

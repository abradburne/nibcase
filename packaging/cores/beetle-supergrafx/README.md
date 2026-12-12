# PC Engine SuperGrafx through Beetle SuperGrafx

The core is a separate package, `libretro-beetle-supergrafx-nibos`, built from this directory's
PKGBUILD at the commit Arch Linux ARM's `libretro-beetle-supergrafx` is built from, with one
patch (GPL-2.0; the library is `mednafen_supergrafx_libretro.so`). It takes that package's
place: the two can't be installed together. The core stays a separate shared library; nibcase
keeps its own licence. Installing or upgrading `nibcase-beetle-supergrafx` registers its options
with DSlot for SuperGrafx HuCards in `Roms/SGFX`: `.sgx`, `.pce`, or a `.zip` holding one.

No BIOS is needed. No ROMs or firmware are distributed.

A SuperGrafx game is known by its `.sgx` name or, named `.pce`, by the core's own list of the
SuperGrafx's games; anything else in the folder plays as a PC Engine game, unless the core's
Force SuperGrafx Emulation option is on. The core plays ordinary PC Engine HuCards and CDs too;
nibcase registers it for the SuperGrafx alone, and Beetle PCE Fast stays the PC Engine's core.

**The patch** (`0001-states-keep-the-sound-buffers.patch`): the core's save state held the sound
chip and not the buffers its sound is drawn into, nor the level each channel last drew. After a
load the sound was not the saved game's (a step in its level, fading over a fraction of a
second), and a frame could come out one sample longer or shorter. A state now also holds, for
each of the two buffers, the fraction of a sample left over between frames, the high-pass
filter's sum and the 18 values still to be read, and each PSG channel's last level. A state
loaded before the game's first frame (the resume point) finds no buffers yet, so the core
holds these until the first frame has made them. They are new names in sections the state
already had, so a state made before the patch still loads (its sound as before) and one made
with it loads in the unpatched core. The CD sound (ADPCM, CD
audio) has last levels of the same kind, which the patch leaves alone: nibcase plays HuCards
through this core, and no CD game was at hand to check them.
